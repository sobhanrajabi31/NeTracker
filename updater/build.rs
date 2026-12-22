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
        println!("cargo:rerun-if-changed=../icons/updater.ico");

        #[cfg(windows)]
        {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("../icons/updater.ico");
            res.set("ProductName", "NeTracker Updater");
            res.set("FileDescription", "NeTracker Standalone Updater");
            res.compile().expect("Failed to embed Windows updater icon resource");
        }
    }
}
