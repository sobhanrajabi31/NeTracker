pub fn is_supported() -> bool {
    cfg!(target_os = "windows")
}

pub fn priority_label(rank: usize, total: usize) -> &'static str {
    if total <= 1 {
        "Exclusive"
    } else {
        match rank {
            0 => "Highest",
            1 => "High",
            2 => "Normal",
            _ => "Low",
        }
    }
}

#[cfg(target_os = "windows")]
mod imp {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::process::CommandExt;
    use std::path::Path;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const QOS_BASE: &str = r"HKLM\SOFTWARE\Policies\Microsoft\Windows\QoS";

    extern "C" {
        fn nt_focus_enable(paths: *const *const u16, count: u32) -> u32;
        fn nt_focus_disable();
        fn nt_pick_exe(out_utf8: *mut u8, capacity: i32) -> i32;
    }

    pub struct FocusController {
        active: bool,
        qos_count: usize,
    }

    impl FocusController {
        pub fn new() -> Self {
            Self {
                active: false,
                qos_count: 0,
            }
        }

        pub fn pick_exe() -> Option<String> {
            let mut buf = vec![0u8; 4096];
            let len = unsafe { nt_pick_exe(buf.as_mut_ptr(), buf.len() as i32) };
            if len > 0 {
                String::from_utf8(buf[..len as usize].to_vec()).ok()
            } else {
                None
            }
        }

        fn clear_qos(&mut self) {
            for i in 0..self.qos_count.max(16) {
                let key = format!(r"{}\NeTrackerFocus_{}", QOS_BASE, i);
                let _ = Command::new("reg")
                    .args(["delete", &key, "/f"])
                    .creation_flags(CREATE_NO_WINDOW)
                    .output();
            }
            self.qos_count = 0;
        }

        fn apply_qos(&mut self, apps: &[String]) {
            self.clear_qos();
            for (idx, path) in apps.iter().enumerate() {
                let Some(file_name) = Path::new(path).file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                let dscp = match idx {
                    0 => "46",
                    1 => "34",
                    2 => "26",
                    3 => "18",
                    _ => "10",
                };
                let key = format!(r"{}\NeTrackerFocus_{}", QOS_BASE, idx);
                let _ = Command::new("reg")
                    .args(["add", &key, "/v", "Version", "/t", "REG_SZ", "/d", "1.0", "/f"])
                    .creation_flags(CREATE_NO_WINDOW)
                    .output();
                let _ = Command::new("reg")
                    .args(["add", &key, "/v", "Application Name", "/t", "REG_SZ", "/d", file_name, "/f"])
                    .creation_flags(CREATE_NO_WINDOW)
                    .output();
                let _ = Command::new("reg")
                    .args(["add", &key, "/v", "Protocol", "/t", "REG_SZ", "/d", "*", "/f"])
                    .creation_flags(CREATE_NO_WINDOW)
                    .output();
                let _ = Command::new("reg")
                    .args(["add", &key, "/v", "DSCP Value", "/t", "REG_SZ", "/d", dscp, "/f"])
                    .creation_flags(CREATE_NO_WINDOW)
                    .output();
            }
            self.qos_count = apps.len();
        }

        pub fn enable(&mut self, apps: &[String]) -> Result<(), String> {
            if apps.is_empty() {
                return Err("Add at least one executable first.".into());
            }

            let wide_paths: Vec<Vec<u16>> = apps
                .iter()
                .map(|p| OsStr::new(p).encode_wide().chain(std::iter::once(0)).collect())
                .collect();
            let ptrs: Vec<*const u16> = wide_paths.iter().map(|v| v.as_ptr()).collect();

            let code = unsafe { nt_focus_enable(ptrs.as_ptr(), ptrs.len() as u32) };
            match code {
                0 => {
                    self.active = true;
                    self.apply_qos(apps);
                    Ok(())
                }
                5 => Err("Focus Mode requires administrator access.".into()),
                2 => Err("Selected executable path was not found.".into()),
                c => Err(format!("Windows WFP error: {}", c)),
            }
        }

        pub fn disable(&mut self) {
            if self.active || self.qos_count > 0 {
                unsafe { nt_focus_disable() };
                self.clear_qos();
                self.active = false;
            }
        }

        pub fn is_active(&self) -> bool {
            self.active
        }
    }

    impl Drop for FocusController {
        fn drop(&mut self) {
            self.disable();
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod imp {
    pub struct FocusController;

    impl FocusController {
        pub fn new() -> Self {
            Self
        }

        pub fn pick_exe() -> Option<String> {
            None
        }

        pub fn enable(&mut self, _apps: &[String]) -> Result<(), String> {
            Err("Focus Mode is only available on Windows.".into())
        }

        pub fn disable(&mut self) {}

        pub fn is_active(&self) -> bool {
            false
        }
    }
}

pub use imp::FocusController;
