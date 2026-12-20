use super::{Backend, Delta};

use std::{
    collections::HashMap,
    time::Instant,
};

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Row {
    pid: u32,
    padding: u32,
    down: u64,
    up: u64,
}

extern "C" {
    fn nt_start() -> u32;

    fn nt_status() -> u32;

    fn nt_stop();

    fn nt_read(
        output: *mut Row,
        capacity: usize,
    ) -> usize;

    fn nt_name(
        pid: u32,
        output: *mut u8,
        capacity: i32,
    ) -> i32;
}

#[derive(Default)]
pub struct WindowsBackend {
    names: HashMap<u32, (String, Instant)>,
}

impl WindowsBackend {
    fn name(&mut self, pid: u32) -> String {
        if pid == 4 {
            return "System".into();
        }

        if pid == 0 {
            return "Unattributed".into();
        }

        if let Some((name, time)) = self.names.get(&pid) {
            if time.elapsed().as_secs() < 5 {
                return name.clone();
            }
        }

        let mut buffer = [0u8; 2048];

        let length = unsafe {
            nt_name(
                pid,
                buffer.as_mut_ptr(),
                buffer.len() as i32,
            )
        };

        if length <= 0 {
            return format!("Unknown (PID {})", pid);
        }

        let name = String::from_utf8_lossy(
            &buffer[..length as usize]
        ).into_owned();

        self.names.insert(
            pid,
            (name.clone(), Instant::now()),
        );

        name
    }
}

impl Backend for WindowsBackend {
    fn start(&mut self) -> Result<(), String> {
        let result = unsafe { nt_start() };

        match result {
            0 => Ok(()),

            5 => Err(
                "Network monitoring requires administrator access. \
                 Close Netracker and select Run as administrator."
                    .into(),
            ),

            183 => Err(
                "The Netracker ETW session is already active."
                    .into(),
            ),

            code => Err(format!(
                "Windows ETW error: {}",
                code
            )),
        }
    }

    fn collect(&mut self) -> Result<Vec<Delta>, String> {
        let status = unsafe { nt_status() };

        if status != 0 {
            return Err(format!("ETW error: {}", status));
        }

        let mut result = Vec::new();

        let mut rows = [Row::default(); 512];

        loop {
            let count = unsafe {
                nt_read(
                    rows.as_mut_ptr(),
                    rows.len(),
                )
            };

            for row in &rows[..count] {
                result.push(Delta {
                    name: self.name(row.pid),
                    download: row.down,
                    upload: row.up,
                });
            }

            if count < rows.len() {
                break;
            }
        }

        self.names.retain(|_, (_, timestamp)| {
            timestamp.elapsed().as_secs() < 60
        });

        Ok(result)
    }

    fn stop(&mut self) {
        unsafe { nt_stop() }
    }
}
