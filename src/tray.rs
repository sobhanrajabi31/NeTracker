use std::sync::mpsc::{self, Receiver};
#[cfg(not(target_os = "windows"))]
use std::time::{Duration, Instant};

#[cfg(not(target_os = "windows"))]
const DOUBLE_CLICK_MS: u64 = 400;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    Open,
    Quit,
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
mod imp {
    use super::*;
    use tray_icon::{
        menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
        Icon, MouseButton, TrayIcon, TrayIconBuilder, TrayIconEvent,
    };

    pub struct TrayController {
        tray: Option<TrayIcon>,
        rx: Receiver<TrayAction>,
    }

    fn load_icon() -> Result<Icon, String> {
        #[cfg(target_os = "macos")]
        let bytes = include_bytes!("../icons/tray-black.png");
        #[cfg(not(target_os = "macos"))]
        let bytes = include_bytes!("../icons/tray.png");

        let img = image::load_from_memory(bytes)
            .map_err(|e| e.to_string())?
            .into_rgba8();
        let (width, height) = img.dimensions();
        Icon::from_rgba(img.into_raw(), width, height).map_err(|e| e.to_string())
    }

    impl TrayController {
        pub fn setup() -> Result<Self, String> {
            let open_item = MenuItem::with_id("open", "Open NeTracker", true, None);
            let sep = PredefinedMenuItem::separator();
            let quit_item = MenuItem::with_id("quit", "Quit NeTracker", true, None);

            let menu = Menu::new();
            menu.append(&open_item).map_err(|e| e.to_string())?;
            menu.append(&sep).map_err(|e| e.to_string())?;
            menu.append(&quit_item).map_err(|e| e.to_string())?;

            let icon = load_icon()?;
            #[allow(unused_mut)]
            let mut builder = TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                .with_menu_on_left_click(false)
                .with_tooltip("NeTracker")
                .with_icon(icon);

            #[cfg(target_os = "macos")]
            {
                builder = builder.with_icon_as_template(true);
            }

            let tray = builder.build().map_err(|e| e.to_string())?;

            let (tx, rx) = mpsc::channel();
            let tx_menu = tx.clone();
            MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
                let action = match event.id().0.as_str() {
                    "open" => Some(TrayAction::Open),
                    "quit" => Some(TrayAction::Quit),
                    _ => None,
                };
                if let Some(a) = action {
                    let _ = tx_menu.send(a);
                }
            }));

            #[cfg(target_os = "macos")]
            let last_click = std::sync::Mutex::new(None::<Instant>);

            TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
                match event {
                    TrayIconEvent::DoubleClick {
                        button: MouseButton::Left,
                        ..
                    } => {
                        let _ = tx.send(TrayAction::Open);
                    }
                    #[cfg(target_os = "macos")]
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: tray_icon::MouseButtonState::Up,
                        ..
                    } => {
                        if let Ok(mut guard) = last_click.lock() {
                            let now = Instant::now();
                            if let Some(prev) = *guard {
                                if now.duration_since(prev)
                                    <= Duration::from_millis(DOUBLE_CLICK_MS)
                                {
                                    *guard = None;
                                    let _ = tx.send(TrayAction::Open);
                                    return;
                                }
                            }
                            *guard = Some(now);
                        }
                    }
                    _ => {}
                }
            }));

            Ok(Self {
                tray: Some(tray),
                rx,
            })
        }

        pub fn shutdown(&mut self) {
            if let Some(tray) = self.tray.take() {
                let _ = tray.set_visible(false);
                drop(tray);
            }
        }

        pub fn poll(&self) -> Vec<TrayAction> {
            let mut actions = Vec::new();
            while let Ok(action) = self.rx.try_recv() {
                actions.push(action);
            }
            actions
        }
    }

    impl Drop for TrayController {
        fn drop(&mut self) {
            self.shutdown();
        }
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
mod imp {
    use super::*;
    use ksni::{self, Icon, MenuItem, Tray, TrayService};
    use std::sync::mpsc::Sender;

    struct NeTrackerTray {
        tx: Sender<TrayAction>,
        icon_pixmap: Vec<Icon>,
        last_activate: Option<Instant>,
    }

    impl Tray for NeTrackerTray {
        fn id(&self) -> String {
            "app.netracker.desktop".into()
        }

        fn title(&self) -> String {
            "NeTracker".into()
        }

        fn icon_pixmap(&self) -> Vec<Icon> {
            self.icon_pixmap.clone()
        }

        fn activate(&mut self, _x: i32, _y: i32) {
            let now = Instant::now();
            if let Some(prev) = self.last_activate {
                if now.duration_since(prev) <= Duration::from_millis(DOUBLE_CLICK_MS) {
                    self.last_activate = None;
                    let _ = self.tx.send(TrayAction::Open);
                    return;
                }
            }
            self.last_activate = Some(now);
        }

        fn menu(&self) -> Vec<MenuItem<Self>> {
            use ksni::menu::StandardItem;
            vec![
                StandardItem {
                    label: "Open NeTracker".into(),
                    activate: Box::new(|this: &mut Self| {
                        let _ = this.tx.send(TrayAction::Open);
                    }),
                    ..Default::default()
                }
                .into(),
                MenuItem::Separator,
                StandardItem {
                    label: "Quit NeTracker".into(),
                    activate: Box::new(|this: &mut Self| {
                        let _ = this.tx.send(TrayAction::Quit);
                    }),
                    ..Default::default()
                }
                .into(),
            ]
        }
    }

    pub struct TrayController {
        handle: Option<ksni::Handle<NeTrackerTray>>,
        rx: Receiver<TrayAction>,
    }

    fn load_icon_pixmap() -> Vec<Icon> {
        let bytes = include_bytes!("../icons/tray.png");
        let Ok(img) = image::load_from_memory(bytes) else {
            return Vec::new();
        };
        let rgba = img.into_rgba8();
        let (width, height) = rgba.dimensions();
        // ksni expects ARGB32 network byte order
        let mut data = Vec::with_capacity((width * height * 4) as usize);
        for px in rgba.pixels() {
            data.push(px[3]);
            data.push(px[0]);
            data.push(px[1]);
            data.push(px[2]);
        }
        vec![Icon {
            width: width as i32,
            height: height as i32,
            data,
        }]
    }

    impl TrayController {
        pub fn setup() -> Result<Self, String> {
            let (tx, rx) = mpsc::channel();
            let tray = NeTrackerTray {
                tx,
                icon_pixmap: load_icon_pixmap(),
                last_activate: None,
            };
            let service = TrayService::new(tray);
            let handle = service.handle();
            service.spawn();
            Ok(Self {
                handle: Some(handle),
                rx,
            })
        }

        pub fn shutdown(&mut self) {
            if let Some(handle) = self.handle.take() {
                handle.shutdown();
            }
        }

        pub fn poll(&self) -> Vec<TrayAction> {
            let mut actions = Vec::new();
            while let Ok(action) = self.rx.try_recv() {
                actions.push(action);
            }
            actions
        }
    }

    impl Drop for TrayController {
        fn drop(&mut self) {
            self.shutdown();
        }
    }
}

pub use imp::TrayController;
