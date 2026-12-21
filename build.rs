fn main() {
    slint_build::compile("ui/app.slint").expect("Failed to compile Slint UI");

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
