use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    time::Duration,
};

const LOOPBACK_ADDR: &str = "127.0.0.1:47391";
const MSG_SHOW: &[u8] = b"NETRACKER_SHOW\n";
const MSG_OK: &[u8] = b"NETRACKER_OK\n";

pub struct SingleInstanceServer {
    listener: Option<TcpListener>,
}

impl SingleInstanceServer {
    pub fn poll_show(&self) -> bool {
        let Some(listener) = &self.listener else {
            return false;
        };

        let mut should_show = false;
        while let Ok((mut stream, _)) = listener.accept() {
            let _ = stream.set_read_timeout(Some(Duration::from_millis(100)));
            let _ = stream.set_write_timeout(Some(Duration::from_millis(100)));
            let mut buf = [0u8; 64];
            if let Ok(n) = stream.read(&mut buf) {
                if buf[..n].starts_with(MSG_SHOW) {
                    let _ = stream.write_all(MSG_OK);
                    should_show = true;
                }
            }
        }
        should_show
    }
}

pub enum InstanceLock {
    Primary(SingleInstanceServer),
    Secondary,
}

pub fn acquire() -> InstanceLock {
    match TcpListener::bind(LOOPBACK_ADDR) {
        Ok(listener) => {
            let _ = listener.set_nonblocking(true);
            InstanceLock::Primary(SingleInstanceServer {
                listener: Some(listener),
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
            InstanceLock::Primary(SingleInstanceServer { listener: None })
        }
    }
}
