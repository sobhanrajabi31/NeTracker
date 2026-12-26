fn main() {
    let is_prerelease = std::env::var("NETRACKER_PRERELEASE")
        .map(|v| v.trim() == "true")
        .unwrap_or(false);
    println!(
        "cargo:rustc-env=NETRACKER_IS_PRERELEASE={}",
        if is_prerelease { "true" } else { "false" }
    );
    println!("cargo:rerun-if-env-changed=NETRACKER_PRERELEASE");

    let manifest_dir = std::path::PathBuf::from(
        std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set"),
    );
    let root_cargo = manifest_dir
        .parent()
        .expect("updater crate must live inside repo root")
        .join("Cargo.toml");
    let cargo_text = std::fs::read_to_string(&root_cargo).unwrap_or_default();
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
        .expect("updater_public_key must be set in root Cargo.toml");
    assert!(
        updater_public_key.len() == 64 && updater_public_key.bytes().all(|b| b.is_ascii_hexdigit()),
        "updater_public_key must be exactly 64 hex characters"
    );
    println!("cargo:rustc-env=NETRACKER_UPDATER_PUBLIC_KEY={}", updater_public_key);
    println!("cargo:rerun-if-changed={}", root_cargo.display());

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let icon_path = manifest_dir
            .parent()
            .expect("updater crate must live inside repo root")
            .join("icons")
            .join("updater.ico");
        let icon_str = icon_path.to_str().expect("Non-UTF-8 updater icon path");
        println!("cargo:rerun-if-changed={}", icon_str);

        #[cfg(windows)]
        {
            let mut res = winresource::WindowsResource::new();
            res.set_icon(icon_str);
            res.set("ProductName", "NeTracker Updater");
            res.set("FileDescription", "NeTracker Standalone Updater");
            res.compile()
                .expect("Failed to embed Windows updater icon resource");
        }
    }
}
