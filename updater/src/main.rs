use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

const API_RELEASES_URL: &str =
    "https://api.github.com/repos/sobhanrajabi31/NeTracker/releases?per_page=100";
const API_LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/sobhanrajabi31/NeTracker/releases/latest";
const ALLOWED_HOSTS: &[&str] = &[
    "api.github.com",
    "github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
];
const MAX_CHECKSUMS_BYTES: u64 = 1024 * 1024;
const MAX_SIG_BYTES: u64 = 128;
const MAX_API_JSON_BYTES: u64 = 4 * 1024 * 1024;
const STREAM_BUF_SIZE: usize = 64 * 1024;

fn max_asset_mb() -> u64 {
    env!("NETRACKER_MAX_ASSET_MB")
        .parse::<u64>()
        .unwrap_or(100)
        .clamp(10, 2048)
}

fn max_asset_bytes() -> u64 {
    max_asset_mb() * 1024 * 1024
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

// ANSI colors matching NeTracker's palette
const C_RESET: &str = "\x1b[0m";
const C_BOLD: &str = "\x1b[1m";
const C_GREEN: &str = "\x1b[38;2;20;184;138m";
const C_BLUE: &str = "\x1b[38;2;96;165;250m";
const C_YELLOW: &str = "\x1b[38;2;245;158;11m";
const C_RED: &str = "\x1b[38;2;239;68;68m";
const C_MUTED: &str = "\x1b[38;2;148;163;184m";

struct CleanupGuard {
    dir: PathBuf,
}

impl Drop for CleanupGuard {
    fn drop(&mut self) {
        let is_staging = self
            .dir
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n == "update-staging" || n.starts_with("update-staging-"))
            .unwrap_or(false);
        if is_staging && self.dir.exists() {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }
}

struct SilentArgs {
    #[allow(dead_code)]
    pid: u32,
    target: PathBuf,
    staged: PathBuf,
    sha256: String,
    staging_dir: PathBuf,
    token: String,
    version: Option<String>,
}

fn parse_silent_args(raw: &[String]) -> Option<SilentArgs> {
    let mut pid = None;
    let mut target = None;
    let mut staged = None;
    let mut sha256 = None;
    let mut staging_dir = None;
    let mut token = None;
    let mut token_stdin = false;
    let mut version = None;

    let mut i = 0;
    while i < raw.len() {
        match raw[i].as_str() {
            "--silent" => {
                i += 1;
                continue;
            }
            "--token-stdin" => {
                token_stdin = true;
                i += 1;
                continue;
            }
            "--pid" if i + 1 < raw.len() => pid = raw[i + 1].parse().ok(),
            "--target" if i + 1 < raw.len() => target = Some(PathBuf::from(&raw[i + 1])),
            "--staged" if i + 1 < raw.len() => staged = Some(PathBuf::from(&raw[i + 1])),
            "--sha256" if i + 1 < raw.len() => sha256 = Some(raw[i + 1].to_ascii_lowercase()),
            "--staging-dir" if i + 1 < raw.len() => staging_dir = Some(PathBuf::from(&raw[i + 1])),
            "--token" if i + 1 < raw.len() => token = Some(raw[i + 1].clone()),
            "--version" if i + 1 < raw.len() => version = Some(raw[i + 1].clone()),
            _ => {}
        }
        i += 2;
    }

    if token_stdin && token.is_none() {
        let mut buf = String::new();
        if io::stdin().take(256).read_to_string(&mut buf).is_ok() {
            let trimmed = buf.lines().next().unwrap_or("").trim();
            if !trimmed.is_empty() {
                token = Some(trimmed.to_string());
            }
        }
    }

    Some(SilentArgs {
        pid: pid?,
        target: target?,
        staged: staged?,
        sha256: sha256?,
        staging_dir: staging_dir?,
        token: token?,
        version,
    })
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

fn verify_file_sha256(path: &Path, expected: &str) -> bool {
    let Ok(mut file) = File::open(path) else {
        return false;
    };
    let mut hasher = Sha256::new();
    let mut buf = [0u8; STREAM_BUF_SIZE];
    loop {
        match file.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => hasher.update(&buf[..n]),
            Err(_) => return false,
        }
    }
    let actual: String = hasher
        .finalize()
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect();
    constant_time_eq(actual.as_bytes(), expected.as_bytes())
}

#[cfg(unix)]
fn ipc_exchange(msg: &[u8], expected_prefix: &[u8]) -> bool {
    use std::os::unix::net::UnixStream;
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
    let path = base.join(format!("netracker-{}.sock", user_hash_hex()));
    let Ok(mut stream) = UnixStream::connect(path) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(500)));
    if stream.write_all(msg).is_err() {
        return false;
    }
    let mut buf = [0u8; 32];
    matches!(stream.read(&mut buf), Ok(n) if buf[..n].starts_with(expected_prefix))
}

#[cfg(windows)]
fn ipc_exchange(msg: &[u8], expected_prefix: &[u8]) -> bool {
    use std::ffi::c_void;
    use std::ptr;

    type Handle = *mut c_void;
    const INVALID_HANDLE_VALUE: Handle = -1isize as Handle;
    const GENERIC_READ: u32 = 0x8000_0000;
    const GENERIC_WRITE: u32 = 0x4000_0000;
    const OPEN_EXISTING: u32 = 3;

    #[link(name = "kernel32")]
    extern "system" {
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
        fn CloseHandle(h_object: Handle) -> i32;
    }

    let name = format!(r"\\.\pipe\NeTracker.IPC.{}", user_hash_hex());
    let wname: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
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

fn request_graceful_exit(token: &str) {
    let msg = format!("NETRACKER_EXIT_FOR_UPDATE {}\n", token);
    let _ = ipc_exchange(msg.as_bytes(), b"NETRACKER_BYE\n");
}

fn is_app_running() -> bool {
    ipc_exchange(b"NETRACKER_PING\n", b"NETRACKER_PONG\n")
}

#[cfg(target_os = "linux")]
fn is_target_pid_alive(pid: u32, target: &Path) -> bool {
    if pid == 0 {
        return false;
    }
    let proc_exe = PathBuf::from(format!("/proc/{}/exe", pid));
    let Ok(link) = fs::read_link(&proc_exe) else {
        return false;
    };
    let link_str = link.to_string_lossy();
    let link_clean = link_str.strip_suffix(" (deleted)").unwrap_or(&link_str);
    let target_canon = fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf());
    link_clean == target.to_string_lossy() || link_clean == target_canon.to_string_lossy()
}

#[cfg(unix)]
fn wait_for_exit(pid: u32, target: &Path) {
    let start = Instant::now();
    let timeout = Duration::from_secs(15);
    while start.elapsed() < timeout {
        let running = is_app_running();
        #[cfg(target_os = "linux")]
        let proc_alive = is_target_pid_alive(pid, target);
        #[cfg(not(target_os = "linux"))]
        let proc_alive = {
            let _ = (pid, target);
            running
        };

        if !running && !proc_alive {
            break;
        }
        thread::sleep(Duration::from_millis(150));
    }
    thread::sleep(Duration::from_millis(250));
}

fn verify_relaunch_health(
    child: &mut std::process::Child,
    timeout: Duration,
    direct_child: bool,
) -> bool {
    let start = Instant::now();
    while start.elapsed() < timeout {
        if direct_child {
            if let Ok(Some(_)) = child.try_wait() {
                return false;
            }
        }
        if is_app_running() {
            thread::sleep(Duration::from_millis(1500));
            if direct_child && !matches!(child.try_wait(), Ok(None)) {
                return false;
            }
            return is_app_running();
        }
        thread::sleep(Duration::from_millis(200));
    }
    false
}

#[cfg(target_os = "windows")]
fn rename_with_retry(from: &Path, to: &Path, timeout: Duration) -> io::Result<()> {
    let start = Instant::now();
    loop {
        match fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(_) if start.elapsed() < timeout => {
                thread::sleep(Duration::from_millis(150));
            }
            Err(e) => return Err(e),
        }
    }
}

#[cfg(target_os = "windows")]
fn remove_file_with_retry(path: &Path, timeout: Duration) {
    if !path.exists() {
        return;
    }
    let start = Instant::now();
    while start.elapsed() < timeout {
        match fs::remove_file(path) {
            Ok(()) => return,
            Err(_) => thread::sleep(Duration::from_millis(150)),
        }
    }
    let _ = fs::remove_file(path);
}

#[cfg(target_os = "windows")]
fn replace_windows(target: &Path, staged: &Path, relaunch: bool) -> Result<(), String> {
    use zip::ZipArchive;

    let target_dir = target
        .parent()
        .ok_or_else(|| "Invalid target directory.".to_string())?;
    let tmp_app = target_dir.join(".NeTracker.exe.new");
    let tmp_updater = target_dir.join(".NeTracker-Updater.exe.new");
    remove_file_with_retry(&tmp_app, Duration::from_secs(2));
    remove_file_with_retry(&tmp_updater, Duration::from_secs(2));

    let is_zip = staged
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("zip"))
        .unwrap_or(false);

    if is_zip {
        let file = File::open(staged).map_err(|e| format!("Cannot open zip archive: {}", e))?;
        let mut archive = ZipArchive::new(file).map_err(|e| format!("Invalid zip archive: {}", e))?;
        let mut found_app = false;

        for i in 0..archive.len() {
            let mut entry = archive
                .by_index(i)
                .map_err(|e| format!("Corrupt zip entry: {}", e))?;
            let Some(rel) = entry.enclosed_name() else {
                continue;
            };
            if entry.is_dir() {
                continue;
            }
            let name = rel
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if name == "netracker.exe" {
                let mut out =
                    File::create(&tmp_app).map_err(|e| format!("Failed to extract exe: {}", e))?;
                io::copy(&mut entry, &mut out).map_err(|e| format!("Extract failed: {}", e))?;
                drop(out);
                found_app = true;
            } else if name == "netracker-updater.exe" {
                if let Ok(mut out) = File::create(&tmp_updater) {
                    let _ = io::copy(&mut entry, &mut out);
                    drop(out);
                }
            }
        }

        if !found_app {
            remove_file_with_retry(&tmp_app, Duration::from_secs(2));
            remove_file_with_retry(&tmp_updater, Duration::from_secs(2));
            return Err("Archive did not contain Netracker.exe.".into());
        }
    } else {
        fs::copy(staged, &tmp_app).map_err(|e| format!("Failed to stage executable: {}", e))?;
    }

    let mut old_name = target.as_os_str().to_os_string();
    old_name.push(".old");
    let backup = PathBuf::from(old_name);
    remove_file_with_retry(&backup, Duration::from_secs(2));

    if let Err(e) = rename_with_retry(target, &backup, Duration::from_secs(15)) {
        remove_file_with_retry(&tmp_app, Duration::from_secs(2));
        remove_file_with_retry(&tmp_updater, Duration::from_secs(2));
        return Err(format!("Failed to replace running executable: {}", e));
    }

    if let Err(e) = rename_with_retry(&tmp_app, target, Duration::from_secs(8)) {
        let _ = rename_with_retry(&backup, target, Duration::from_secs(5));
        remove_file_with_retry(&tmp_app, Duration::from_secs(2));
        remove_file_with_retry(&tmp_updater, Duration::from_secs(2));
        return Err(format!("Failed to install new executable: {}", e));
    }

    if tmp_updater.is_file() {
        let updater_dest = target_dir.join("NeTracker-Updater.exe");
        let updater_backup = target_dir.join(".NeTracker-Updater.exe.old");
        remove_file_with_retry(&updater_backup, Duration::from_secs(2));

        if rename_with_retry(&tmp_updater, &updater_dest, Duration::from_secs(3)).is_err() {
            if rename_with_retry(&updater_dest, &updater_backup, Duration::from_secs(3)).is_ok() {
                if rename_with_retry(&tmp_updater, &updater_dest, Duration::from_secs(5)).is_err() {
                    let _ = rename_with_retry(&updater_backup, &updater_dest, Duration::from_secs(3));
                    remove_file_with_retry(&tmp_updater, Duration::from_secs(2));
                }
            } else {
                remove_file_with_retry(&tmp_updater, Duration::from_secs(2));
            }
        }
    }

    if relaunch {
        let healthy = match Command::new(target).spawn() {
            Ok(mut child) => {
                let ok = verify_relaunch_health(&mut child, Duration::from_secs(10), true);
                if !ok {
                    let _ = child.kill();
                    let _ = child.wait();
                }
                ok
            }
            Err(_) => false,
        };
        if healthy {
            remove_file_with_retry(&backup, Duration::from_secs(3));
        } else {
            let failed = target_dir.join(".NeTracker.exe.failed");
            remove_file_with_retry(&failed, Duration::from_secs(2));
            let _ = rename_with_retry(target, &failed, Duration::from_secs(5));
            let _ = rename_with_retry(&backup, target, Duration::from_secs(5));
            remove_file_with_retry(&failed, Duration::from_secs(2));
            let _ = Command::new(target).spawn();
            return Err("New version failed startup health check; rolled back to previous version.".into());
        }
    }
    Ok(())
}

#[cfg(all(unix, not(target_os = "macos")))]
fn replace_linux(pid: u32, target: &Path, staged: &Path, relaunch: bool) -> Result<(), String> {
    use flate2::read::GzDecoder;
    use std::os::unix::fs::PermissionsExt;
    use tar::Archive;

    wait_for_exit(pid, target);

    let target_dir = target
        .parent()
        .ok_or_else(|| "Invalid target directory.".to_string())?;
    let tmp_app = target_dir.join(".NeTracker.new");
    let tmp_updater = target_dir.join(".NeTracker-Updater.new");
    let _ = fs::remove_file(&tmp_app);
    let _ = fs::remove_file(&tmp_updater);

    let file = File::open(staged).map_err(|e| format!("Cannot open archive: {}", e))?;
    let dec = GzDecoder::new(file);
    let mut archive = Archive::new(dec);
    let mut found_app = false;

    for entry in archive
        .entries()
        .map_err(|e| format!("Invalid archive: {}", e))?
    {
        let mut entry = entry.map_err(|e| format!("Corrupt entry: {}", e))?;
        let entry_type = entry.header().entry_type();
        if entry_type.is_symlink() || entry_type.is_hard_link() {
            continue;
        }
        let path = entry.path().map_err(|e| format!("Invalid path: {}", e))?;
        if path
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::RootDir))
        {
            continue;
        }
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if file_name == "netracker" {
            entry
                .unpack(&tmp_app)
                .map_err(|e| format!("Failed to extract NeTracker: {}", e))?;
            fs::set_permissions(&tmp_app, fs::Permissions::from_mode(0o755))
                .map_err(|e| format!("chmod failed: {}", e))?;
            found_app = true;
        } else if file_name == "netracker-updater" {
            if entry.unpack(&tmp_updater).is_ok() {
                let _ = fs::set_permissions(&tmp_updater, fs::Permissions::from_mode(0o755));
            }
        }
    }

    if !found_app {
        let _ = fs::remove_file(&tmp_app);
        let _ = fs::remove_file(&tmp_updater);
        return Err("Archive did not contain NeTracker binary.".into());
    }

    let mut old_name = target.as_os_str().to_os_string();
    old_name.push(".old");
    let backup = PathBuf::from(old_name);
    let _ = fs::remove_file(&backup);
    let _ = fs::rename(target, &backup);

    if let Err(e) = fs::rename(&tmp_app, target) {
        let _ = fs::rename(&backup, target);
        return Err(format!("Failed to replace binary: {}", e));
    }
    if tmp_updater.is_file() {
        let updater_dest = target_dir.join("NeTracker-Updater");
        let _ = fs::rename(&tmp_updater, updater_dest);
        let legacy = target_dir.join("netracker-updater");
        if legacy.is_file() {
            let _ = fs::remove_file(legacy);
        }
    }

    if relaunch {
        let healthy = match Command::new(target).spawn() {
            Ok(mut child) => {
                let ok = verify_relaunch_health(&mut child, Duration::from_secs(10), true);
                if !ok {
                    let _ = child.kill();
                    let _ = child.wait();
                }
                ok
            }
            Err(_) => false,
        };
        if healthy {
            let _ = fs::remove_file(&backup);
        } else {
            let failed = target_dir.join(".NeTracker.failed");
            let _ = fs::remove_file(&failed);
            let _ = fs::rename(target, &failed);
            let _ = fs::rename(&backup, target);
            let _ = fs::remove_file(&failed);
            let _ = Command::new(target).spawn();
            return Err("New version failed startup health check; rolled back to previous version.".into());
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn replace_macos(pid: u32, target: &Path, staged: &Path, relaunch: bool) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    use zip::ZipArchive;

    wait_for_exit(pid, target);

    let parent_dir = target
        .parent()
        .ok_or_else(|| "Invalid bundle parent directory.".to_string())?;
    let tmp_bundle = parent_dir.join(".NeTracker.app.new");
    let old_bundle = parent_dir.join(".NeTracker.app.old");
    let _ = fs::remove_dir_all(&tmp_bundle);
    let _ = fs::remove_dir_all(&old_bundle);

    let file = File::open(staged).map_err(|e| format!("Cannot open zip archive: {}", e))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("Invalid zip archive: {}", e))?;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Corrupt zip entry: {}", e))?;
        let Some(rel) = entry.enclosed_name() else {
            continue;
        };
        let Ok(stripped) = rel
            .strip_prefix("NeTracker.app")
            .or_else(|_| rel.strip_prefix("Netracker.app"))
        else {
            continue;
        };
        if stripped.as_os_str().is_empty() {
            continue;
        }
        let out_path = tmp_bundle.join(stripped);
        if entry.is_dir() {
            fs::create_dir_all(&out_path).map_err(|e| format!("mkdir failed: {}", e))?;
        } else {
            if let Some(p) = out_path.parent() {
                fs::create_dir_all(p).map_err(|e| format!("mkdir failed: {}", e))?;
            }
            let mut out_file =
                File::create(&out_path).map_err(|e| format!("create failed: {}", e))?;
            io::copy(&mut entry, &mut out_file).map_err(|e| format!("extract failed: {}", e))?;
        }
    }

    let main_bin = if tmp_bundle.join("Contents/MacOS/NeTracker").is_file() {
        tmp_bundle.join("Contents/MacOS/NeTracker")
    } else {
        tmp_bundle.join("Contents/MacOS/Netracker")
    };
    if !main_bin.is_file() {
        let _ = fs::remove_dir_all(&tmp_bundle);
        return Err("Archive did not contain NeTracker.app.".into());
    }
    let _ = fs::set_permissions(&main_bin, fs::Permissions::from_mode(0o755));
    for name in ["Contents/MacOS/NeTracker-Updater", "Contents/MacOS/netracker-updater"] {
        let updater_bin = tmp_bundle.join(name);
        if updater_bin.is_file() {
            let _ = fs::set_permissions(&updater_bin, fs::Permissions::from_mode(0o755));
        }
    }

    fs::rename(target, &old_bundle).map_err(|e| format!("Failed to move old bundle: {}", e))?;
    if let Err(e) = fs::rename(&tmp_bundle, target) {
        let _ = fs::rename(&old_bundle, target);
        return Err(format!("Failed to install new bundle: {}", e));
    }
    if relaunch {
        let healthy = match Command::new("open").arg(target).spawn() {
            Ok(mut child) => verify_relaunch_health(&mut child, Duration::from_secs(10), false),
            Err(_) => false,
        };
        if healthy {
            let _ = fs::remove_dir_all(&old_bundle);
        } else {
            let failed_bundle = parent_dir.join(".NeTracker.app.failed");
            let _ = fs::remove_dir_all(&failed_bundle);
            let _ = fs::rename(target, &failed_bundle);
            let _ = fs::rename(&old_bundle, target);
            let _ = fs::remove_dir_all(&failed_bundle);
            let _ = Command::new("open").arg(target).spawn();
            return Err("New version failed startup health check; rolled back to previous version.".into());
        }
    }
    Ok(())
}

// ---------- Interactive Terminal Mode ----------

#[cfg(target_os = "windows")]
fn enable_ansi_colors() {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetStdHandle(n_std_handle: u32) -> isize;
        fn GetConsoleMode(h_console_handle: isize, lp_mode: *mut u32) -> i32;
        fn SetConsoleMode(h_console_handle: isize, dw_mode: u32) -> i32;
    }
    const STD_OUTPUT_HANDLE: u32 = (-11i32) as u32;
    const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;
    unsafe {
        let handle = GetStdHandle(STD_OUTPUT_HANDLE);
        if handle != -1 && handle != 0 {
            let mut mode = 0u32;
            if GetConsoleMode(handle, &mut mode) != 0 {
                let _ = SetConsoleMode(handle, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn enable_ansi_colors() {}

#[cfg(all(unix, not(target_os = "macos")))]
fn maybe_relaunch_in_terminal(raw: &[String]) -> bool {
    use std::io::IsTerminal;
    if io::stdout().is_terminal() || raw.iter().any(|a| a == "--in-terminal") {
        return false;
    }
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let exe_str = exe.to_string_lossy().to_string();
    let candidates: &[(&str, &[&str])] = &[
        ("x-terminal-emulator", &["-e"]),
        ("gnome-terminal", &["--"]),
        ("konsole", &["-e"]),
        ("xfce4-terminal", &["-e"]),
        ("kitty", &[]),
        ("alacritty", &["-e"]),
    ];
    for (term, flags) in candidates {
        let mut cmd = Command::new(term);
        cmd.args(*flags);
        cmd.arg(&exe_str);
        cmd.arg("--in-terminal");
        if cmd.spawn().is_ok() {
            return true;
        }
    }
    false
}

fn validate_https_url(url: &str) -> Result<(), String> {
    let rest = url
        .strip_prefix("https://")
        .ok_or_else(|| "Insecure update URL rejected.".to_string())?;
    let authority = rest.split('/').next().unwrap_or("");
    if authority.contains('@') {
        return Err("Invalid credentials in update URL.".into());
    }
    let host = authority.split(':').next().unwrap_or("").to_ascii_lowercase();
    if ALLOWED_HOSTS.iter().any(|&allowed| host == allowed) {
        Ok(())
    } else {
        Err(format!("Untrusted update host rejected: {}", host))
    }
}

fn parse_semver(version: &str) -> Option<(u64, u64, u64)> {
    let clean = version.trim().trim_start_matches(['v', 'V']);
    let core = clean.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

fn parse_prerelease_num(version: &str) -> Option<u64> {
    let clean = version.trim().trim_start_matches(['v', 'V']);
    let without_meta = clean.split('+').next()?;
    let (_, pre) = without_meta.split_once('-')?;
    if let Some((_, num)) = pre.rsplit_once('.') {
        if let Ok(n) = num.parse::<u64>() {
            return Some(n);
        }
    }
    Some(0)
}

fn semver_order_key(ver: (u64, u64, u64), is_pre: bool, pre_num: u64) -> (u64, u64, u64, bool, u64) {
    (ver.0, ver.1, ver.2, !is_pre, if is_pre { pre_num } else { 0 })
}

fn decode_hex_32(hex: &str) -> Option<[u8; 32]> {
    let s = hex.trim();
    if s.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

fn verify_checksums_signature(
    checksums_bytes: &[u8],
    sig_bytes: &[u8],
    pub_key: &[u8; 32],
) -> Result<(), String> {
    if sig_bytes.len() != 64 {
        return Err("Invalid Ed25519 signature length.".into());
    }
    let key = ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, pub_key);
    key.verify(checksums_bytes, sig_bytes)
        .map_err(|_| "Update signature verification failed. Aborted.".to_string())
}

fn asset_candidates() -> &'static [&'static str] {
    if cfg!(target_os = "windows") {
        &[
            "NeTracker-Windows-x64.zip",
            "Netracker-Windows-x64.zip",
            "Netracker-Windows-x64.exe",
        ]
    } else if cfg!(target_os = "macos") {
        if cfg!(target_arch = "aarch64") {
            &["NeTracker-macOS-ARM64.zip", "Netracker-macOS-ARM64.zip"]
        } else {
            &["NeTracker-macOS-Intel.zip", "Netracker-macOS-Intel.zip"]
        }
    } else {
        &["NeTracker-Linux-x64.tar.gz", "Netracker-Linux-x64.tar.gz"]
    }
}

fn prompt_yes_no(question: &str) -> bool {
    print!("  {C_YELLOW}?{C_RESET} {} [y/N]: ", question);
    let _ = io::stdout().flush();
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_ok() {
        matches!(input.trim().to_ascii_lowercase().as_str(), "y" | "yes")
    } else {
        false
    }
}

fn is_valid_hex_sha(s: &str) -> bool {
    s.len() >= 7 && s.len() <= 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn sha_differs(local_sha: Option<&str>, remote_sha: Option<&str>) -> bool {
    let (Some(l), Some(r)) = (local_sha, remote_sha) else {
        return false;
    };
    if !is_valid_hex_sha(l) || !is_valid_hex_sha(r) {
        return false;
    }
    let n = l.len().min(r.len());
    !l[..n].eq_ignore_ascii_case(&r[..n])
}

fn parse_version_and_sha(raw: &str) -> (Option<(u64, u64, u64)>, bool, u64, Option<String>) {
    let clean = raw.trim().trim_start_matches(['v', 'V']);
    let (main_part, meta_part) = match clean.split_once('+') {
        Some((m, b)) => (m, Some(b.trim())),
        None => (clean, None),
    };
    let is_pre = main_part.contains('-');
    let pre_num = if is_pre {
        parse_prerelease_num(main_part).unwrap_or(0)
    } else {
        0
    };
    let sha = meta_part
        .filter(|s| is_valid_hex_sha(s))
        .map(|s| s.to_ascii_lowercase());
    (parse_semver(main_part), is_pre, pre_num, sha)
}

fn extract_release_commit_sha(item: &serde_json::Value) -> Option<String> {
    if let Some(target) = item.get("target_commitish").and_then(|v| v.as_str()) {
        let trimmed = target.trim();
        if is_valid_hex_sha(trimmed) {
            return Some(trimmed.to_ascii_lowercase());
        }
    }
    if let Some(body) = item.get("body").and_then(|v| v.as_str()) {
        if let Some(idx) = body.find("Commit: `") {
            let rest = &body[idx + "Commit: `".len()..];
            if let Some(end) = rest.find('`') {
                let candidate = rest[..end].trim();
                if is_valid_hex_sha(candidate) {
                    return Some(candidate.to_ascii_lowercase());
                }
            }
        }
    }
    None
}

fn is_rollback_locked() -> bool {
    env!("NETRACKER_LOCK_ROLLBACK") == "true"
}

fn compiled_min_rollback_version() -> (u64, u64, u64) {
    parse_semver(env!("NETRACKER_MIN_ROLLBACK_VERSION")).unwrap_or((0, 4, 0))
}

fn format_semver(v: (u64, u64, u64)) -> String {
    format!("v{}.{}.{}", v.0, v.1, v.2)
}

fn extract_rollback_lock(item: &serde_json::Value) -> Option<(u64, u64, u64)> {
    let body = item.get("body").and_then(|v| v.as_str())?;
    let idx = body.find("Rollback-Lock: `")?;
    let rest = &body[idx + "Rollback-Lock: `".len()..];
    let end = rest.find('`')?;
    parse_semver(rest[..end].trim())
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ReleaseChoice {
    tag: String,
    commit_sha: Option<String>,
    rollback_lock: Option<(u64, u64, u64)>,
    asset_name: String,
    asset_url: String,
    checksums_url: String,
    checksums_sig_url: String,
}

impl ReleaseChoice {
    fn short_sha(&self) -> Option<&str> {
        self.commit_sha
            .as_deref()
            .filter(|s| is_valid_hex_sha(s))
            .map(|s| &s[..s.len().min(7)])
    }

    fn version_with_sha(&self) -> String {
        let ver = self.tag.trim_start_matches(['v', 'V']);
        match self.short_sha() {
            Some(sha) => format!("{}+{}", ver, sha),
            None => ver.to_string(),
        }
    }
}

fn prompt_choice(question: &str) -> Option<u8> {
    print!("  {C_YELLOW}?{C_RESET} {}: ", question);
    let _ = io::stdout().flush();
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_ok() {
        match input.trim() {
            "1" => Some(1),
            "2" => Some(2),
            _ => None,
        }
    } else {
        None
    }
}

fn extract_release_choice(item: &serde_json::Value) -> Option<ReleaseChoice> {
    let tag = item.get("tag_name").and_then(|v| v.as_str())?;
    let assets = item.get("assets").and_then(|v| v.as_array())?;
    let mut chosen = None;
    for candidate in asset_candidates() {
        if let Some(found) = assets
            .iter()
            .find(|a| a.get("name").and_then(|v| v.as_str()) == Some(*candidate))
        {
            if let Some(url) = found.get("browser_download_url").and_then(|v| v.as_str()) {
                chosen = Some((*candidate, url.to_string()));
                break;
            }
        }
    }
    let checksums_url = assets
        .iter()
        .find(|a| a.get("name").and_then(|v| v.as_str()) == Some("SHA256SUMS.txt"))
        .and_then(|a| a.get("browser_download_url").and_then(|v| v.as_str()))?
        .to_string();
    let checksums_sig_url = assets
        .iter()
        .find(|a| a.get("name").and_then(|v| v.as_str()) == Some("SHA256SUMS.txt.sig"))
        .and_then(|a| a.get("browser_download_url").and_then(|v| v.as_str()))?
        .to_string();
    let (asset_name, asset_url) = chosen?;
    Some(ReleaseChoice {
        tag: tag.to_string(),
        commit_sha: extract_release_commit_sha(item),
        rollback_lock: extract_rollback_lock(item),
        asset_name: asset_name.to_string(),
        asset_url,
        checksums_url,
        checksums_sig_url,
    })
}

fn parse_expected_sha256(checksums: &str, filename: &str) -> Option<String> {
    for line in checksums.lines() {
        let mut parts = line.trim().split_whitespace();
        let hash = parts.next()?;
        let name = parts.next()?.trim_start_matches('*');
        if name == filename && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

fn data_directory() -> PathBuf {
    directories::ProjectDirs::from("app", "NeTracker", "NeTracker")
        .map(|d| d.data_local_dir().to_path_buf())
        .unwrap_or_else(std::env::temp_dir)
}

fn write_installed_version_file(data_dir: &Path, version: &str) {
    let clean = version.trim().trim_start_matches(['v', 'V']);
    if clean.is_empty() {
        return;
    }
    let _ = fs::create_dir_all(data_dir);
    let _ = fs::write(data_dir.join("version.txt"), clean);
}

fn locate_target_app() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("Cannot locate updater: {}", e))?;
    let dir = exe
        .parent()
        .ok_or_else(|| "Invalid updater directory.".to_string())?;

    #[cfg(target_os = "windows")]
    {
        let p = dir.join("NeTracker.exe");
        if p.is_file() {
            return Ok(p);
        }
        Err("NeTracker.exe not found in the same folder as NeTracker-Updater.exe.".into())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        for name in ["NeTracker", "netracker"] {
            let p = dir.join(name);
            if p.is_file() {
                return Ok(p);
            }
        }
        Err("NeTracker binary not found in the same folder as NeTracker-Updater.".into())
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(bundle) = dir.parent().and_then(|p| p.parent()) {
            if bundle.extension().and_then(|e| e.to_str()) == Some("app") {
                return Ok(bundle.to_path_buf());
            }
        }
        for name in ["/Applications/NeTracker.app", "/Applications/Netracker.app"] {
            let apps = PathBuf::from(name);
            if apps.is_dir() {
                return Ok(apps);
            }
        }
        Err("NeTracker.app not found.".into())
    }
}

fn countdown_and_exit(seconds: u64) {
    println!();
    for s in (1..=seconds).rev() {
        print!("\r{C_MUTED}Closing in {}s...{C_RESET}   ", s);
        let _ = io::stdout().flush();
        thread::sleep(Duration::from_secs(1));
    }
    println!("\r{C_MUTED}Done.               {C_RESET}");
}

fn print_banner() {
    println!();
    println!("{C_GREEN}{C_BOLD}  ┌──────────────────────────────────────────┐{C_RESET}");
    println!("{C_GREEN}{C_BOLD}  │       NeTracker Standalone Updater       │{C_RESET}");
    println!("{C_GREEN}{C_BOLD}  └──────────────────────────────────────────┘{C_RESET}");
    println!();
}

fn draw_progress(downloaded: u64, total: u64) {
    let width = 24usize;
    let pct = if total > 0 {
        (downloaded as f64 / total as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let filled = (pct * width as f64).round() as usize;
    let bar: String = "█".repeat(filled) + &"░".repeat(width.saturating_sub(filled));
    let dl_mb = downloaded as f64 / (1024.0 * 1024.0);
    let tot_mb = total as f64 / (1024.0 * 1024.0);
    print!(
        "\r  {C_GREEN}[{bar}]{C_RESET} {C_BOLD}{:>3}%{C_RESET}  {C_MUTED}({:.2} / {:.2} MB){C_RESET}",
        (pct * 100.0).round() as u32,
        dl_mb,
        tot_mb
    );
    let _ = io::stdout().flush();
}

#[derive(Debug, PartialEq, Eq)]
enum UpdateDecision<T> {
    OfficialOnly(T),
    BothAvailable {
        official: T,
        prerelease: T,
    },
    PrereleaseAvailable {
        prerelease: T,
        same_version_commit: bool,
        official_rollback: Option<T>,
    },
    OnPrereleaseAhead {
        official: Option<T>,
    },
    UpToDate,
}

fn decide_update<T: Clone>(
    local_ver: Option<(u64, u64, u64)>,
    local_is_pre: bool,
    local_pre_num: u64,
    local_sha: Option<&str>,
    rollback_locked: bool,
    min_rollback_floor: (u64, u64, u64),
    latest_official: Option<((u64, u64, u64), T)>,
    latest_pre: Option<((u64, u64, u64), u64, Option<String>, T)>,
) -> UpdateDecision<T> {
    let Some(lv) = local_ver else {
        if let Some((_, off_val)) = latest_official {
            return UpdateDecision::OfficialOnly(off_val);
        }
        if let Some((_, _, _, pre_val)) = latest_pre {
            return UpdateDecision::PrereleaseAvailable {
                prerelease: pre_val,
                same_version_commit: false,
                official_rollback: None,
            };
        }
        return UpdateDecision::UpToDate;
    };

    // 1. Official release higher than current (or same version promoted from -test)
    if let Some((off_ver, off_val)) = &latest_official {
        if *off_ver > lv || (*off_ver == lv && local_is_pre) {
            if let Some((pre_ver, _, _, pre_val)) = &latest_pre {
                if *pre_ver > *off_ver {
                    return UpdateDecision::BothAvailable {
                        official: off_val.clone(),
                        prerelease: pre_val.clone(),
                    };
                }
            }
            return UpdateDecision::OfficialOnly(off_val.clone());
        }
    }

    // 2. Rollback is silently omitted when locked or below the compatibility floor.
    let official_rollback = if local_is_pre && !rollback_locked {
        latest_official
            .filter(|(ov, _)| *ov < lv && *ov >= min_rollback_floor)
            .map(|(_, val)| val)
    } else {
        None
    };

    if let Some((pre_ver, pre_num, pre_sha, pre_val)) = latest_pre {
        if pre_ver > lv || (local_is_pre && pre_ver == lv && pre_num > local_pre_num) {
            return UpdateDecision::PrereleaseAvailable {
                prerelease: pre_val,
                same_version_commit: false,
                official_rollback,
            };
        }
        if local_is_pre
            && pre_ver == lv
            && pre_num == local_pre_num
            && sha_differs(local_sha, pre_sha.as_deref())
        {
            return UpdateDecision::PrereleaseAvailable {
                prerelease: pre_val,
                same_version_commit: true,
                official_rollback,
            };
        }
    }

    // 3. No higher official or test release: if currently on a test pre-release, offer rollback only if unlocked
    if local_is_pre {
        return UpdateDecision::OnPrereleaseAhead {
            official: official_rollback,
        };
    }

    // 4. Official and no higher release: strictly up to date
    UpdateDecision::UpToDate
}

fn query_binary_version(target: &Path) -> Option<String> {
    #[cfg(target_os = "macos")]
    let bin = if target.join("Contents/MacOS/NeTracker").is_file() {
        target.join("Contents/MacOS/NeTracker")
    } else {
        target.join("Contents/MacOS/Netracker")
    };
    #[cfg(not(target_os = "macos"))]
    let bin = target.to_path_buf();

    let mut cmd = Command::new(&bin);
    cmd.arg("--version");
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let ver = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if parse_semver(&ver).is_some() {
        Some(ver)
    } else {
        None
    }
}

fn run_interactive() -> Result<(), String> {
    enable_ansi_colors();
    print_banner();

    let target = locate_target_app()?;
    let data_dir = data_directory();
    let installed_raw = query_binary_version(&target)
        .or_else(|| {
            fs::read_to_string(data_dir.join("version.txt"))
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        })
        .unwrap_or_else(|| {
            if env!("NETRACKER_IS_PRERELEASE") == "true" {
                format!(
                    "{}-test.{}",
                    env!("CARGO_PKG_VERSION"),
                    env!("NETRACKER_PRERELEASE_NUM")
                )
            } else {
                env!("CARGO_PKG_VERSION").to_string()
            }
        });
    let (local_ver, local_is_pre, local_pre_num, local_sha) = parse_version_and_sha(&installed_raw);

    println!("  {C_MUTED}Target:{C_RESET}  {}", target.display());
    if let Some(ref sha) = local_sha {
        let base = installed_raw.split('+').next().unwrap_or(&installed_raw);
        println!("  {C_MUTED}Current:{C_RESET} v{} ({})", base, &sha[..sha.len().min(7)]);
    } else {
        println!("  {C_MUTED}Current:{C_RESET} v{}", installed_raw);
    }
    println!();

    println!("{C_BLUE}[1/4]{C_RESET} Checking official & pre-release channels...");
    validate_https_url(API_RELEASES_URL)?;
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(30))
        .redirects(5)
        .build();

    let cache_path = data_dir.join("releases-cache.json");
    let cached: Option<serde_json::Value> = fs::read_to_string(&cache_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());
    let cached_etag = cached
        .as_ref()
        .and_then(|c| c.get("etag").and_then(|v| v.as_str()))
        .map(|s| s.to_string());
    let cached_body = cached
        .as_ref()
        .and_then(|c| c.get("body").and_then(|v| v.as_str()))
        .map(|s| s.to_string());

    let mut req = agent
        .get(API_RELEASES_URL)
        .set("User-Agent", "NeTracker-Updater")
        .set("Accept", "application/vnd.github+json");
    if let Some(ref etag) = cached_etag {
        if cached_body.is_some() {
            req = req.set("If-None-Match", etag);
        }
    }

    let raw_body = match req.call() {
        Ok(resp) if resp.status() == 304 => cached_body
            .ok_or_else(|| "GitHub returned 304 without cached release data.".to_string())?,
        Ok(resp) => {
            let new_etag = resp.header("ETag").map(|s| s.to_string());
            let mut body = String::new();
            resp.into_reader()
                .take(MAX_API_JSON_BYTES)
                .read_to_string(&mut body)
                .map_err(|e| format!("Failed to read release response: {}", e))?;
            let cache_obj = serde_json::json!({
                "etag": new_etag,
                "body": body,
            });
            if let Ok(json_str) = serde_json::to_string(&cache_obj) {
                let _ = fs::write(&cache_path, json_str);
            }
            body
        }
        Err(ureq::Error::Status(403, resp)) | Err(ureq::Error::Status(429, resp)) => {
            if resp.header("X-RateLimit-Remaining") == Some("0") {
                return Err("GitHub API rate limit reached. Please try again later.".into());
            }
            return Err("GitHub API access denied or rate limited. Please try again later.".into());
        }
        Err(e) => return Err(format!("Failed to reach GitHub: {}", e)),
    };

    let mut list: Vec<serde_json::Value> =
        serde_json::from_str(&raw_body).map_err(|e| format!("Invalid release JSON: {}", e))?;

    let mut latest_official: Option<((u64, u64, u64), ReleaseChoice)> = None;
    let mut latest_pre: Option<((u64, u64, u64), u64, Option<String>, ReleaseChoice)> = None;

    for item in &list {
        if item.get("draft").and_then(|v| v.as_bool()).unwrap_or(false) {
            continue;
        }
        let is_pre = item
            .get("prerelease")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let Some(choice) = extract_release_choice(item) else {
            continue;
        };
        let Some(ver) = parse_semver(&choice.tag) else {
            continue;
        };
        if is_pre {
            let pre_num = parse_prerelease_num(&choice.tag).unwrap_or(0);
            if latest_pre
                .as_ref()
                .map(|(v, n, _, _)| (ver, pre_num) > (*v, *n))
                .unwrap_or(true)
            {
                let sha = choice.commit_sha.clone();
                latest_pre = Some((ver, pre_num, sha, choice));
            }
        } else if latest_official
            .as_ref()
            .map(|(v, _)| ver > *v)
            .unwrap_or(true)
        {
            latest_official = Some((ver, choice));
        }
    }

    // Fallback: if 100 releases were all pre-releases, query /releases/latest directly.
    if latest_official.is_none() && validate_https_url(API_LATEST_RELEASE_URL).is_ok() {
        if let Ok(resp) = agent
            .get(API_LATEST_RELEASE_URL)
            .set("User-Agent", "NeTracker-Updater")
            .set("Accept", "application/vnd.github+json")
            .call()
        {
            let mut body = String::new();
            if resp
                .into_reader()
                .take(MAX_API_JSON_BYTES)
                .read_to_string(&mut body)
                .is_ok()
            {
                if let Ok(item) = serde_json::from_str::<serde_json::Value>(&body) {
                    if !item.get("draft").and_then(|v| v.as_bool()).unwrap_or(false) {
                        if let Some(choice) = extract_release_choice(&item) {
                            if let Some(ver) = parse_semver(&choice.tag) {
                                latest_official = Some((ver, choice));
                                list.push(item);
                            }
                        }
                    }
                }
            }
        }
    }

    let mut effective_floor = compiled_min_rollback_version();
    if let Some(lv) = local_ver {
        let local_key = semver_order_key(lv, local_is_pre, local_pre_num);
        for item in &list {
            if item.get("draft").and_then(|v| v.as_bool()).unwrap_or(false) {
                continue;
            }
            let Some(tag) = item.get("tag_name").and_then(|v| v.as_str()) else {
                continue;
            };
            let Some(ver) = parse_semver(tag) else {
                continue;
            };
            let rel_is_pre = item
                .get("prerelease")
                .and_then(|v| v.as_bool())
                .unwrap_or_else(|| tag.contains('-'));
            let rel_pre_num = if rel_is_pre {
                parse_prerelease_num(tag).unwrap_or(0)
            } else {
                0
            };
            if semver_order_key(ver, rel_is_pre, rel_pre_num) <= local_key {
                if let Some(lock) = extract_rollback_lock(item) {
                    if lock > effective_floor {
                        effective_floor = lock;
                    }
                }
            }
        }
    }

    let decision = decide_update(
        local_ver,
        local_is_pre,
        local_pre_num,
        local_sha.as_deref(),
        is_rollback_locked(),
        effective_floor,
        latest_official,
        latest_pre,
    );
    let chosen = match decision {
        UpdateDecision::OfficialOnly(choice) => {
            println!(
                "  {C_GREEN}✓{C_RESET} Official release available: {C_BOLD}{}{C_RESET}",
                choice.tag
            );
            if let Some(lock) = choice.rollback_lock {
                if local_ver.map(|lv| lock > lv).unwrap_or(false) {
                    println!(
                        "  {C_YELLOW}!{C_RESET} One-way upgrade: cannot roll back below {C_BOLD}{}{C_RESET} after installing.",
                        format_semver(lock)
                    );
                }
            }
            if prompt_yes_no(&format!("Download and install official {}?", choice.tag)) {
                choice
            } else {
                println!("  {C_MUTED}Cancelled. Staying on current version.{C_RESET}");
                return Ok(());
            }
        }
        UpdateDecision::BothAvailable {
            official,
            prerelease,
        } => {
            println!(
                "  {C_GREEN}✓{C_RESET} Official release available: {C_BOLD}{}{C_RESET}",
                official.tag
            );
            println!(
                "  {C_YELLOW}!{C_RESET} Newer test pre-release also available: {C_BOLD}{}{C_RESET} (may contain bugs)",
                prerelease.tag
            );
            match prompt_choice(&format!(
                "[1] Official {}  [2] Test {}  [N] Cancel",
                official.tag, prerelease.tag
            )) {
                Some(1) => official,
                Some(2) => prerelease,
                _ => {
                    println!("  {C_MUTED}Cancelled. Staying on current version.{C_RESET}");
                    return Ok(());
                }
            }
        }
        UpdateDecision::PrereleaseAvailable {
            prerelease,
            same_version_commit,
            official_rollback,
        } => {
            if same_version_commit {
                let lsha = local_sha
                    .as_deref()
                    .map(|s| &s[..s.len().min(7)])
                    .unwrap_or("unknown");
                let rsha = prerelease.short_sha().unwrap_or("unknown");
                println!(
                    "  {C_YELLOW}!{C_RESET} New commit available for {C_BOLD}{}{C_RESET} ({} → {}).",
                    prerelease.tag, lsha, rsha
                );
            } else {
                println!("  {C_GREEN}✓{C_RESET} Official channel is up to date.");
                println!(
                    "  {C_YELLOW}!{C_RESET} Test pre-release {C_BOLD}{}{C_RESET} is available and may contain bugs.",
                    prerelease.tag
                );
            }
            if let Some(lock) = prerelease.rollback_lock {
                if local_ver.map(|lv| lock > lv).unwrap_or(false) {
                    println!(
                        "  {C_YELLOW}!{C_RESET} One-way upgrade: cannot roll back below {C_BOLD}{}{C_RESET} after installing.",
                        format_semver(lock)
                    );
                }
            }
            if let Some(off) = official_rollback {
                match prompt_choice(&format!(
                    "[1] Update to {}  [2] Switch to official {}  [N] Cancel",
                    prerelease.tag, off.tag
                )) {
                    Some(1) => prerelease,
                    Some(2) => off,
                    _ => {
                        println!("  {C_MUTED}Cancelled. Staying on current version.{C_RESET}");
                        return Ok(());
                    }
                }
            } else {
                let q = if same_version_commit {
                    format!("Update test build {}?", prerelease.tag)
                } else {
                    format!("Try test pre-release {}?", prerelease.tag)
                };
                if prompt_yes_no(&q) {
                    prerelease
                } else {
                    println!("  {C_MUTED}Cancelled. Staying on current version.{C_RESET}");
                    return Ok(());
                }
            }
        }
        UpdateDecision::OnPrereleaseAhead { official } => {
            println!(
                "  {C_GREEN}✓{C_RESET} Already up to date (test pre-release {C_BOLD}v{}{C_RESET}).",
                installed_raw
            );
            if let Some(off) = official {
                println!(
                    "  {C_MUTED}Latest official release is {}. You can roll back if needed.{C_RESET}",
                    off.tag
                );
                if prompt_yes_no(&format!("Switch back to official {}?", off.tag)) {
                    off
                } else {
                    println!("  {C_MUTED}Cancelled. Staying on current version.{C_RESET}");
                    return Ok(());
                }
            } else {
                return Ok(());
            }
        }
        UpdateDecision::UpToDate => {
            println!(
                "  {C_GREEN}✓{C_RESET} Already up to date ({C_BOLD}v{}{C_RESET}).",
                installed_raw
            );
            return Ok(());
        }
    };
    let tag = chosen.tag.clone();
    let want_asset = chosen.asset_name.clone();
    let asset_url = chosen.asset_url.clone();
    let checksums_url = chosen.checksums_url.clone();
    let checksums_sig_url = chosen.checksums_sig_url.clone();
    let stored_version = chosen.version_with_sha();

    validate_https_url(&asset_url)?;
    validate_https_url(&checksums_url)?;
    validate_https_url(&checksums_sig_url)?;

    let staging_dir = data_dir.join(format!("update-staging-{}", std::process::id()));
    let _ = fs::remove_dir_all(&staging_dir);
    fs::create_dir_all(&staging_dir).map_err(|e| format!("Cannot create staging dir: {}", e))?;
    let _cleanup = CleanupGuard {
        dir: staging_dir.clone(),
    };

    println!();
    println!("{C_BLUE}[2/4]{C_RESET} Downloading {C_BOLD}{}{C_RESET}...", want_asset);

    let mut checksums_bytes = Vec::new();
    agent
        .get(&checksums_url)
        .set("User-Agent", "NeTracker-Updater")
        .call()
        .map_err(|e| format!("Failed to fetch SHA256SUMS.txt: {}", e))?
        .into_reader()
        .take(MAX_CHECKSUMS_BYTES)
        .read_to_end(&mut checksums_bytes)
        .map_err(|e| format!("Failed to read SHA256SUMS.txt: {}", e))?;

    let mut sig_bytes = Vec::new();
    agent
        .get(&checksums_sig_url)
        .set("User-Agent", "NeTracker-Updater")
        .call()
        .map_err(|e| format!("Failed to fetch SHA256SUMS.txt.sig: {}", e))?
        .into_reader()
        .take(MAX_SIG_BYTES)
        .read_to_end(&mut sig_bytes)
        .map_err(|e| format!("Failed to read SHA256SUMS.txt.sig: {}", e))?;

    let pub_key = decode_hex_32(env!("NETRACKER_UPDATER_PUBLIC_KEY"))
        .ok_or_else(|| "Invalid compiled updater public key.".to_string())?;
    verify_checksums_signature(&checksums_bytes, &sig_bytes, &pub_key)?;

    let checksums = std::str::from_utf8(&checksums_bytes)
        .map_err(|_| "Invalid UTF-8 in SHA256SUMS.txt.".to_string())?;

    let expected_hash = parse_expected_sha256(&checksums, &want_asset)
        .ok_or_else(|| format!("SHA-256 entry missing for {}.", want_asset))?;

    let resp = agent
        .get(&asset_url)
        .set("User-Agent", "NeTracker-Updater")
        .call()
        .map_err(|e| format!("Download failed: {}", e))?;
    validate_https_url(resp.get_url())?;

    let content_len = resp
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    if content_len > max_asset_bytes() {
        return Err(format!("Update archive exceeds {} MB safety limit.", max_asset_mb()));
    }

    let staged_path = staging_dir.join(&want_asset);
    let mut reader = resp.into_reader();
    let mut out = File::create(&staged_path).map_err(|e| format!("Create error: {}", e))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; STREAM_BUF_SIZE];
    let mut downloaded = 0u64;
    let mut last_draw = Instant::now();

    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("Download interrupted: {}", e))?;
        if n == 0 {
            break;
        }
        downloaded = downloaded.saturating_add(n as u64);
        if downloaded > max_asset_bytes() {
            return Err(format!("Update archive exceeds {} MB safety limit.", max_asset_mb()));
        }
        out.write_all(&buf[..n])
            .map_err(|e| format!("Write error: {}", e))?;
        hasher.update(&buf[..n]);
        if content_len > 0 && last_draw.elapsed() >= Duration::from_millis(75) {
            draw_progress(downloaded, content_len);
            last_draw = Instant::now();
        }
    }
    out.flush().map_err(|e| format!("Flush error: {}", e))?;
    drop(out);
    draw_progress(downloaded, content_len.max(downloaded));
    println!();

    println!();
    println!("{C_BLUE}[3/4]{C_RESET} Verifying SHA-256 integrity...");
    let actual: String = hasher
        .finalize()
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect();
    if !constant_time_eq(actual.as_bytes(), expected_hash.as_bytes()) {
        return Err("Checksum verification failed. Update aborted.".into());
    }
    println!("  {C_GREEN}✓{C_RESET} SHA-256 verified");

    println!();
    println!("{C_BLUE}[4/4]{C_RESET} Installing update...");
    if is_app_running() {
        println!(
            "  {C_YELLOW}!{C_RESET} NeTracker is running — please close it to continue..."
        );
        while is_app_running() {
            thread::sleep(Duration::from_millis(300));
        }
    }

    #[cfg(target_os = "windows")]
    replace_windows(&target, &staged_path, false)?;

    #[cfg(all(unix, not(target_os = "macos")))]
    replace_linux(0, &target, &staged_path, false)?;

    #[cfg(target_os = "macos")]
    replace_macos(0, &target, &staged_path, false)?;

    write_installed_version_file(&data_dir, &stored_version);
    println!(
        "  {C_GREEN}✓{C_RESET} Updated to {C_BOLD}{}{C_RESET}. You can now launch NeTracker.",
        tag
    );
    Ok(())
}

fn run_silent(args: SilentArgs) {
    let _cleanup = CleanupGuard {
        dir: args.staging_dir.clone(),
    };

    if args.sha256.len() != 64 || !args.sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
        return;
    }

    let target_name = args
        .target
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !args.target.exists() || !target_name.contains("netracker") {
        return;
    }

    let Ok(canon_staging) = fs::canonicalize(&args.staging_dir) else {
        return;
    };
    let Ok(canon_staged) = fs::canonicalize(&args.staged) else {
        return;
    };
    if !canon_staged.starts_with(&canon_staging) || !verify_file_sha256(&canon_staged, &args.sha256)
    {
        return;
    }

    request_graceful_exit(&args.token);

    #[cfg(target_os = "windows")]
    let res = replace_windows(&args.target, &canon_staged, true);

    #[cfg(all(unix, not(target_os = "macos")))]
    let res = replace_linux(args.pid, &args.target, &canon_staged, true);

    #[cfg(target_os = "macos")]
    let res = replace_macos(args.pid, &args.target, &canon_staged, true);

    if res.is_ok() {
        if let Some(ref ver) = args.version {
            write_installed_version_file(&data_directory(), ver);
        }
    }
}

fn main() {
    #[cfg(target_os = "windows")]
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let old_updater = dir.join(".NeTracker-Updater.exe.old");
            if old_updater.is_file() {
                let _ = fs::remove_file(old_updater);
            }
        }
    }

    let raw: Vec<String> = std::env::args().skip(1).collect();
    if raw.iter().any(|a| a == "--silent") {
        if let Some(args) = parse_silent_args(&raw) {
            run_silent(args);
        }
        return;
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    if maybe_relaunch_in_terminal(&raw) {
        return;
    }

    match run_interactive() {
        Ok(()) => {}
        Err(err) => {
            println!();
            println!("  {C_RED}✗ Error:{C_RESET} {}", err);
        }
    }
    countdown_and_exit(5);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_version_and_sha_extracts_metadata() {
        assert_eq!(
            parse_version_and_sha("0.4.3-test.2+ABCDEF1"),
            (Some((0, 4, 3)), true, 2, Some("abcdef1".into()))
        );
        assert_eq!(
            parse_version_and_sha("0.4.3-test+ABCDEF1"),
            (Some((0, 4, 3)), true, 0, Some("abcdef1".into()))
        );
        assert_eq!(
            parse_version_and_sha("v0.4.2+867f1b3"),
            (Some((0, 4, 2)), false, 0, Some("867f1b3".into()))
        );
        assert_eq!(
            parse_version_and_sha("0.4.1"),
            (Some((0, 4, 1)), false, 0, None)
        );
    }

    #[test]
    fn extract_rollback_lock_parses_tag() {
        let v1 = serde_json::json!({ "body": "`v0.4.4` | Rollback-Lock: `v0.4.0`" });
        assert_eq!(extract_rollback_lock(&v1), Some((0, 4, 0)));
        let v2 = serde_json::json!({ "body": "no lock" });
        assert_eq!(extract_rollback_lock(&v2), None);
    }

    #[test]
    fn official_update_takes_priority() {
        let d = decide_update(
            Some((0, 3, 9)),
            false,
            0,
            None,
            false,
            (0, 4, 0),
            Some(((0, 3, 10), "v0.3.10")),
            None,
        );
        assert_eq!(d, UpdateDecision::OfficialOnly("v0.3.10"));
    }

    #[test]
    fn both_official_and_newer_prerelease_offered() {
        let d = decide_update(
            Some((0, 4, 0)),
            true,
            1,
            Some("1111111"),
            false,
            (0, 4, 0),
            Some(((0, 4, 2), "v0.4.2")),
            Some(((0, 4, 3), 1, Some("3333333".into()), "v0.4.3-test.1")),
        );
        assert_eq!(
            d,
            UpdateDecision::BothAvailable {
                official: "v0.4.2",
                prerelease: "v0.4.3-test.1",
            }
        );
    }

    #[test]
    fn test_promoted_to_same_official_updates() {
        let d = decide_update(
            Some((0, 3, 10)),
            true,
            1,
            Some("1111111"),
            true,
            (0, 4, 0),
            Some(((0, 3, 10), "v0.3.10")),
            Some(((0, 3, 10), 1, Some("1111111".into()), "v0.3.10-test.1")),
        );
        assert_eq!(d, UpdateDecision::OfficialOnly("v0.3.10"));
    }

    #[test]
    fn official_sees_newer_prerelease() {
        let d = decide_update(
            Some((0, 3, 9)),
            false,
            0,
            Some("1111111"),
            false,
            (0, 4, 0),
            Some(((0, 3, 9), "v0.3.9")),
            Some(((0, 3, 10), 1, Some("2222222".into()), "v0.3.10-test.1")),
        );
        assert_eq!(
            d,
            UpdateDecision::PrereleaseAvailable {
                prerelease: "v0.3.10-test.1",
                same_version_commit: false,
                official_rollback: None,
            }
        );
    }

    #[test]
    fn prerelease_same_version_new_commit_detected() {
        let d = decide_update(
            Some((0, 4, 3)),
            true,
            1,
            Some("1111111"),
            false,
            (0, 4, 0),
            Some(((0, 4, 2), "v0.4.2")),
            Some(((0, 4, 3), 1, Some("2222222".into()), "v0.4.3-test.1")),
        );
        assert_eq!(
            d,
            UpdateDecision::PrereleaseAvailable {
                prerelease: "v0.4.3-test.1",
                same_version_commit: true,
                official_rollback: Some("v0.4.2"),
            }
        );
    }

    #[test]
    fn prerelease_ahead_same_commit_hidden_when_locked() {
        let d = decide_update(
            Some((0, 5, 1)),
            true,
            1,
            Some("867f1b3"),
            true,
            (0, 4, 0),
            Some(((0, 4, 4), "v0.4.4")),
            Some(((0, 5, 1), 1, Some("867f1b3abcdef".into()), "v0.5.1-test.1")),
        );
        assert_eq!(d, UpdateDecision::OnPrereleaseAhead { official: None });
    }

    #[test]
    fn prerelease_ahead_same_commit_hidden_by_floor() {
        let d = decide_update(
            Some((0, 5, 1)),
            true,
            1,
            Some("867f1b3"),
            false,
            (0, 5, 0),
            Some(((0, 4, 4), "v0.4.4")),
            Some(((0, 5, 1), 1, Some("867f1b3abcdef".into()), "v0.5.1-test.1")),
        );
        assert_eq!(d, UpdateDecision::OnPrereleaseAhead { official: None });
    }

    #[test]
    fn official_latest_ignores_same_version_prerelease_sha() {
        let d = decide_update(
            Some((0, 4, 2)),
            false,
            0,
            Some("1111111"),
            false,
            (0, 4, 0),
            Some(((0, 4, 2), "v0.4.2")),
            Some(((0, 4, 2), 1, Some("2222222".into()), "v0.4.2-test.1")),
        );
        assert_eq!(d, UpdateDecision::UpToDate);
    }

    #[test]
    fn official_latest_never_offers_rollback() {
        let d: UpdateDecision<&str> = decide_update(
            Some((0, 3, 9)),
            false,
            0,
            None,
            false,
            (0, 4, 0),
            Some(((0, 3, 9), "v0.3.9")),
            None,
        );
        assert_eq!(d, UpdateDecision::UpToDate);
    }
}
