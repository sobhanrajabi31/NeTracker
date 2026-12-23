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

/// Recursively scan `root` for `.exe` files using BFS, ordered from shallowest
/// directory depth downward so top-level executables receive higher priority.
pub fn scan_folder_exes(root: &std::path::Path) -> Vec<String> {
    use std::collections::{HashSet, VecDeque};

    const MAX_DEPTH: usize = 12;
    const MAX_DIRS: usize = 2000;
    const MAX_EXES: usize = 64;

    let mut found: Vec<(usize, String)> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut queue: VecDeque<(std::path::PathBuf, usize)> = VecDeque::new();
    queue.push_back((root.to_path_buf(), 0));
    let mut visited_dirs = 0usize;

    while let Some((dir, depth)) = queue.pop_front() {
        if visited_dirs >= MAX_DIRS {
            break;
        }
        visited_dirs += 1;

        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };

        for entry in entries.flatten() {
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if ft.is_symlink() {
                continue;
            }
            let path = entry.path();
            if ft.is_dir() {
                if depth < MAX_DEPTH {
                    queue.push_back((path, depth + 1));
                }
            } else if ft.is_file() {
                let is_exe = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("exe"))
                    .unwrap_or(false);
                if is_exe {
                    let s = path.to_string_lossy().to_string();
                    let key = s.to_lowercase();
                    if seen.insert(key) {
                        found.push((depth, s));
                    }
                }
            }
        }
    }

    found.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase())));
    found.into_iter().take(MAX_EXES).map(|(_, p)| p).collect()
}

pub fn shared_priority_label(rank: usize) -> &'static str {
    match rank {
        0 => "Shared High",
        1 => "Shared Medium",
        2 => "Shared Normal",
        _ => "Shared Low",
    }
}

/// Merge active profile apps (primary DSCP tiers 46/40/34/30) and shared
/// "Always Allowed" apps (lower DSCP tiers 26/18/14/10), deduplicating
/// case-insensitively so every primary app strictly outranks every shared app.
pub fn merge_ordered_apps(
    profile_apps: &[String],
    shared_apps: &[String],
) -> Vec<(String, &'static str)> {
    let mut merged: Vec<(String, &'static str)> = Vec::new();

    for (idx, path) in profile_apps.iter().enumerate() {
        let lower = path.to_lowercase();
        if merged.iter().any(|(p, _)| p.to_lowercase() == lower) {
            continue;
        }
        let dscp = match idx {
            0 => "46",
            1 => "40",
            2 => "34",
            _ => "30",
        };
        merged.push((path.clone(), dscp));
    }

    let mut shared_rank = 0usize;
    for path in shared_apps {
        let lower = path.to_lowercase();
        if merged.iter().any(|(p, _)| p.to_lowercase() == lower) {
            continue;
        }
        let dscp = match shared_rank {
            0 => "26",
            1 => "18",
            2 => "14",
            _ => "10",
        };
        merged.push((path.clone(), dscp));
        shared_rank += 1;
    }

    merged
}

#[cfg(target_os = "windows")]
mod imp {
    use super::merge_ordered_apps;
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
        fn nt_pick_folder(out_utf8: *mut u8, capacity: i32) -> i32;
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

        pub fn pick_folder() -> Option<String> {
            let mut buf = vec![0u8; 4096];
            let len = unsafe { nt_pick_folder(buf.as_mut_ptr(), buf.len() as i32) };
            if len > 0 {
                String::from_utf8(buf[..len as usize].to_vec()).ok()
            } else {
                None
            }
        }

        fn run_ps(script: &str) {
            let _ = Command::new("powershell.exe")
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-WindowStyle",
                    "Hidden",
                    "-Command",
                    script,
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
        }

        pub fn cleanup_stale() {
            Self::run_ps(
                "Remove-NetQosPolicy -Name 'NeTrackerFocus_*' -PolicyStore ActiveStore -Confirm:$false -ErrorAction SilentlyContinue | Out-Null",
            );
            for i in 0..32 {
                let key = format!(r"{}\NeTrackerFocus_{}", QOS_BASE, i);
                let _ = Command::new("reg")
                    .args(["delete", &key, "/f"])
                    .creation_flags(CREATE_NO_WINDOW)
                    .output();
            }
        }

        fn clear_qos(&mut self) {
            Self::run_ps(
                "Remove-NetQosPolicy -Name 'NeTrackerFocus_*' -PolicyStore ActiveStore -Confirm:$false -ErrorAction SilentlyContinue | Out-Null",
            );
            self.qos_count = 0;
        }

        fn apply_qos(&mut self, merged: &[(String, &'static str)]) {
            let mut script = String::from(
                "Remove-NetQosPolicy -Name 'NeTrackerFocus_*' -PolicyStore ActiveStore -Confirm:$false -ErrorAction SilentlyContinue | Out-Null;",
            );
            for (idx, (path, dscp)) in merged.iter().enumerate() {
                let Some(file_name) = Path::new(path).file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                let escaped = file_name.replace('\'', "''");
                script.push_str(&format!(
                    "New-NetQosPolicy -Name 'NeTrackerFocus_{}' -PolicyStore ActiveStore -AppPathNameMatchCondition '{}' -IPProtocolMatchCondition Both -DSCPAction {} -ErrorAction SilentlyContinue | Out-Null;",
                    idx, escaped, dscp
                ));
            }
            Self::run_ps(&script);
            self.qos_count = merged.len();
        }

        pub fn enable(&mut self, profile_apps: &[String], shared_apps: &[String]) -> Result<(), String> {
            let merged = merge_ordered_apps(profile_apps, shared_apps);
            if merged.is_empty() {
                return Err(
                    "Add at least one executable to the active profile or Always Allowed first."
                        .into(),
                );
            }

            let wide_paths: Vec<Vec<u16>> = merged
                .iter()
                .map(|(p, _)| OsStr::new(p).encode_wide().chain(std::iter::once(0)).collect())
                .collect();
            let ptrs: Vec<*const u16> = wide_paths.iter().map(|v| v.as_ptr()).collect();

            let code = unsafe { nt_focus_enable(ptrs.as_ptr(), ptrs.len() as u32) };
            match code {
                0 => {
                    self.active = true;
                    self.apply_qos(&merged);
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

        pub fn pick_folder() -> Option<String> {
            None
        }

        pub fn cleanup_stale() {}

        pub fn enable(
            &mut self,
            _profile_apps: &[String],
            _shared_apps: &[String],
        ) -> Result<(), String> {
            Err("Focus Mode is only available on Windows.".into())
        }

        pub fn disable(&mut self) {}

        pub fn is_active(&self) -> bool {
            false
        }
    }
}

pub use imp::FocusController;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primary_apps_always_outrank_shared_apps() {
        let profile = vec![r"C:\Games\cs2.exe".into(), r"C:\Games\helper.exe".into()];
        let shared = vec![r"C:\Apps\discord.exe".into(), r"C:\Apps\teamspeak.exe".into()];
        let merged = merge_ordered_apps(&profile, &shared);
        assert_eq!(merged.len(), 4);
        assert_eq!(merged[0].1, "46");
        assert_eq!(merged[1].1, "40");
        assert_eq!(merged[2].1, "26");
        assert_eq!(merged[3].1, "18");
    }

    #[test]
    fn deduplicates_case_insensitively_keeping_primary_tier() {
        let profile = vec![r"C:\Apps\Discord.exe".into()];
        let shared = vec![r"c:\apps\discord.exe".into(), r"C:\Apps\teamspeak.exe".into()];
        let merged = merge_ordered_apps(&profile, &shared);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].1, "46");
        assert_eq!(merged[1].1, "26");
    }

    #[test]
    fn scan_folder_orders_shallow_exes_first() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let bin = root.join("bin");
        let deep = bin.join("sub");
        std::fs::create_dir_all(&deep).unwrap();
        std::fs::write(root.join("launcher.exe"), b"").unwrap();
        std::fs::write(root.join("readme.txt"), b"").unwrap();
        std::fs::write(bin.join("game.exe"), b"").unwrap();
        std::fs::write(deep.join("helper.exe"), b"").unwrap();

        let exes = scan_folder_exes(root);
        assert_eq!(exes.len(), 3);
        assert!(exes[0].ends_with("launcher.exe"));
        assert!(exes[1].ends_with("game.exe"));
        assert!(exes[2].ends_with("helper.exe"));
    }
}
