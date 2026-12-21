use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub const LOOPBACK_ADDR: &str = "127.0.0.1:47391";
const MSG_SHOW: &[u8] = b"NETRACKER_SHOW\n";
const MSG_OK: &[u8] = b"NETRACKER_OK\n";
const MSG_EXIT_PREFIX: &[u8] = b"NETRACKER_EXIT_FOR_UPDATE ";
const MSG_BYE: &[u8] = b"NETRACKER_BYE\n";

pub enum InstanceEvent {
    Show,
    ExitForUpdate,
}

pub struct SingleInstanceServer {
    listener: Option<TcpListener>,
    exit_token: String,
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

impl SingleInstanceServer {
    pub fn exit_token(&self) -> &str {
        &self.exit_token
    }

    pub fn poll(&self) -> Option<InstanceEvent> {
        let Some(listener) = &self.listener else {
            return None;
        };

        let mut event = None;
        while let Ok((mut stream, _)) = listener.accept() {
            let _ = stream.set_read_timeout(Some(Duration::from_millis(100)));
            let _ = stream.set_write_timeout(Some(Duration::from_millis(100)));
            let mut buf = [0u8; 160];
            if let Ok(n) = stream.read(&mut buf) {
                let data = &buf[..n];
                if data.starts_with(MSG_SHOW) {
                    let _ = stream.write_all(MSG_OK);
                    if event.is_none() {
                        event = Some(InstanceEvent::Show);
                    }
                } else if data.starts_with(MSG_EXIT_PREFIX) {
                    let token = data[MSG_EXIT_PREFIX.len()..]
                        .split(|&b| b == b'\n' || b == b'\r' || b == b' ')
                        .next()
                        .unwrap_or(&[]);
                    if !self.exit_token.is_empty()
                        && constant_time_eq(token, self.exit_token.as_bytes())
                    {
                        let _ = stream.write_all(MSG_BYE);
                        event = Some(InstanceEvent::ExitForUpdate);
                    }
                }
            }
        }
        event
    }
}

pub enum InstanceLock {
    Primary(SingleInstanceServer),
    Secondary,
}

pub fn acquire() -> InstanceLock {
    let exit_token = generate_token();
    match TcpListener::bind(LOOPBACK_ADDR) {
        Ok(listener) => {
            let _ = listener.set_nonblocking(true);
            InstanceLock::Primary(SingleInstanceServer {
                listener: Some(listener),
                exit_token,
            })
        }
        Err(_) => {
            if let Ok(addr) = LOOPBACK_ADDR.parse() {
                if let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(300))
                {
                    let _ = stream.set_read_timeout(Some(Duration::from_millis(300)));
                    let _ = stream.set_write_timeout(Some(Duration::from_millis(300)));
                    if stream.write_all(MSG_SHOW).is_ok() {
                        let mut buf = [0u8; 32];
                        if let Ok(n) = stream.read(&mut buf) {
                            if buf[..n].starts_with(MSG_OK) {
                                return InstanceLock::Secondary;
                            }
                        }
                    }
                }
            }
            // Port is occupied by an unrelated process; continue without failing.
            InstanceLock::Primary(SingleInstanceServer {
                listener: None,
                exit_token,
            })
        }
    }
}

pub fn send_exit_for_update(token: &str) -> bool {
    let Ok(addr) = LOOPBACK_ADDR.parse() else {
        return false;
    };
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(500)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    let msg = format!("NETRACKER_EXIT_FOR_UPDATE {}\n", token);
    if stream.write_all(msg.as_bytes()).is_err() {
        return false;
    }
    let mut buf = [0u8; 32];
    match stream.read(&mut buf) {
        Ok(n) => buf[..n].starts_with(MSG_BYE),
        Err(_) => false,
    }
}
