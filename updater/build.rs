fn main() {
    let is_prerelease = std::env::var("NETRACKER_PRERELEASE")
        .map(|v| v.trim() == "true")
        .unwrap_or(false);
    println!(
        "cargo:rustc-env=NETRACKER_IS_PRERELEASE={}",
        if is_prerelease { "true" } else { "false" }
    );
    println!("cargo:rerun-if-env-changed=NETRACKER_PRERELEASE");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let manifest_dir = std::path::PathBuf::from(
            std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set"),
        );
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
