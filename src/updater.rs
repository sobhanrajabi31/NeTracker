use crate::storage;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc::Sender,
    time::{Duration, Instant},
};

const API_RELEASES_URL: &str =
    "https://api.github.com/repos/sobhanrajabi31/NeTracker/releases?per_page=30";
const ALLOWED_HOSTS: &[&str] = &[
    "api.github.com",
    "github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
];
const MAX_CHECKSUMS_BYTES: u64 = 1024 * 1024; // 1 MB
const MAX_ASSET_BYTES: u64 = 100 * 1024 * 1024; // 100 MB
const STREAM_BUF_SIZE: usize = 64 * 1024; // 64 KB

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct ReleaseInfo {
    pub version: String,
    pub tag: String,
    pub commit_sha: Option<String>,
    pub rollback_lock: Option<(u64, u64, u64)>,
    pub is_prerelease: bool,
    pub asset_name: String,
    pub asset_url: String,
    pub checksums_url: String,
}

impl ReleaseInfo {
    pub fn short_sha(&self) -> Option<&str> {
        self.commit_sha
            .as_deref()
            .filter(|s| is_valid_hex_sha(s))
            .map(|s| &s[..s.len().min(7)])
    }

    pub fn identity_key(&self) -> String {
        match self.short_sha() {
            Some(sha) => format!("{}+{}", self.tag, sha),
            None => self.tag.clone(),
        }
    }

    pub fn version_with_sha(&self) -> String {
        match self.short_sha() {
            Some(sha) => format!("{}+{}", self.version, sha),
            None => self.version.clone(),
        }
    }

    pub fn one_way_lock_for(&self, local_ver: (u64, u64, u64)) -> Option<(u64, u64, u64)> {
        self.rollback_lock.filter(|&lock| lock > local_ver)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RollbackState<T> {
    None,
    Allowed(T),
    Blocked {
        official: T,
        locked_at: (u64, u64, u64),
    },
}

#[derive(Clone, Debug)]
pub enum UpdateEvent {
    Checking,
    UpToDate,
    OfficialAvailable(ReleaseInfo),
    BothAvailable {
        official: ReleaseInfo,
        prerelease: ReleaseInfo,
    },
    PrereleaseAvailable {
        prerelease: ReleaseInfo,
        same_version_commit: bool,
        rollback: RollbackState<ReleaseInfo>,
    },
    OnPrereleaseAhead {
        rollback: RollbackState<ReleaseInfo>,
    },
    DownloadProgress(f32),
    Installing,
    Error(String),
}

pub fn compiled_min_rollback_version() -> (u64, u64, u64) {
    parse_semver(env!("NETRACKER_MIN_ROLLBACK_VERSION")).unwrap_or((0, 4, 0))
}

pub fn format_semver(v: (u64, u64, u64)) -> String {
    format!("v{}.{}.{}", v.0, v.1, v.2)
}

fn read_disk_compat_floor(dir: &Path) -> Option<(u64, u64, u64)> {
    let text = fs::read_to_string(dir.join("compat_floor.txt")).ok()?;
    parse_semver(text.trim())
}

pub fn sync_compat_floor() {
    let compiled = compiled_min_rollback_version();
    if let Ok(dir) = storage::directory() {
        let existing = read_disk_compat_floor(&dir);
        let needs_write = existing.map(|v| compiled > v).unwrap_or(true);
        if needs_write {
            let _ = fs::create_dir_all(&dir);
            let _ = fs::write(
                dir.join("compat_floor.txt"),
                format!("{}.{}.{}", compiled.0, compiled.1, compiled.2),
            );
        }
    }
}

fn extract_rollback_lock(item: &serde_json::Value) -> Option<(u64, u64, u64)> {
    let body = item.get("body").and_then(|v| v.as_str())?;
    let idx = body.find("Rollback-Lock: `")?;
    let rest = &body[idx + "Rollback-Lock: `".len()..];
    let end = rest.find('`')?;
    parse_semver(rest[..end].trim())
}

pub fn is_current_prerelease() -> bool {
    env!("NETRACKER_IS_PRERELEASE") == "true"
}

pub fn current_git_sha() -> &'static str {
    env!("NETRACKER_GIT_SHA")
}

pub fn is_valid_hex_sha(s: &str) -> bool {
    s.len() >= 7 && s.len() <= 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn current_base_version() -> String {
    if is_current_prerelease() {
        format!("{}-test", env!("CARGO_PKG_VERSION"))
    } else {
        env!("CARGO_PKG_VERSION").to_string()
    }
}

pub fn current_stored_version() -> String {
    let base = current_base_version();
    let sha = current_git_sha();
    if is_valid_hex_sha(sha) {
        format!("{}+{}", base, sha.to_ascii_lowercase())
    } else {
        base
    }
}

pub fn current_display_version() -> String {
    format!("v{}", current_base_version())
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

fn updater_bin_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "NeTracker-Updater.exe"
    } else {
        "NeTracker-Updater"
    }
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

fn build_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(30))
        .redirects(5)
        .build()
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

#[derive(Clone, Debug, PartialEq, Eq)]
enum UpdateDecision<T> {
    OfficialOnly(T),
    BothAvailable {
        official: T,
        prerelease: T,
    },
    PrereleaseAvailable {
        prerelease: T,
        same_version_commit: bool,
        rollback: RollbackState<T>,
    },
    OnPrereleaseAhead {
        rollback: RollbackState<T>,
    },
    UpToDate,
}

fn decide_update<T: Clone>(
    local_ver: (u64, u64, u64),
    local_is_pre: bool,
    local_sha: Option<&str>,
    min_rollback_floor: (u64, u64, u64),
    latest_official: Option<((u64, u64, u64), T)>,
    latest_pre: Option<((u64, u64, u64), Option<String>, T)>,
) -> UpdateDecision<T> {
    // 1. Official release takes priority: newer version, or same version promoted from -test.
    if let Some((off_ver, off_info)) = &latest_official {
        if *off_ver > local_ver || (*off_ver == local_ver && local_is_pre) {
            if let Some((pre_ver, _, pre_info)) = &latest_pre {
                if *pre_ver > *off_ver {
                    return UpdateDecision::BothAvailable {
                        official: off_info.clone(),
                        prerelease: pre_info.clone(),
                    };
                }
            }
            return UpdateDecision::OfficialOnly(off_info.clone());
        }
    }

    // 2. Otherwise check pre-release channel (newer version, or same-version new commit on -test only).
    let rollback = if local_is_pre {
        match latest_official.filter(|(ov, _)| *ov < local_ver) {
            Some((ov, o)) if ov < min_rollback_floor => RollbackState::Blocked {
                official: o,
                locked_at: min_rollback_floor,
            },
            Some((_, o)) => RollbackState::Allowed(o),
            None => RollbackState::None,
        }
    } else {
        RollbackState::None
    };

    if let Some((pre_ver, pre_sha, pre_info)) = latest_pre {
        if pre_ver > local_ver {
            return UpdateDecision::PrereleaseAvailable {
                prerelease: pre_info,
                same_version_commit: false,
                rollback,
            };
        }
        if local_is_pre && pre_ver == local_ver && sha_differs(local_sha, pre_sha.as_deref()) {
            return UpdateDecision::PrereleaseAvailable {
                prerelease: pre_info,
                same_version_commit: true,
                rollback,
            };
        }
    }

    // 3. Running a pre-release ahead of latest official: up to date, optional rollback (if unlocked).
    if local_is_pre {
        return UpdateDecision::OnPrereleaseAhead { rollback };
    }

    UpdateDecision::UpToDate
}

fn extract_release_info(item: &serde_json::Value, is_prerelease: bool) -> Option<ReleaseInfo> {
    let tag = item.get("tag_name").and_then(|v| v.as_str())?;
    if tag.is_empty() {
        return None;
    }
    let assets = item.get("assets").and_then(|v| v.as_array())?;
    let mut checksums_url: Option<String> = None;
    let mut chosen_asset: Option<(&'static str, String)> = None;

    for candidate in asset_candidates() {
        if let Some(found) = assets.iter().find(|a| {
            a.get("name").and_then(|v| v.as_str()) == Some(*candidate)
        }) {
            if let Some(url) = found.get("browser_download_url").and_then(|v| v.as_str()) {
                chosen_asset = Some((*candidate, url.to_string()));
                break;
            }
        }
    }

    for a in assets {
        if a.get("name").and_then(|v| v.as_str()) == Some("SHA256SUMS.txt") {
            if let Some(url) = a.get("browser_download_url").and_then(|v| v.as_str()) {
                checksums_url = Some(url.to_string());
            }
            break;
        }
    }

    let (asset_name, asset_url) = chosen_asset?;
    let checksums_url = checksums_url?;
    if validate_https_url(&asset_url).is_err() || validate_https_url(&checksums_url).is_err() {
        return None;
    }

    let version = tag.trim_start_matches(['v', 'V']).to_string();
    let commit_sha = extract_release_commit_sha(item);
    let rollback_lock = extract_rollback_lock(item);
    Some(ReleaseInfo {
        version,
        tag: tag.to_string(),
        commit_sha,
        rollback_lock,
        is_prerelease,
        asset_name: asset_name.to_string(),
        asset_url,
        checksums_url,
    })
}

pub fn check_for_updates(tx: Sender<UpdateEvent>) {
    let _ = tx.send(UpdateEvent::Checking);
    if let Err(err) = validate_https_url(API_RELEASES_URL) {
        let _ = tx.send(UpdateEvent::Error(err));
        return;
    }

    let agent = build_agent();
    let ua = format!("NeTracker/{}", env!("CARGO_PKG_VERSION"));
    let resp = match agent
        .get(API_RELEASES_URL)
        .set("User-Agent", &ua)
        .set("Accept", "application/vnd.github+json")
        .call()
    {
        Ok(r) => r,
        Err(e) => {
            let _ = tx.send(UpdateEvent::Error(format!("Update check failed: {}", e)));
            return;
        }
    };

    let mut raw_body = String::new();
    if let Err(e) = resp
        .into_reader()
        .take(MAX_CHECKSUMS_BYTES)
        .read_to_string(&mut raw_body)
    {
        let _ = tx.send(UpdateEvent::Error(format!(
            "Failed to read release data: {}",
            e
        )));
        return;
    }

    let list: Vec<serde_json::Value> = match serde_json::from_str(&raw_body) {
        Ok(v) => v,
        Err(e) => {
            let _ = tx.send(UpdateEvent::Error(format!("Invalid release data: {}", e)));
            return;
        }
    };

    let mut latest_official: Option<((u64, u64, u64), ReleaseInfo)> = None;
    let mut latest_pre: Option<((u64, u64, u64), Option<String>, ReleaseInfo)> = None;

    for item in &list {
        if item.get("draft").and_then(|v| v.as_bool()).unwrap_or(false) {
            continue;
        }
        let is_pre = item
            .get("prerelease")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let Some(tag) = item.get("tag_name").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(ver) = parse_semver(tag) else {
            continue;
        };
        let Some(info) = extract_release_info(item, is_pre) else {
            continue;
        };

        if is_pre {
            if latest_pre.as_ref().map(|(v, _, _)| ver > *v).unwrap_or(true) {
                let sha = info.commit_sha.clone();
                latest_pre = Some((ver, sha, info));
            }
        } else if latest_official
            .as_ref()
            .map(|(v, _)| ver > *v)
            .unwrap_or(true)
        {
            latest_official = Some((ver, info));
        }
    }

    let Some(local_ver) = parse_semver(env!("CARGO_PKG_VERSION")) else {
        let _ = tx.send(UpdateEvent::Error("Invalid local version.".into()));
        return;
    };
    let local_is_pre = is_current_prerelease();
    let local_sha = Some(current_git_sha()).filter(|s| is_valid_hex_sha(s));

    let mut effective_floor = compiled_min_rollback_version();
    if let Ok(dir) = storage::directory() {
        if let Some(disk_floor) = read_disk_compat_floor(&dir) {
            if disk_floor > effective_floor {
                effective_floor = disk_floor;
            }
        }
    }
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
        if ver <= local_ver {
            if let Some(lock) = extract_rollback_lock(item) {
                if lock > effective_floor {
                    effective_floor = lock;
                }
            }
        }
    }

    let event = match decide_update(
        local_ver,
        local_is_pre,
        local_sha,
        effective_floor,
        latest_official,
        latest_pre,
    ) {
        UpdateDecision::OfficialOnly(info) => UpdateEvent::OfficialAvailable(info),
        UpdateDecision::BothAvailable {
            official,
            prerelease,
        } => UpdateEvent::BothAvailable {
            official,
            prerelease,
        },
        UpdateDecision::PrereleaseAvailable {
            prerelease,
            same_version_commit,
            rollback,
        } => UpdateEvent::PrereleaseAvailable {
            prerelease,
            same_version_commit,
            rollback,
        },
        UpdateDecision::OnPrereleaseAhead { rollback } => {
            UpdateEvent::OnPrereleaseAhead { rollback }
        }
        UpdateDecision::UpToDate => UpdateEvent::UpToDate,
    };
    let _ = tx.send(event);
}

fn parse_expected_sha256(checksums: &str, filename: &str) -> Option<String> {
    for line in checksums.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next()?.trim_start_matches('*');
        if name == filename && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

fn download_verified_file(
    agent: &ureq::Agent,
    ua: &str,
    url: &str,
    dest: &Path,
    expected_sha256: &str,
    progress_tx: Option<&Sender<UpdateEvent>>,
) -> Result<(), String> {
    validate_https_url(url)?;
    let resp = agent
        .get(url)
        .set("User-Agent", ua)
        .call()
        .map_err(|e| format!("Download failed: {}", e))?;

    let final_url = resp.get_url().to_string();
    validate_https_url(&final_url)?;

    let content_len = resp
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    if content_len > MAX_ASSET_BYTES {
        return Err("Update file exceeds size limit.".into());
    }

    let mut reader = resp.into_reader();
    let mut file = File::create(dest).map_err(|e| format!("Cannot create staging file: {}", e))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; STREAM_BUF_SIZE];
    let mut downloaded = 0u64;
    let mut last_emit = Instant::now();

    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("Download interrupted: {}", e))?;
        if n == 0 {
            break;
        }
        downloaded = downloaded.saturating_add(n as u64);
        if downloaded > MAX_ASSET_BYTES {
            let _ = fs::remove_file(dest);
            return Err("Update file exceeds size limit.".into());
        }
        file.write_all(&buf[..n])
            .map_err(|e| format!("Write error: {}", e))?;
        hasher.update(&buf[..n]);

        if let Some(tx) = progress_tx {
            if content_len > 0 && last_emit.elapsed() >= Duration::from_millis(80) {
                let pct = (downloaded as f32 / content_len as f32).clamp(0.0, 0.99);
                let _ = tx.send(UpdateEvent::DownloadProgress(pct));
                last_emit = Instant::now();
            }
        }
    }

    file.flush()
        .map_err(|e| format!("Flush error: {}", e))?;
    drop(file);

    let actual: String = hasher
        .finalize()
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect();
    if !constant_time_eq(
        actual.as_bytes(),
        expected_sha256.to_ascii_lowercase().as_bytes(),
    ) {
        let _ = fs::remove_file(dest);
        return Err("Checksum verification failed. Update aborted.".into());
    }

    if let Some(tx) = progress_tx {
        let _ = tx.send(UpdateEvent::DownloadProgress(1.0));
    }
    Ok(())
}

fn target_install_path(current_exe: &Path) -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        if let Some(bundle) = current_exe
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
        {
            if bundle.extension().and_then(|e| e.to_str()) == Some("app") {
                return bundle.to_path_buf();
            }
        }
    }
    current_exe.to_path_buf()
}

pub fn download_and_launch_updater(
    info: ReleaseInfo,
    exit_token: String,
    tx: Sender<UpdateEvent>,
) {
    let _ = tx.send(UpdateEvent::DownloadProgress(0.0));
    let data_dir = match storage::directory() {
        Ok(d) => d,
        Err(e) => {
            let _ = tx.send(UpdateEvent::Error(e));
            return;
        }
    };

    let staging_dir = data_dir.join(format!("update-staging-{}", std::process::id()));
    let _ = fs::remove_dir_all(&staging_dir);
    if let Err(e) = fs::create_dir_all(&staging_dir) {
        let _ = tx.send(UpdateEvent::Error(format!(
            "Cannot create staging directory: {}",
            e
        )));
        return;
    }

    let agent = build_agent();
    let ua = format!("NeTracker/{}", env!("CARGO_PKG_VERSION"));

    let checksums = match agent
        .get(&info.checksums_url)
        .set("User-Agent", &ua)
        .call()
    {
        Ok(resp) => {
            let mut text = String::new();
            let mut limited = resp.into_reader().take(MAX_CHECKSUMS_BYTES);
            if let Err(e) = limited.read_to_string(&mut text) {
                let _ = fs::remove_dir_all(&staging_dir);
                let _ = tx.send(UpdateEvent::Error(format!(
                    "Failed to read SHA256SUMS.txt: {}",
                    e
                )));
                return;
            }
            text
        }
        Err(e) => {
            let _ = fs::remove_dir_all(&staging_dir);
            let _ = tx.send(UpdateEvent::Error(format!(
                "Failed to fetch SHA256SUMS.txt: {}",
                e
            )));
            return;
        }
    };

    let Some(expected_hash) = parse_expected_sha256(&checksums, &info.asset_name) else {
        let _ = fs::remove_dir_all(&staging_dir);
        let _ = tx.send(UpdateEvent::Error(format!(
            "SHA-256 entry missing for {}.",
            info.asset_name
        )));
        return;
    };

    let staged_path = staging_dir.join(&info.asset_name);
    if let Err(e) = download_verified_file(
        &agent,
        &ua,
        &info.asset_url,
        &staged_path,
        &expected_hash,
        Some(&tx),
    ) {
        let _ = fs::remove_dir_all(&staging_dir);
        let _ = tx.send(UpdateEvent::Error(e));
        return;
    }

    let current_exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            let _ = fs::remove_dir_all(&staging_dir);
            let _ = tx.send(UpdateEvent::Error(format!(
                "Cannot locate current executable: {}",
                e
            )));
            return;
        }
    };

    let updater_dir = data_dir.join("updater");
    if let Err(e) = fs::create_dir_all(&updater_dir) {
        let _ = fs::remove_dir_all(&staging_dir);
        let _ = tx.send(UpdateEvent::Error(format!(
            "Cannot create updater directory: {}",
            e
        )));
        return;
    }

    let updater_path = updater_dir.join(updater_bin_name());
    let sibling_updater = current_exe.parent().and_then(|dir| {
        let primary = dir.join(updater_bin_name());
        if primary.is_file() {
            Some(primary)
        } else {
            let legacy = dir.join(if cfg!(target_os = "windows") {
                "netracker-updater.exe"
            } else {
                "netracker-updater"
            });
            legacy.is_file().then_some(legacy)
        }
    });

    if let Some(src) = sibling_updater {
        if !files_identical(&src, &updater_path) {
            let mut copy_err = None;
            for attempt in 0..5 {
                match fs::copy(&src, &updater_path) {
                    Ok(_) => {
                        copy_err = None;
                        break;
                    }
                    Err(e) => {
                        copy_err = Some(e);
                        if attempt < 4 {
                            std::thread::sleep(Duration::from_millis(200));
                        }
                    }
                }
            }
            if let Some(e) = copy_err {
                let _ = fs::remove_dir_all(&staging_dir);
                let _ = tx.send(UpdateEvent::Error(format!(
                    "Failed to prepare updater: {}",
                    e
                )));
                return;
            }
        }
    } else if !updater_path.is_file() {
        let _ = fs::remove_dir_all(&staging_dir);
        let _ = tx.send(UpdateEvent::Error(
            "Standalone updater binary not found alongside NeTracker.".into(),
        ));
        return;
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&updater_path, fs::Permissions::from_mode(0o755));
    }

    let _ = tx.send(UpdateEvent::Installing);

    let target = target_install_path(&current_exe);
    let mut cmd = Command::new(&updater_path);
    cmd.args([
        "--silent",
        "--pid",
        &std::process::id().to_string(),
        "--target",
        &target.to_string_lossy(),
        "--staged",
        &staged_path.to_string_lossy(),
        "--sha256",
        &expected_hash,
        "--staging-dir",
        &staging_dir.to_string_lossy(),
        "--token",
        &exit_token,
        "--version",
        &info.version_with_sha(),
    ]);

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    if let Err(e) = cmd.spawn() {
        let _ = fs::remove_dir_all(&staging_dir);
        let _ = tx.send(UpdateEvent::Error(format!(
            "Failed to launch updater: {}",
            e
        )));
    }
}

fn file_sha256(path: &Path) -> Option<[u8; 32]> {
    let mut file = File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; STREAM_BUF_SIZE];
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let out: [u8; 32] = hasher.finalize().into();
    Some(out)
}

fn files_identical(a: &Path, b: &Path) -> bool {
    let (Ok(ma), Ok(mb)) = (fs::metadata(a), fs::metadata(b)) else {
        return false;
    };
    if ma.len() != mb.len() {
        return false;
    }
    match (file_sha256(a), file_sha256(b)) {
        (Some(ha), Some(hb)) => constant_time_eq(&ha, &hb),
        _ => false,
    }
}

pub fn cleanup_old_binary() {
    if let Ok(exe) = std::env::current_exe() {
        let mut old = exe.as_os_str().to_os_string();
        old.push(".old");
        let old_path = PathBuf::from(old);
        if old_path.is_file() {
            let _ = fs::remove_file(old_path);
        }
    }

    if let Ok(dir) = storage::directory() {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                let name = entry.file_name().to_string_lossy().to_string();
                if name != "update-staging" && !name.starts_with("update-staging-") {
                    continue;
                }
                let is_stale = entry
                    .metadata()
                    .and_then(|m| m.modified())
                    .and_then(|t| t.elapsed().map_err(|e| std::io::Error::other(e)))
                    .map(|age| age > Duration::from_secs(3600))
                    .unwrap_or(false);
                if is_stale {
                    let _ = fs::remove_dir_all(path);
                }
            }
        }
    }
}

pub fn write_installed_version() {
    if let Ok(dir) = storage::directory() {
        let ver_path = dir.join("version.txt");
        let current = current_stored_version();
        let needs_write = fs::read_to_string(&ver_path)
            .map(|s| s.trim() != current)
            .unwrap_or(true);
        if needs_write {
            let _ = fs::write(&ver_path, current);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_semver_strips_prefix_and_test_suffix() {
        assert_eq!(parse_semver("v0.3.10-test"), Some((0, 3, 10)));
        assert_eq!(parse_semver("0.3.9"), Some((0, 3, 9)));
        assert_eq!(parse_semver("V1.2.3+meta"), Some((1, 2, 3)));
    }

    #[test]
    fn sha_differs_handles_prefix_and_invalid() {
        assert!(!sha_differs(
            Some("867f1b3"),
            Some("867f1b3c7d28793ece5643728947025b1286eee5")
        ));
        assert!(sha_differs(
            Some("867f1b3"),
            Some("def5678c7d28793ece5643728947025b1286eee5")
        ));
        assert!(!sha_differs(Some("unknown"), Some("867f1b3")));
        assert!(!sha_differs(None, Some("867f1b3")));
    }

    #[test]
    fn extract_commit_sha_prefers_target_then_body() {
        let v1 = serde_json::json!({
            "target_commitish": "867f1b3c7d28793ece5643728947025b1286eee5",
            "body": "Commit: `1111111`"
        });
        assert_eq!(
            extract_release_commit_sha(&v1).as_deref(),
            Some("867f1b3c7d28793ece5643728947025b1286eee5")
        );

        let v2 = serde_json::json!({
            "target_commitish": "main",
            "body": "> **Test Pre-Release** · Branch: `feat/x` · Commit: `ABCDEF1`"
        });
        assert_eq!(extract_release_commit_sha(&v2).as_deref(), Some("abcdef1"));

        let v3 = serde_json::json!({ "target_commitish": "main", "body": "no sha" });
        assert_eq!(extract_release_commit_sha(&v3), None);
    }

    #[test]
    fn extract_rollback_lock_parses_tag() {
        let v1 = serde_json::json!({ "body": "`v0.4.4` · Rollback-Lock: `v0.4.0`" });
        assert_eq!(extract_rollback_lock(&v1), Some((0, 4, 0)));

        let v2 = serde_json::json!({ "body": "Rollback-Lock: `0.5.0`" });
        assert_eq!(extract_rollback_lock(&v2), Some((0, 5, 0)));

        let v3 = serde_json::json!({ "body": "no lock here" });
        assert_eq!(extract_rollback_lock(&v3), None);
    }

    #[test]
    fn decision_matrix_official_and_prerelease() {
        let floor = (0, 4, 0);

        // 1. Official behind official only
        assert_eq!(
            decide_update(
                (0, 4, 0),
                false,
                Some("1111111"),
                floor,
                Some(((0, 4, 1), "v0.4.1")),
                None
            ),
            UpdateDecision::OfficialOnly("v0.4.1")
        );

        // 2. Official behind BOTH official and newer pre-release
        assert_eq!(
            decide_update(
                (0, 4, 0),
                false,
                Some("1111111"),
                floor,
                Some(((0, 4, 2), "v0.4.2")),
                Some(((0, 4, 3), Some("3333333".into()), "v0.4.3-test"))
            ),
            UpdateDecision::BothAvailable {
                official: "v0.4.2",
                prerelease: "v0.4.3-test"
            }
        );

        // 3. Pre-release promoted to same-version official (no newer pre-release)
        assert_eq!(
            decide_update(
                (0, 4, 0),
                true,
                Some("1111111"),
                floor,
                Some(((0, 4, 0), "v0.4.0")),
                None
            ),
            UpdateDecision::OfficialOnly("v0.4.0")
        );

        // 4. Pre-release 2 versions behind with BOTH newer official and newer pre-release
        assert_eq!(
            decide_update(
                (0, 4, 0),
                true,
                Some("1111111"),
                floor,
                Some(((0, 4, 2), "v0.4.2")),
                Some(((0, 4, 3), Some("3333333".into()), "v0.4.3-test"))
            ),
            UpdateDecision::BothAvailable {
                official: "v0.4.2",
                prerelease: "v0.4.3-test"
            }
        );

        // 5. Official at latest with newer pre-release
        assert_eq!(
            decide_update(
                (0, 4, 2),
                false,
                Some("2222222"),
                floor,
                Some(((0, 4, 2), "v0.4.2")),
                Some(((0, 4, 3), Some("3333333".into()), "v0.4.3-test"))
            ),
            UpdateDecision::PrereleaseAvailable {
                prerelease: "v0.4.3-test",
                same_version_commit: false,
                rollback: RollbackState::None
            }
        );

        // 6. Pre-release same version, DIFFERENT commit SHA, rollback ALLOWED
        assert_eq!(
            decide_update(
                (0, 4, 3),
                true,
                Some("1111111"),
                floor,
                Some(((0, 4, 2), "v0.4.2")),
                Some(((0, 4, 3), Some("2222222abcdef".into()), "v0.4.3-test"))
            ),
            UpdateDecision::PrereleaseAvailable {
                prerelease: "v0.4.3-test",
                same_version_commit: true,
                rollback: RollbackState::Allowed("v0.4.2")
            }
        );

        // 7. Pre-release ahead, rollback BLOCKED by red flag floor
        assert_eq!(
            decide_update(
                (0, 5, 1),
                true,
                Some("867f1b3"),
                (0, 5, 0),
                Some(((0, 4, 4), "v0.4.4")),
                Some(((0, 5, 1), Some("867f1b3abcdef".into()), "v0.5.1-test"))
            ),
            UpdateDecision::OnPrereleaseAhead {
                rollback: RollbackState::Blocked {
                    official: "v0.4.4",
                    locked_at: (0, 5, 0)
                }
            }
        );

        // 8. Pre-release same version, unknown local SHA -> no update loop, rollback ALLOWED
        assert_eq!(
            decide_update(
                (0, 4, 3),
                true,
                None,
                floor,
                Some(((0, 4, 2), "v0.4.2")),
                Some(((0, 4, 3), Some("2222222".into()), "v0.4.3-test"))
            ),
            UpdateDecision::OnPrereleaseAhead {
                rollback: RollbackState::Allowed("v0.4.2")
            }
        );

        // 9. Official same version with different remote SHA -> UpToDate (never commit-refresh official)
        assert_eq!(
            decide_update(
                (0, 4, 2),
                false,
                Some("1111111"),
                floor,
                Some(((0, 4, 2), "v0.4.2")),
                Some(((0, 4, 2), Some("2222222".into()), "v0.4.2-test"))
            ),
            UpdateDecision::UpToDate
        );

        // 10. Pre-release with higher pre-release available, rollback BLOCKED by floor
        assert_eq!(
            decide_update(
                (0, 5, 1),
                true,
                Some("1111111"),
                (0, 5, 0),
                Some(((0, 4, 4), "v0.4.4")),
                Some(((0, 5, 2), Some("3333333".into()), "v0.5.2-test"))
            ),
            UpdateDecision::PrereleaseAvailable {
                prerelease: "v0.5.2-test",
                same_version_commit: false,
                rollback: RollbackState::Blocked {
                    official: "v0.4.4",
                    locked_at: (0, 5, 0)
                }
            }
        );

        // 11. Official at latest with no newer pre-release
        assert_eq!(
            decide_update(
                (0, 4, 2),
                false,
                Some("2222222"),
                floor,
                Some(((0, 4, 2), "v0.4.2")),
                None
            ),
            UpdateDecision::UpToDate
        );
    }
}
