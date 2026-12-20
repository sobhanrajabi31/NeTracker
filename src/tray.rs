use tauri::{
    App,
    Manager,
    Emitter,
    image::Image,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
};

pub fn setup(app: &App) -> tauri::Result<()> {
    let open = MenuItem::with_id(
        app,
        "open",
        "Open Netracker",
        true,
        None::<&str>,
    )?;

    let settings = MenuItem::with_id(
        app,
        "settings",
        "Settings",
        true,
        None::<&str>,
    )?;

    let separator =
        PredefinedMenuItem::separator(app)?;

    let quit = MenuItem::with_id(
        app,
        "quit",
        "Quit Netracker",
        true,
        None::<&str>,
    )?;

    let menu = Menu::with_items(
        app,
        &[&open, &settings, &separator, &quit],
    )?;

    #[cfg(target_os = "macos")]
    let image = Image::from_bytes(
        include_bytes!("../icons/tray-black.png")
    )?;

    #[cfg(not(target_os = "macos"))]
    let image = Image::from_bytes(
        include_bytes!("../icons/tray.png")
    )?;

    let builder = TrayIconBuilder::with_id("main-tray")
        .icon(image)
        .tooltip("Netracker")
        .menu(&menu)
        .on_menu_event(|app, event| {
            match event.id.as_ref() {
                "open" | "settings" => {
                    if let Some(window) =
                        app.get_webview_window("main")
                    {
                        let _ = window.show();
                        let _ = window.unminimize();
                        let _ = window.set_focus();

                        if event.id.as_ref() == "settings" {
                            let _ = window.emit(
                                "open-settings",
                                (),
                            );
                        }
                    }
                }

                "quit" => {
                    app.exit(0);
                }

                _ => {}
            }
        });

    #[cfg(target_os = "macos")]
    let builder = builder.icon_as_template(true);

    let _tray = builder.build(app)?;

    Ok(())
}
