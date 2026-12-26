fn main() {
    slint_build::compile("ui/app.slint").expect("Failed to compile Slint UI");

    let git_sha = std::env::var("GITHUB_SHA")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().chars().take(7).collect::<String>())
        .or_else(|| {
            std::process::Command::new("git")
                .args(["rev-parse", "--short=7", "HEAD"])
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .filter(|s| !s.is_empty())
        })
        .unwrap_or_else(|| "unknown".to_string());
    println!("cargo:rustc-env=NETRACKER_GIT_SHA={}", git_sha);
    if std::path::Path::new(".git/HEAD").exists() {
        println!("cargo:rerun-if-changed=.git/HEAD");
    }

    let is_prerelease = std::env::var("NETRACKER_PRERELEASE")
        .map(|v| v.trim() == "true")
        .unwrap_or(false);
    println!(
        "cargo:rustc-env=NETRACKER_IS_PRERELEASE={}",
        if is_prerelease { "true" } else { "false" }
    );
    println!("cargo:rerun-if-env-changed=NETRACKER_PRERELEASE");

    let cargo_text = std::fs::read_to_string("Cargo.toml").unwrap_or_default();
    let lock_rollback = cargo_text
        .lines()
        .find_map(|line| {
            let trimmed = line.trim();
            let rest = trimmed.strip_prefix("lock_rollback")?.trim();
            let rest = rest.strip_prefix('=')?.trim();
            let val = rest.split('#').next()?.trim();
            matches!(val, "true" | "false").then(|| val.to_string())
        })
        .unwrap_or_else(|| "false".to_string());
    println!("cargo:rustc-env=NETRACKER_LOCK_ROLLBACK={}", lock_rollback);

    let min_rollback = cargo_text
        .lines()
        .find_map(|line| {
            let trimmed = line.trim();
            let rest = trimmed.strip_prefix("min_rollback_version")?.trim();
            let rest = rest.strip_prefix('=')?.trim();
            let val = rest.trim_matches('"').trim();
            (!val.is_empty()).then(|| val.to_string())
        })
        .unwrap_or_else(|| "0.4.0".to_string());
    println!("cargo:rustc-env=NETRACKER_MIN_ROLLBACK_VERSION={}", min_rollback);

    let max_asset_mb = cargo_text
        .lines()
        .find_map(|line| {
            let trimmed = line.trim();
            let rest = trimmed.strip_prefix("max_asset_mb")?.trim();
            let rest = rest.strip_prefix('=')?.trim();
            let val = rest.split('#').next()?.trim();
            val.parse::<u64>().ok()
        })
        .unwrap_or(100)
        .clamp(10, 2048);
    println!("cargo:rustc-env=NETRACKER_MAX_ASSET_MB={}", max_asset_mb);

    let prerelease_num = cargo_text
        .lines()
        .find_map(|line| {
            let trimmed = line.trim();
            let rest = trimmed.strip_prefix("prerelease_num")?.trim();
            let rest = rest.strip_prefix('=')?.trim();
            let val = rest.split('#').next()?.trim();
            val.parse::<u64>().ok()
        })
        .unwrap_or(1)
        .max(1);
    println!("cargo:rustc-env=NETRACKER_PRERELEASE_NUM={}", prerelease_num);

    let updater_public_key = cargo_text
        .lines()
        .find_map(|line| {
            let trimmed = line.trim();
            let rest = trimmed.strip_prefix("updater_public_key")?.trim();
            let rest = rest.strip_prefix('=')?.trim();
            let val = rest.trim_matches('"').trim();
            (!val.is_empty()).then(|| val.to_string())
        })
        .expect("updater_public_key must be set in Cargo.toml");
    assert!(
        updater_public_key.len() == 64 && updater_public_key.bytes().all(|b| b.is_ascii_hexdigit()),
        "updater_public_key must be exactly 64 hex characters"
    );
    println!("cargo:rustc-env=NETRACKER_UPDATER_PUBLIC_KEY={}", updater_public_key);
    println!("cargo:rerun-if-changed=Cargo.toml");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=native/windows.cpp");
        println!("cargo:rerun-if-changed=native/focus_windows.cpp");
        println!("cargo:rerun-if-changed=icons/icon.ico");

        cc::Build::new()
            .cpp(true)
            .file("native/windows.cpp")
            .file("native/focus_windows.cpp")
            .flag_if_supported("/std:c++17")
            .flag_if_supported("/EHsc")
            .compile("netracker_native");

        println!("cargo:rustc-link-lib=advapi32");
        println!("cargo:rustc-link-lib=ole32");
        println!("cargo:rustc-link-lib=shell32");
        println!("cargo:rustc-link-lib=fwpuclnt");
        println!("cargo:rustc-link-lib=ws2_32");
        println!("cargo:rustc-link-lib=comdlg32");

        #[cfg(windows)]
        {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("icons/icon.ico");
            res.set("ProductName", "NeTracker");
            res.set("FileDescription", "NeTracker Network Usage Monitor");
            res.compile().expect("Failed to embed Windows icon resource");
        }
    }
}
