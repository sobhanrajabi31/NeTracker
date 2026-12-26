use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

const MSG_SHOW: &[u8] = b"NETRACKER_SHOW\n";
const MSG_OK: &[u8] = b"NETRACKER_OK\n";
const MSG_PING: &[u8] = b"NETRACKER_PING\n";
const MSG_PONG: &[u8] = b"NETRACKER_PONG\n";
const MSG_EXIT_PREFIX: &[u8] = b"NETRACKER_EXIT_FOR_UPDATE ";
const MSG_BYE: &[u8] = b"NETRACKER_BYE\n";

pub enum InstanceEvent {
    Show,
    ExitForUpdate,
}

pub enum InstanceLock {
    Primary(SingleInstanceServer),
    Secondary,
}

fn user_hash_hex() -> String {
    let user = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .or_else(|_| std::env::var("LOGNAME"))
        .unwrap_or_else(|_| "default".to_string());
    let mut hasher = Sha256::new();
    hasher.update(user.as_bytes());
    let digest = hasher.finalize();
    digest[..4].iter().map(|b| format!("{:02x}", b)).collect()
}

fn generate_token() -> String {
    let mut hasher = Sha256::new();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    hasher.update(nanos.to_le_bytes());
    hasher.update(std::process::id().to_le_bytes());
    let stack_marker = 0u8;
    hasher.update((&stack_marker as *const u8 as usize).to_le_bytes());
    let digest = hasher.finalize();
    digest[..16].iter().map(|b| format!("{:02x}", b)).collect()
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn handle_ipc_request(data: &[u8], exit_token: &str) -> (Option<&'static [u8]>, Option<InstanceEvent>) {
    if data.starts_with(MSG_SHOW) {
        (Some(MSG_OK), Some(InstanceEvent::Show))
    } else if data.starts_with(MSG_PING) {
        (Some(MSG_PONG), None)
    } else if data.starts_with(MSG_EXIT_PREFIX) {
        let token = data[MSG_EXIT_PREFIX.len()..]
            .split(|&b| b == b'\n' || b == b'\r' || b == b' ')
            .next()
            .unwrap_or(&[]);
        if !exit_token.is_empty() && constant_time_eq(token, exit_token.as_bytes()) {
            (Some(MSG_BYE), Some(InstanceEvent::ExitForUpdate))
        } else {
            (None, None)
        }
    } else {
        (None, None)
    }
}

#[cfg(unix)]
mod imp {
    use super::*;
    use std::{
        fs,
        io::{Read, Write},
        os::unix::{
            fs::PermissionsExt,
            net::{UnixListener, UnixStream},
        },
        path::PathBuf,
        time::Duration,
    };

    pub fn socket_path() -> PathBuf {
        let base = std::env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .filter(|p| p.is_dir())
            .unwrap_or_else(|| {
                let tmp = std::env::temp_dir();
                if tmp.is_dir() {
                    tmp
                } else {
                    PathBuf::from("/tmp")
                }
            });
        base.join(format!("netracker-{}.sock", user_hash_hex()))
    }

    pub struct SingleInstanceServer {
        listener: Option<UnixListener>,
        path: Option<PathBuf>,
        exit_token: String,
    }

    impl Drop for SingleInstanceServer {
        fn drop(&mut self) {
            if let Some(ref p) = self.path {
                let _ = fs::remove_file(p);
            }
        }
    }

    impl SingleInstanceServer {
        pub fn exit_token(&self) -> &str {
            &self.exit_token
        }

        pub fn poll(&self) -> Option<InstanceEvent> {
            let listener = self.listener.as_ref()?;
            let mut event = None;
            while let Ok((mut stream, _)) = listener.accept() {
                let _ = stream.set_read_timeout(Some(Duration::from_millis(100)));
                let _ = stream.set_write_timeout(Some(Duration::from_millis(100)));
                let mut buf = [0u8; 160];
                if let Ok(n) = stream.read(&mut buf) {
                    let (reply, ev) = handle_ipc_request(&buf[..n], &self.exit_token);
                    if let Some(r) = reply {
                        let _ = stream.write_all(r);
                    }
                    if let Some(e) = ev {
                        if matches!(e, InstanceEvent::ExitForUpdate) || event.is_none() {
                            event = Some(e);
                        }
                    }
                }
            }
            event
        }
    }

    fn send_msg(path: &PathBuf, msg: &[u8], expected_prefix: &[u8]) -> bool {
        let Ok(mut stream) = UnixStream::connect(path) else {
            return false;
        };
        let _ = stream.set_read_timeout(Some(Duration::from_millis(300)));
        let _ = stream.set_write_timeout(Some(Duration::from_millis(300)));
        if stream.write_all(msg).is_err() {
            return false;
        }
        let mut buf = [0u8; 32];
        matches!(stream.read(&mut buf), Ok(n) if buf[..n].starts_with(expected_prefix))
    }

    pub fn acquire() -> InstanceLock {
        let exit_token = generate_token();
        let path = socket_path();

        if path.exists() {
            if send_msg(&path, MSG_SHOW, MSG_OK) {
                return InstanceLock::Secondary;
            }
            // Stale socket from a crashed process.
            let _ = fs::remove_file(&path);
        }

        match UnixListener::bind(&path) {
            Ok(listener) => {
                let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
                let _ = listener.set_nonblocking(true);
                InstanceLock::Primary(SingleInstanceServer {
                    listener: Some(listener),
                    path: Some(path),
                    exit_token,
                })
            }
            Err(_) => InstanceLock::Primary(SingleInstanceServer {
                listener: None,
                path: None,
                exit_token,
            }),
        }
    }

    #[allow(dead_code)]
    pub fn send_exit_for_update(token: &str) -> bool {
        let path = socket_path();
        let msg = format!("NETRACKER_EXIT_FOR_UPDATE {}\n", token);
        send_msg(&path, msg.as_bytes(), MSG_BYE)
    }
}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::{
        ffi::c_void,
        ptr,
        sync::mpsc::{self, Receiver},
        thread,
    };

    type Handle = *mut c_void;
    const INVALID_HANDLE_VALUE: Handle = -1isize as Handle;
    const PIPE_ACCESS_DUPLEX: u32 = 0x0000_0003;
    const PIPE_TYPE_BYTE: u32 = 0x0000_0000;
    const PIPE_READMODE_BYTE: u32 = 0x0000_0000;
    const PIPE_WAIT: u32 = 0x0000_0000;
    const PIPE_UNLIMITED_INSTANCES: u32 = 255;
    const ERROR_PIPE_CONNECTED: u32 = 535;
    const GENERIC_READ: u32 = 0x8000_0000;
    const GENERIC_WRITE: u32 = 0x4000_0000;
    const OPEN_EXISTING: u32 = 3;
    const SDDL_REVISION_1: u32 = 1;

    #[repr(C)]
    struct SecurityAttributes {
        n_length: u32,
        lp_security_descriptor: *mut c_void,
        b_inherit_handle: i32,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateNamedPipeW(
            lp_name: *const u16,
            dw_open_mode: u32,
            dw_pipe_mode: u32,
            n_max_instances: u32,
            n_out_buffer_size: u32,
            n_in_buffer_size: u32,
            n_default_time_out: u32,
            lp_security_attributes: *mut SecurityAttributes,
        ) -> Handle;
        fn ConnectNamedPipe(h_named_pipe: Handle, lp_overlapped: *mut c_void) -> i32;
        fn DisconnectNamedPipe(h_named_pipe: Handle) -> i32;
        fn CreateFileW(
            lp_file_name: *const u16,
            dw_desired_access: u32,
            dw_share_mode: u32,
            lp_security_attributes: *mut c_void,
            dw_creation_disposition: u32,
            dw_flags_and_attributes: u32,
            h_template_file: Handle,
        ) -> Handle;
        fn ReadFile(
            h_file: Handle,
            lp_buffer: *mut u8,
            n_number_of_bytes_to_read: u32,
            lp_number_of_bytes_read: *mut u32,
            lp_overlapped: *mut c_void,
        ) -> i32;
        fn WriteFile(
            h_file: Handle,
            lp_buffer: *const u8,
            n_number_of_bytes_to_write: u32,
            lp_number_of_bytes_written: *mut u32,
            lp_overlapped: *mut c_void,
        ) -> i32;
        fn FlushFileBuffers(h_file: Handle) -> i32;
        fn CloseHandle(h_object: Handle) -> i32;
        fn GetLastError() -> u32;
        fn LocalFree(h_mem: *mut c_void) -> *mut c_void;
    }

    #[link(name = "advapi32")]
    extern "system" {
        fn ConvertStringSecurityDescriptorToSecurityDescriptorW(
            string_security_descriptor: *const u16,
            string_sd_revision: u32,
            security_descriptor: *mut *mut c_void,
            security_descriptor_size: *mut u32,
        ) -> i32;
    }

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn pipe_name() -> String {
        format!(r"\\.\pipe\NeTracker.IPC.{}", user_hash_hex())
    }

    fn pipe_exchange(name: &str, msg: &[u8], expected_prefix: &[u8]) -> bool {
        let wname = to_wide(name);
        let h = unsafe {
            CreateFileW(
                wname.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                0,
                ptr::null_mut(),
                OPEN_EXISTING,
                0,
                ptr::null_mut(),
            )
        };
        if h == INVALID_HANDLE_VALUE || h.is_null() {
            return false;
        }
        let mut written = 0u32;
        let ok_w = unsafe {
            WriteFile(h, msg.as_ptr(), msg.len() as u32, &mut written, ptr::null_mut()) != 0
        };
        let mut ok = false;
        if ok_w {
            let mut buf = [0u8; 32];
            let mut read = 0u32;
            if unsafe {
                ReadFile(h, buf.as_mut_ptr(), buf.len() as u32, &mut read, ptr::null_mut()) != 0
            } {
                ok = buf[..read as usize].starts_with(expected_prefix);
            }
        }
        unsafe {
            CloseHandle(h);
        }
        ok
    }

    pub struct SingleInstanceServer {
        rx: Option<Receiver<InstanceEvent>>,
        exit_token: String,
    }

    impl SingleInstanceServer {
        pub fn exit_token(&self) -> &str {
            &self.exit_token
        }

        pub fn poll(&self) -> Option<InstanceEvent> {
            let rx = self.rx.as_ref()?;
            let mut event = None;
            while let Ok(ev) = rx.try_recv() {
                if matches!(ev, InstanceEvent::ExitForUpdate) || event.is_none() {
                    event = Some(ev);
                }
            }
            event
        }
    }

    fn spawn_pipe_server(name: String, exit_token: String) -> Receiver<InstanceEvent> {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let wname = to_wide(&name);
            let sddl = to_wide("D:(A;;GRGW;;;SY)(A;;GRGW;;;BA)(A;;GRGW;;;IU)");
            loop {
                let mut sd: *mut c_void = ptr::null_mut();
                let mut sa = SecurityAttributes {
                    n_length: std::mem::size_of::<SecurityAttributes>() as u32,
                    lp_security_descriptor: ptr::null_mut(),
                    b_inherit_handle: 0,
                };
                let sa_ptr = unsafe {
                    if ConvertStringSecurityDescriptorToSecurityDescriptorW(
                        sddl.as_ptr(),
                        SDDL_REVISION_1,
                        &mut sd,
                        ptr::null_mut(),
                    ) != 0
                    {
                        sa.lp_security_descriptor = sd;
                        &mut sa as *mut SecurityAttributes
                    } else {
                        ptr::null_mut()
                    }
                };

                let h = unsafe {
                    CreateNamedPipeW(
                        wname.as_ptr(),
                        PIPE_ACCESS_DUPLEX,
                        PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                        PIPE_UNLIMITED_INSTANCES,
                        256,
                        256,
                        0,
                        sa_ptr,
                    )
                };
                if !sd.is_null() {
                    unsafe {
                        LocalFree(sd);
                    }
                }
                if h == INVALID_HANDLE_VALUE || h.is_null() {
                    thread::sleep(std::time::Duration::from_millis(200));
                    continue;
                }

                let connected = unsafe { ConnectNamedPipe(h, ptr::null_mut()) != 0 }
                    || unsafe { GetLastError() == ERROR_PIPE_CONNECTED };
                if connected {
                    let mut buf = [0u8; 160];
                    let mut read = 0u32;
                    if unsafe {
                        ReadFile(h, buf.as_mut_ptr(), buf.len() as u32, &mut read, ptr::null_mut())
                            != 0
                    } {
                        let (reply, ev) =
                            handle_ipc_request(&buf[..read as usize], &exit_token);
                        if let Some(r) = reply {
                            let mut written = 0u32;
                            unsafe {
                                WriteFile(
                                    h,
                                    r.as_ptr(),
                                    r.len() as u32,
                                    &mut written,
                                    ptr::null_mut(),
                                );
                                FlushFileBuffers(h);
                            }
                        }
                        if let Some(e) = ev {
                            let _ = tx.send(e);
                        }
                    }
                }
                unsafe {
                    DisconnectNamedPipe(h);
                    CloseHandle(h);
                }
            }
        });
        rx
    }

    pub fn acquire() -> InstanceLock {
        let exit_token = generate_token();
        let name = pipe_name();

        if pipe_exchange(&name, MSG_SHOW, MSG_OK) {
            return InstanceLock::Secondary;
        }

        let rx = spawn_pipe_server(name, exit_token.clone());
        InstanceLock::Primary(SingleInstanceServer {
            rx: Some(rx),
            exit_token,
        })
    }

    #[allow(dead_code)]
    pub fn send_exit_for_update(token: &str) -> bool {
        let name = pipe_name();
        let msg = format!("NETRACKER_EXIT_FOR_UPDATE {}\n", token);
        pipe_exchange(&name, msg.as_bytes(), MSG_BYE)
    }
}

pub use imp::SingleInstanceServer;

pub fn acquire() -> InstanceLock {
    imp::acquire()
}

#[allow(dead_code)]
pub fn send_exit_for_update(token: &str) -> bool {
    imp::send_exit_for_update(token)
}
