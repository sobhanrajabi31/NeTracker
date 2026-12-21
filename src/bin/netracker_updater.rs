#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Write},
    net::TcpStream,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

const LOOPBACK_ADDR: &str = "127.0.0.1:47391";
const STREAM_BUF_SIZE: usize = 64 * 1024;

struct CleanupGuard {
    dir: PathBuf,
}

impl Drop for CleanupGuard {
    fn drop(&mut self) {
        if !self.dir.as_os_str().is_empty() && self.dir.exists() {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }
}

struct Args {
    #[allow(dead_code)]
    pid: u32,
    target: PathBuf,
    staged: PathBuf,
    sha256: String,
    staging_dir: PathBuf,
    token: String,
}

fn parse_args() -> Option<Args> {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut pid = None;
    let mut target = None;
    let mut staged = None;
    let mut sha256 = None;
    let mut staging_dir = None;
    let mut token = None;

    let mut i = 0;
    while i + 1 < raw.len() {
        match raw[i].as_str() {
            "--pid" => pid = raw[i + 1].parse().ok(),
            "--target" => target = Some(PathBuf::from(&raw[i + 1])),
            "--staged" => staged = Some(PathBuf::from(&raw[i + 1])),
            "--sha256" => sha256 = Some(raw[i + 1].to_ascii_lowercase()),
            "--staging-dir" => staging_dir = Some(PathBuf::from(&raw[i + 1])),
            "--token" => token = Some(raw[i + 1].clone()),
            _ => {}
        }
        i += 2;
    }

    Some(Args {
        pid: pid?,
        target: target?,
        staged: staged?,
        sha256: sha256?,
        staging_dir: staging_dir?,
        token: token?,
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

fn request_graceful_exit(token: &str) {
    let Ok(addr) = LOOPBACK_ADDR.parse() else {
        return;
    };
    if let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(500)) {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
        let msg = format!("NETRACKER_EXIT_FOR_UPDATE {}\n", token);
        let _ = stream.write_all(msg.as_bytes());
        let mut buf = [0u8; 32];
        let _ = stream.read(&mut buf);
    }
}

#[cfg(unix)]
fn wait_for_exit(pid: u32) {
    let start = Instant::now();
    let timeout = Duration::from_secs(15);
    while start.elapsed() < timeout {
        let port_open = LOOPBACK_ADDR
            .parse()
            .ok()
            .and_then(|addr| TcpStream::connect_timeout(&addr, Duration::from_millis(100)).ok())
            .is_some();
        #[cfg(target_os = "linux")]
        let proc_alive = Path::new(&format!("/proc/{}", pid)).exists();
        #[cfg(not(target_os = "linux"))]
        let proc_alive = {
            let _ = pid;
            port_open
        };

        if !port_open && !proc_alive {
            break;
        }
        thread::sleep(Duration::from_millis(150));
    }
    thread::sleep(Duration::from_millis(250));
}

#[cfg(target_os = "windows")]
fn replace_windows(target: &Path, staged: &Path) -> Result<(), String> {
    let mut old_name = target.as_os_str().to_os_string();
    old_name.push(".old");
    let backup = PathBuf::from(old_name);
    let _ = fs::remove_file(&backup);

    let start = Instant::now();
    let timeout = Duration::from_secs(15);
    loop {
        match fs::rename(target, &backup) {
            Ok(()) => break,
            Err(e) if start.elapsed() < timeout => {
                let _ = e;
                thread::sleep(Duration::from_millis(150));
            }
            Err(e) => return Err(format!("Failed to move old executable: {}", e)),
        }
    }

    let install_res = match fs::rename(staged, target) {
        Ok(()) => Ok(()),
        Err(_) => fs::copy(staged, target).map(|_| ()),
    };

    if let Err(e) = install_res {
        let _ = fs::rename(&backup, target);
        return Err(format!("Failed to install new executable: {}", e));
    }

    let _ = Command::new(target).spawn();
    Ok(())
}

#[cfg(all(unix, not(target_os = "macos")))]
fn replace_linux(pid: u32, target: &Path, staged: &Path) -> Result<(), String> {
    use flate2::read::GzDecoder;
    use std::os::unix::fs::PermissionsExt;
    use tar::Archive;

    wait_for_exit(pid);

    let target_dir = target
        .parent()
        .ok_or_else(|| "Invalid target directory.".to_string())?;
    let tmp_app = target_dir.join(".netracker.new");
    let tmp_updater = target_dir.join(".netracker-updater.new");
    let _ = fs::remove_file(&tmp_app);
    let _ = fs::remove_file(&tmp_updater);

    let file = File::open(staged).map_err(|e| format!("Cannot open archive: {}", e))?;
    let dec = GzDecoder::new(file);
    let mut archive = Archive::new(dec);
    let mut found_app = false;

    for entry in archive.entries().map_err(|e| format!("Invalid archive: {}", e))? {
        let mut entry = entry.map_err(|e| format!("Corrupt entry: {}", e))?;
        let entry_type = entry.header().entry_type();
        if entry_type.is_symlink() || entry_type.is_hard_link() {
            continue;
        }
        let path = entry.path().map_err(|e| format!("Invalid path: {}", e))?;
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");
        if path.components().any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::RootDir)) {
            continue;
        }
        if file_name == "netracker" {
            entry
                .unpack(&tmp_app)
                .map_err(|e| format!("Failed to extract netracker: {}", e))?;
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
        return Err("Archive did not contain netracker binary.".into());
    }

    fs::rename(&tmp_app, target).map_err(|e| format!("Failed to replace binary: {}", e))?;
    if tmp_updater.is_file() {
        let updater_dest = target_dir.join("netracker-updater");
        let _ = fs::rename(&tmp_updater, updater_dest);
    }

    let _ = Command::new(target).spawn();
    Ok(())
}

#[cfg(target_os = "macos")]
fn replace_macos(pid: u32, target: &Path, staged: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    use zip::ZipArchive;

    wait_for_exit(pid);

    let parent_dir = target
        .parent()
        .ok_or_else(|| "Invalid bundle parent directory.".to_string())?;
    let tmp_bundle = parent_dir.join(".Netracker.app.new");
    let old_bundle = parent_dir.join(".Netracker.app.old");
    let _ = fs::remove_dir_all(&tmp_bundle);
    let _ = fs::remove_dir_all(&old_bundle);

    let file = File::open(staged).map_err(|e| format!("Cannot open zip archive: {}", e))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("Invalid zip archive: {}", e))?;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| format!("Corrupt zip entry: {}", e))?;
        let Some(rel) = entry.enclosed_name() else {
            continue;
        };
        let Ok(stripped) = rel.strip_prefix("Netracker.app") else {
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
            let mut out_file = File::create(&out_path).map_err(|e| format!("create failed: {}", e))?;
            std::io::copy(&mut entry, &mut out_file).map_err(|e| format!("extract failed: {}", e))?;
        }
    }

    let main_bin = tmp_bundle.join("Contents/MacOS/Netracker");
    if !main_bin.is_file() {
        let _ = fs::remove_dir_all(&tmp_bundle);
        return Err("Archive did not contain Netracker.app.".into());
    }
    let _ = fs::set_permissions(&main_bin, fs::Permissions::from_mode(0o755));
    let updater_bin = tmp_bundle.join("Contents/MacOS/netracker-updater");
    if updater_bin.is_file() {
        let _ = fs::set_permissions(&updater_bin, fs::Permissions::from_mode(0o755));
    }

    fs::rename(target, &old_bundle).map_err(|e| format!("Failed to move old bundle: {}", e))?;
    if let Err(e) = fs::rename(&tmp_bundle, target) {
        let _ = fs::rename(&old_bundle, target);
        return Err(format!("Failed to install new bundle: {}", e));
    }
    let _ = fs::remove_dir_all(&old_bundle);

    let _ = Command::new("open").arg(target).spawn();
    Ok(())
}

fn main() {
    let Some(args) = parse_args() else {
        return;
    };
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
    let _ = replace_windows(&args.target, &canon_staged);

    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = replace_linux(args.pid, &args.target, &canon_staged);

    #[cfg(target_os = "macos")]
    let _ = replace_macos(args.pid, &args.target, &canon_staged);
}
