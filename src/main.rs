#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod autostart;
mod chart;
mod config;
mod engine;
mod focus;
mod platform;
mod single_instance;
mod storage;
mod tray;
mod updater;

use config::Config;
use engine::{Engine, Snapshot};

use chrono::Local;
use i_slint_backend_winit::{winit::window::ResizeDirection, WinitWindowAccessor};
use slint::{ComponentHandle, ModelRc, Timer, TimerMode, VecModel};

use std::{
    cell::RefCell,
    process::Command,
    rc::Rc,
    sync::mpsc,
    time::{Duration, Instant},
};

slint::include_modules!();

struct UiState {
    config: Config,
    engine: Engine,
    snapshot: Snapshot,
    search: String,
    sort_key: String,
    sort_asc: bool,
    hover_idx: Option<usize>,
    dark_mode: bool,
    last_titlebar_click: Option<Instant>,
    tray_available: bool,
    tray: Option<tray::TrayController>,
    single_instance: single_instance::SingleInstanceServer,
    focus: focus::FocusController,
    window_visible: bool,
    update_rx: Option<mpsc::Receiver<updater::UpdateEvent>>,
    available_release: Option<updater::ReleaseInfo>,
    prerelease_release: Option<updater::ReleaseInfo>,
    rollback_release: Option<updater::ReleaseInfo>,
    last_install_release: Option<updater::ReleaseInfo>,
    current_modal_update_id: String,
    is_startup_check: bool,
    pending_update_modal: bool,
    update_modal_dismissed: bool,
    refresh_timer: Timer,
    tray_timer: Timer,
    startup_update_timer: Timer,
    toast_timer: Timer,
}

fn is_linux() -> bool {
    cfg!(all(unix, not(target_os = "macos")))
}

fn x11_available() -> bool {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::env::var_os("DISPLAY")
            .map(|v| !v.is_empty())
            .unwrap_or(false)
    }
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    {
        false
    }
}

fn backend_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "Windows ETW"
    } else if cfg!(target_os = "macos") {
        "macOS nettop"
    } else {
        "Linux NetHogs"
    }
}

fn default_window_size() -> (u32, u32) {
    #[cfg(target_os = "windows")]
    {
        #[link(name = "user32")]
        extern "system" {
            fn GetSystemMetrics(index: i32) -> i32;
        }
        let (sw, sh) = unsafe { (GetSystemMetrics(0), GetSystemMetrics(1)) };
        if sw >= 1920 && sh >= 1080 {
            return (820, 660);
        }
        return (430, 660);
    }
    #[cfg(not(target_os = "windows"))]
    {
        (820, 660)
    }
}

fn save_window_state(ui: &AppWindow, state: &mut UiState) {
    let win = ui.window();
    let maximized = win.is_maximized();
    state.config.window_maximized = maximized;

    if !maximized || state.config.window_width.is_none() || state.config.window_height.is_none() {
        let scale = win.scale_factor().max(1.0);
        let phys = win.size();
        let lw = ((phys.width as f32 / scale).round() as u32).clamp(420, 3840);
        let lh = ((phys.height as f32 / scale).round() as u32).clamp(640, 2160);
        state.config.window_width = Some(lw);
        state.config.window_height = Some(lh);
    }

    let _ = storage::save("config.json", &state.config);
}

fn open_path_or_url(target: &str) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = Command::new("cmd")
            .args(["/C", "start", "", target])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(target).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = Command::new("xdg-open").arg(target).spawn();
    }
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut val = bytes as f64;
    let mut idx = 0;
    while val >= 1000.0 && idx < UNITS.len() - 1 {
        val /= 1000.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{} {}", bytes, UNITS[0])
    } else if val >= 100.0 {
        format!("{:.1} {}", val, UNITS[idx])
    } else {
        format!("{:.2} {}", val, UNITS[idx])
    }
}

fn format_speed(bytes_per_sec: f64) -> String {
    let mut val = bytes_per_sec;
    let units = ["B/s", "KB/s", "MB/s", "GB/s", "TB/s"];
    let mut idx = 0;
    while val >= 1000.0 && idx < units.len() - 1 {
        val /= 1000.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{:.0} {}", val, units[0])
    } else if val >= 100.0 {
        format!("{:.1} {}", val, units[idx])
    } else {
        format!("{:.2} {}", val, units[idx])
    }
}

fn resolve_dark(theme: &str) -> bool {
    match theme {
        "light" => false,
        "dark" => true,
        _ => true,
    }
}

fn normalize_history(snapshot: &Snapshot) -> Vec<(f64, f64)> {
    snapshot.history.iter().copied().collect()
}

fn update_chart_and_tooltip(ui: &AppWindow, state: &UiState) {
    let history = normalize_history(&state.snapshot);

    let scale = ui.window().scale_factor().clamp(1.0, 2.0);
    let w = (ui.get_chart_pixel_w().max(320) as f32 * scale).round() as u32;
    let h = (ui.get_chart_pixel_h().max(100) as f32 * scale).round() as u32;
    let img = chart::render(&history, state.dark_mode, state.hover_idx, w, h, scale);
    ui.set_chart_image(img);

    if let Some(hi) = state.hover_idx.filter(|&i| i < 60) {
        let mut points = [(0.0_f64, 0.0_f64); 60];
        let take = history.len().min(60);
        let offset = 60 - take;
        for (i, sample) in history.iter().rev().take(take).rev().enumerate() {
            points[offset + i] = *sample;
        }
        let secs_ago = 59 - hi;
        let label = if secs_ago == 0 {
            "Now".to_string()
        } else {
            format!("{}s ago", secs_ago)
        };
        ui.set_chart_tooltip_time(label.into());
        ui.set_chart_tooltip_down(format!("↓ {}", format_speed(points[hi].0)).into());
        ui.set_chart_tooltip_up(format!("↑ {}", format_speed(points[hi].1)).into());
        ui.set_chart_tooltip_x(hi as f32 / 59.0);
        ui.set_chart_tooltip_visible(true);
    } else {
        ui.set_chart_tooltip_visible(false);
    }
}

fn update_ui(ui: &AppWindow, state: &mut UiState) {
    state.snapshot = state.engine.snapshot();
    let s = &state.snapshot;

    ui.set_dark_mode(state.dark_mode);
    ui.set_is_maximized(ui.window().is_maximized());
    ui.set_running(s.running);
    ui.set_date_text(Local::now().format("%b %d, %Y").to_string().into());
    ui.set_since_text(
        if s.since.is_empty() {
            "Starting monitor...".into()
        } else {
            format!("Monitoring since {}", s.since).into()
        },
    );
    ui.set_version_text(updater::current_display_version().into());
    ui.set_about_version_text(
        format!(
            "{} ({})",
            updater::current_display_version(),
            env!("NETRACKER_GIT_SHA")
        )
        .into(),
    );

    let err = s
        .error
        .as_deref()
        .or(s.storage_error.as_deref())
        .unwrap_or("");
    ui.set_error_text(err.into());

    let total = s.download.saturating_add(s.upload);
    ui.set_total_text(format_bytes(total).into());
    ui.set_download_text(format_bytes(s.download).into());
    ui.set_upload_text(format_bytes(s.upload).into());
    ui.set_down_speed_text(format_speed(s.down_speed).into());
    ui.set_up_speed_text(format_speed(s.up_speed).into());

    let peak = s
        .history
        .iter()
        .flat_map(|(d, u)| [*d, *u])
        .fold(0.0_f64, f64::max);
    ui.set_peak_text(
        if peak > 0.0 {
            format!("Peak {}", format_speed(peak)).into()
        } else {
            "".into()
        },
    );

    update_chart_and_tooltip(ui, state);

    let query = state.search.trim().to_lowercase();
    let mut entries: Vec<(String, u64, u64, f64, f64, u64)> = s
        .apps
        .iter()
        .filter(|(name, _)| query.is_empty() || name.to_lowercase().contains(&query))
        .map(|(name, u)| {
            let t = u.download.saturating_add(u.upload);
            (name.clone(), u.download, u.upload, u.down_speed, u.up_speed, t)
        })
        .collect();

    entries.sort_by(|a, b| {
        let ord = match state.sort_key.as_str() {
            "name" => a.0.to_lowercase().cmp(&b.0.to_lowercase()),
            "download" => a.1.cmp(&b.1),
            "upload" => a.2.cmp(&b.2),
            "speed" => (a.3 + a.4)
                .partial_cmp(&(b.3 + b.4))
                .unwrap_or(std::cmp::Ordering::Equal),
            _ => a.5.cmp(&b.5),
        };
        if state.sort_asc { ord } else { ord.reverse() }
    });

    let max_total = entries.iter().map(|e| e.5).max().unwrap_or(1).max(1);
    let rows: Vec<AppRow> = entries
        .into_iter()
        .map(|(proc_name, dl, ul, ds, us, t)| {
            let sp = ds + us;
            let display = proc_name
                .strip_suffix(".exe")
                .or_else(|| proc_name.strip_suffix(".EXE"))
                .unwrap_or(&proc_name)
                .to_string();
            let down_pct = if t > 0 { dl as f32 / t as f32 } else { 0.0 };
            let up_pct = if t > 0 { 1.0 - down_pct } else { 0.0 };

            AppRow {
                name: display.into(),
                process_name: proc_name.into(),
                download: format_bytes(dl).into(),
                upload: format_bytes(ul).into(),
                speed: if sp > 0.0 {
                    format_speed(sp).into()
                } else {
                    "—".into()
                },
                total: format_bytes(t).into(),
                active: sp > 0.0,
                usage_ratio: t as f32 / max_total as f32,
                down_pct,
                up_pct,
                down_speed: format_speed(ds).into(),
                up_speed: format_speed(us).into(),
            }
        })
        .collect();

    ui.set_app_count(rows.len() as i32);
    ui.set_apps(ModelRc::new(VecModel::from(rows)));
}

fn show_toast(ui: &AppWindow, state: &mut UiState, message: &str) {
    ui.set_toast_text(message.into());
    ui.set_toast_visible(true);
    let weak = ui.as_weak();
    state.toast_timer.start(
        TimerMode::SingleShot,
        Duration::from_millis(2200),
        move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_toast_visible(false);
            }
        },
    );
}

fn start_refresh_timer(ui: &AppWindow, state_rc: &Rc<RefCell<UiState>>) {
    let ms = state_rc.borrow().config.refresh_ms.clamp(500, 5000);
    let weak = ui.as_weak();
    let st = Rc::clone(state_rc);
    state_rc.borrow().refresh_timer.start(
        TimerMode::Repeated,
        Duration::from_millis(ms),
        move || {
            if let Some(ui) = weak.upgrade() {
                update_ui(&ui, &mut st.borrow_mut());
            }
        },
    );
}

fn sync_focus_props(ui: &AppWindow, state: &UiState) {
    let profiles: Vec<FocusProfileItem> = state
        .config
        .focus_profiles
        .iter()
        .map(|p| FocusProfileItem {
            id: p.id.clone().into(),
            name: p.name.clone().into(),
            app_count: p.apps.len() as i32,
            active: p.id == state.config.active_focus_profile,
        })
        .collect();
    let active_name = state
        .config
        .active_profile()
        .map(|p| p.name.clone())
        .unwrap_or_else(|| "Default".into());
    let active_apps = state.config.active_profile_apps();
    let total = active_apps.len();
    let items: Vec<FocusAppItem> = active_apps
        .iter()
        .enumerate()
        .map(|(i, path)| {
            let name = std::path::Path::new(path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(path.as_str())
                .to_string();
            FocusAppItem {
                name: name.into(),
                path: path.clone().into(),
                rank: (i + 1) as i32,
                priority_label: focus::priority_label(i, total).into(),
            }
        })
        .collect();
    let shared_items: Vec<FocusAppItem> = state
        .config
        .focus_shared_apps
        .iter()
        .enumerate()
        .map(|(i, path)| {
            let name = std::path::Path::new(path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(path.as_str())
                .to_string();
            FocusAppItem {
                name: name.into(),
                path: path.clone().into(),
                rank: (i + 1) as i32,
                priority_label: focus::shared_priority_label(i).into(),
            }
        })
        .collect();
    ui.set_is_windows(focus::is_supported());
    ui.set_focus_enabled(state.focus.is_active());
    ui.set_focus_profiles(ModelRc::new(VecModel::from(profiles)));
    ui.set_active_focus_profile_id(state.config.active_focus_profile.clone().into());
    ui.set_active_focus_profile_name(active_name.into());
    ui.set_focus_apps(ModelRc::new(VecModel::from(items)));
    ui.set_focus_shared_apps(ModelRc::new(VecModel::from(shared_items)));
}

fn unique_profile_id(existing: &[config::FocusProfile], name: &str) -> String {
    let base: String = name
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    let base = if base.is_empty() {
        "profile".to_string()
    } else {
        base
    };
    let mut id = base.clone();
    let mut n = 2usize;
    while existing.iter().any(|p| p.id == id) {
        id = format!("{}-{}", base, n);
        n += 1;
    }
    id
}

fn reapply_focus_if_active(ui: &AppWindow, s: &mut UiState) {
    if !s.focus.is_active() {
        return;
    }
    let primary = s.config.active_profile_apps().to_vec();
    let shared = s.config.focus_shared_apps.clone();
    if primary.is_empty() && shared.is_empty() {
        s.focus.disable();
        ui.set_focus_error("".into());
        show_toast(ui, s, "Focus Mode disabled");
    } else if let Err(err) = s.focus.enable(&primary, &shared) {
        ui.set_focus_error(err.into());
    } else {
        ui.set_focus_error("".into());
    }
}

fn sync_settings_props(ui: &AppWindow, state: &UiState) {
    ui.set_current_theme(state.config.theme.clone().into());
    ui.set_current_refresh_ms(state.config.refresh_ms as i32);
    ui.set_start_with_system(state.config.start_with_system);
    ui.set_close_to_tray(state.config.close_to_tray);
    ui.set_start_minimized(state.config.start_minimized);
    ui.set_include_prereleases(state.config.include_prereleases);
    ui.set_tray_available(state.tray_available);
    ui.set_is_linux(is_linux());
    ui.set_x11_available(x11_available());
    ui.set_prefer_x11(state.config.prefer_x11);
}

#[cfg(all(unix, not(target_os = "macos")))]
fn apply_linux_min_size(ui: &AppWindow) {
    ui.window().with_winit_window(|w| {
        w.set_min_inner_size(Some(
            i_slint_backend_winit::winit::dpi::LogicalSize::new(420.0_f64, 640.0_f64),
        ));
    });
}

fn show_and_focus(ui: &AppWindow, state_rc: &Rc<RefCell<UiState>>) {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        ui.window().with_winit_window(|w| {
            w.set_minimized(false);
            w.set_visible(false);
            w.set_visible(true);
            w.focus_window();
        });
        let _ = ui.show();
        apply_linux_min_size(ui);
        ui.window().request_redraw();
    }
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    {
        let _ = ui.show();
        ui.window().set_minimized(false);
        ui.window().with_winit_window(|w| {
            w.set_minimized(false);
            w.focus_window();
        });
    }

    let mut s = state_rc.borrow_mut();
    s.window_visible = true;
    if s.pending_update_modal
        && !s.update_modal_dismissed
        && s.config.dismissed_update_id != s.current_modal_update_id
        && s.available_release.is_some()
    {
        s.pending_update_modal = false;
        ui.set_update_modal_open(true);
    }
}

fn quit_app(ui: &AppWindow, state_rc: &Rc<RefCell<UiState>>) {
    let mut s = state_rc.borrow_mut();
    save_window_state(ui, &mut s);
    s.refresh_timer.stop();
    s.tray_timer.stop();
    s.startup_update_timer.stop();
    s.toast_timer.stop();
    if let Some(mut tray) = s.tray.take() {
        tray.shutdown();
    }
    let _ = slint::quit_event_loop();
}

fn spawn_update_check(state: &mut UiState, is_startup: bool) {
    let (tx, rx) = mpsc::channel();
    state.update_rx = Some(rx);
    state.is_startup_check = is_startup;
    std::thread::spawn(move || updater::check_for_updates(tx));
}

fn start_tray_timer(ui: &AppWindow, state_rc: &Rc<RefCell<UiState>>) {
    let weak = ui.as_weak();
    let st = Rc::clone(state_rc);
    state_rc.borrow().tray_timer.start(
        TimerMode::Repeated,
        Duration::from_millis(150),
        move || {
            if let Some(ui) = weak.upgrade() {
                let (actions, instance_event, update_events) = {
                    let s = st.borrow();
                    let actions = s.tray.as_ref().map(|t| t.poll()).unwrap_or_default();
                    let instance_event = s.single_instance.poll();
                    let mut updates = Vec::new();
                    if let Some(ref rx) = s.update_rx {
                        while let Ok(ev) = rx.try_recv() {
                            updates.push(ev);
                        }
                    }
                    (actions, instance_event, updates)
                };

                for ev in update_events {
                    match ev {
                        updater::UpdateEvent::Checking => {
                            if !st.borrow().is_startup_check {
                                ui.set_update_status(1);
                                ui.set_update_error("".into());
                            }
                        }
                        updater::UpdateEvent::UpToDate => {
                            let is_startup = st.borrow().is_startup_check;
                            st.borrow_mut().is_startup_check = false;
                            if !is_startup {
                                ui.set_update_status(2);
                            }
                        }
                        updater::UpdateEvent::OfficialAvailable(info) => {
                            let key = info.identity_key();
                            let one_way = info.one_way_lock_for(
                                (
                                    env!("CARGO_PKG_VERSION").split('.').nth(0).and_then(|v| v.parse().ok()).unwrap_or(0),
                                    env!("CARGO_PKG_VERSION").split('.').nth(1).and_then(|v| v.parse().ok()).unwrap_or(0),
                                    env!("CARGO_PKG_VERSION").split('.').nth(2).and_then(|v| v.parse().ok()).unwrap_or(0),
                                )
                            );
                            ui.set_update_latest_version(format!("v{}", info.version).into());
                            ui.set_update_latest_tag(info.tag.clone().into());
                            ui.set_update_pre_version("".into());
                            ui.set_update_pre_tag("".into());
                            ui.set_update_commit_detail("".into());
                            ui.set_update_has_dual_choice(false);
                            ui.set_update_is_commit_refresh(false);
                            ui.set_update_modal_is_prerelease(false);
                            ui.set_update_rollback_blocked(false);
                            ui.set_update_rollback_lock_version("".into());
                            ui.set_update_is_one_way(one_way.is_some());
                            ui.set_update_one_way_lock_version(
                                one_way.map(updater::format_semver).unwrap_or_default().into(),
                            );
                            ui.set_update_channel_tab(0);
                            ui.set_update_status(3);
                            let mut s = st.borrow_mut();
                            let was_startup = s.is_startup_check;
                            s.is_startup_check = false;
                            s.available_release = Some(info);
                            s.prerelease_release = None;
                            s.rollback_release = None;
                            s.current_modal_update_id = key.clone();
                            if was_startup
                                && !s.update_modal_dismissed
                                && s.config.dismissed_update_id != key
                            {
                                if s.window_visible {
                                    ui.set_update_modal_open(true);
                                } else {
                                    s.pending_update_modal = true;
                                }
                            }
                        }
                        updater::UpdateEvent::BothAvailable {
                            official,
                            prerelease,
                        } => {
                            let key = official.identity_key();
                            let local_ver = (
                                env!("CARGO_PKG_VERSION").split('.').nth(0).and_then(|v| v.parse().ok()).unwrap_or(0),
                                env!("CARGO_PKG_VERSION").split('.').nth(1).and_then(|v| v.parse().ok()).unwrap_or(0),
                                env!("CARGO_PKG_VERSION").split('.').nth(2).and_then(|v| v.parse().ok()).unwrap_or(0),
                            );
                            let one_way = official.one_way_lock_for(local_ver);
                            ui.set_update_latest_version(format!("v{}", official.version).into());
                            ui.set_update_latest_tag(official.tag.clone().into());
                            ui.set_update_pre_version(format!("v{}", prerelease.version).into());
                            ui.set_update_pre_tag(prerelease.tag.clone().into());
                            ui.set_update_commit_detail("".into());
                            ui.set_update_has_dual_choice(true);
                            ui.set_update_is_commit_refresh(false);
                            ui.set_update_modal_is_prerelease(false);
                            ui.set_update_rollback_blocked(false);
                            ui.set_update_rollback_lock_version("".into());
                            ui.set_update_is_one_way(one_way.is_some());
                            ui.set_update_one_way_lock_version(
                                one_way.map(updater::format_semver).unwrap_or_default().into(),
                            );
                            ui.set_update_channel_tab(0);
                            ui.set_update_status(3);
                            let mut s = st.borrow_mut();
                            let was_startup = s.is_startup_check;
                            s.is_startup_check = false;
                            s.available_release = Some(official);
                            s.prerelease_release = Some(prerelease);
                            s.rollback_release = None;
                            s.current_modal_update_id = key.clone();
                            if was_startup
                                && !s.update_modal_dismissed
                                && s.config.dismissed_update_id != key
                            {
                                if s.window_visible {
                                    ui.set_update_modal_open(true);
                                } else {
                                    s.pending_update_modal = true;
                                }
                            }
                        }
                        updater::UpdateEvent::PrereleaseAvailable {
                            prerelease,
                            same_version_commit,
                            rollback,
                        } => {
                            let key = prerelease.identity_key();
                            let local_ver = (
                                env!("CARGO_PKG_VERSION").split('.').nth(0).and_then(|v| v.parse().ok()).unwrap_or(0),
                                env!("CARGO_PKG_VERSION").split('.').nth(1).and_then(|v| v.parse().ok()).unwrap_or(0),
                                env!("CARGO_PKG_VERSION").split('.').nth(2).and_then(|v| v.parse().ok()).unwrap_or(0),
                            );
                            let one_way = prerelease.one_way_lock_for(local_ver);
                            let commit_detail = if same_version_commit {
                                let lsha = updater::current_git_sha();
                                let lshort = &lsha[..lsha.len().min(7)];
                                let rshort = prerelease.short_sha().unwrap_or("new");
                                format!("{} → {}", lshort, rshort)
                            } else {
                                String::new()
                            };
                            ui.set_update_latest_version(format!("v{}", prerelease.version).into());
                            ui.set_update_latest_tag(prerelease.tag.clone().into());
                            ui.set_update_pre_version(format!("v{}", prerelease.version).into());
                            ui.set_update_pre_tag(prerelease.tag.clone().into());
                            ui.set_update_commit_detail(commit_detail.into());
                            ui.set_update_has_dual_choice(false);
                            ui.set_update_is_commit_refresh(same_version_commit);
                            ui.set_update_modal_is_prerelease(true);
                            ui.set_update_is_one_way(one_way.is_some());
                            ui.set_update_one_way_lock_version(
                                one_way.map(updater::format_semver).unwrap_or_default().into(),
                            );
                            ui.set_update_channel_tab(if updater::is_current_prerelease() {
                                1
                            } else {
                                0
                            });
                            let rollback_target = match rollback {
                                updater::RollbackState::Allowed(off) => {
                                    ui.set_update_official_version(format!("v{}", off.version).into());
                                    ui.set_update_rollback_blocked(false);
                                    ui.set_update_rollback_lock_version("".into());
                                    Some(off)
                                }
                                updater::RollbackState::Blocked {
                                    official,
                                    locked_at,
                                } => {
                                    ui.set_update_official_version(format!("v{}", official.version).into());
                                    ui.set_update_rollback_blocked(true);
                                    ui.set_update_rollback_lock_version(
                                        updater::format_semver(locked_at).into(),
                                    );
                                    None
                                }
                                updater::RollbackState::None => {
                                    ui.set_update_official_version("".into());
                                    ui.set_update_rollback_blocked(false);
                                    ui.set_update_rollback_lock_version("".into());
                                    None
                                }
                            };
                            ui.set_update_status(7);
                            let mut s = st.borrow_mut();
                            let was_startup = s.is_startup_check;
                            let eligible_startup = updater::is_current_prerelease()
                                || s.config.include_prereleases;
                            s.is_startup_check = false;
                            s.available_release = Some(prerelease.clone());
                            s.prerelease_release = Some(prerelease);
                            s.rollback_release = rollback_target;
                            s.current_modal_update_id = key.clone();
                            if was_startup
                                && eligible_startup
                                && !s.update_modal_dismissed
                                && s.config.dismissed_update_id != key
                            {
                                if s.window_visible {
                                    ui.set_update_modal_open(true);
                                } else {
                                    s.pending_update_modal = true;
                                }
                            }
                        }
                        updater::UpdateEvent::OnPrereleaseAhead { rollback } => {
                            let mut s = st.borrow_mut();
                            s.is_startup_check = false;
                            s.available_release = None;
                            s.prerelease_release = None;
                            ui.set_update_has_dual_choice(false);
                            ui.set_update_is_commit_refresh(false);
                            ui.set_update_commit_detail("".into());
                            ui.set_update_is_one_way(false);
                            ui.set_update_one_way_lock_version("".into());
                            ui.set_update_channel_tab(1);
                            s.rollback_release = match rollback {
                                updater::RollbackState::Allowed(off) => {
                                    ui.set_update_official_version(format!("v{}", off.version).into());
                                    ui.set_update_rollback_blocked(false);
                                    ui.set_update_rollback_lock_version("".into());
                                    Some(off)
                                }
                                updater::RollbackState::Blocked {
                                    official,
                                    locked_at,
                                } => {
                                    ui.set_update_official_version(format!("v{}", official.version).into());
                                    ui.set_update_rollback_blocked(true);
                                    ui.set_update_rollback_lock_version(
                                        updater::format_semver(locked_at).into(),
                                    );
                                    None
                                }
                                updater::RollbackState::None => {
                                    ui.set_update_official_version("".into());
                                    ui.set_update_rollback_blocked(false);
                                    ui.set_update_rollback_lock_version("".into());
                                    None
                                }
                            };
                            ui.set_update_status(8);
                        }
                        updater::UpdateEvent::DownloadProgress(p) => {
                            ui.set_update_status(4);
                            ui.set_update_progress(p);
                        }
                        updater::UpdateEvent::Installing => {
                            ui.set_update_status(5);
                        }
                        updater::UpdateEvent::Error(err) => {
                            let is_startup = st.borrow().is_startup_check;
                            st.borrow_mut().is_startup_check = false;
                            if !is_startup {
                                ui.set_update_error(err.into());
                                ui.set_update_status(6);
                            }
                        }
                    }
                }

                if let Some(ev) = instance_event {
                    match ev {
                        single_instance::InstanceEvent::Show => show_and_focus(&ui, &st),
                        single_instance::InstanceEvent::ExitForUpdate => quit_app(&ui, &st),
                    }
                }
                for action in actions {
                    match action {
                        tray::TrayAction::Open => show_and_focus(&ui, &st),
                        tray::TrayAction::Quit => quit_app(&ui, &st),
                    }
                }
            }
        },
    );
}

fn main() -> Result<(), slint::PlatformError> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--version") {
        println!("{}", updater::current_stored_version());
        return Ok(());
    }
    if let Some(pos) = args.iter().position(|a| a == "--exit-for-update") {
        if let Some(token) = args.get(pos + 1) {
            let _ = single_instance::send_exit_for_update(token);
        }
        return Ok(());
    }

    updater::cleanup_old_binary();
    updater::write_installed_version();
    updater::sync_compat_floor();
    std::thread::spawn(focus::FocusController::cleanup_stale);

    let instance_server = match single_instance::acquire() {
        single_instance::InstanceLock::Primary(server) => server,
        single_instance::InstanceLock::Secondary => return Ok(()),
    };

    // Use synchronous software rendering on Windows to prevent
    // OpenGL/WGL swapchain tearing and transparent gaps during resize.
    #[cfg(target_os = "windows")]
    if std::env::var_os("SLINT_BACKEND").is_none() {
        std::env::set_var("SLINT_BACKEND", "winit-software");
    }

    let mut config = storage::load::<Config>("config.json").unwrap_or_default();
    config.validate();
    config.start_with_system = autostart::is_enabled();

    // On Linux, default to X11/XWayland backend when supported to avoid
    // Wayland frameless resize and stuck-cursor quirks.
    #[cfg(all(unix, not(target_os = "macos")))]
    if config.prefer_x11 && x11_available() && std::env::var_os("WINIT_UNIX_BACKEND").is_none() {
        std::env::set_var("WINIT_UNIX_BACKEND", "x11");
    }

    let tray_controller = match tray::TrayController::setup() {
        Ok(ctrl) => Some(ctrl),
        Err(err) => {
            eprintln!("Tray unavailable: {}", err);
            None
        }
    };
    let tray_available = tray_controller.is_some();
    if !tray_available {
        config.close_to_tray = false;
        config.start_minimized = false;
    }

    let engine = Engine::start().expect("Unable to start monitoring engine");
    let dark_mode = resolve_dark(&config.theme);

    let ui = AppWindow::new()?;
    let (init_w, init_h) = match (config.window_width, config.window_height) {
        (Some(w), Some(h)) => (w, h),
        _ => default_window_size(),
    };
    ui.window()
        .set_size(slint::LogicalSize::new(init_w as f32, init_h as f32));
    ui.window().with_winit_window(|w| {
        w.set_min_inner_size(Some(
            i_slint_backend_winit::winit::dpi::LogicalSize::new(420.0_f64, 640.0_f64),
        ));
    });
    if config.window_maximized {
        ui.window().set_maximized(true);
    }
    ui.set_is_maximized(config.window_maximized);

    ui.set_backend_text(backend_name().into());
    if let Ok(dir) = storage::directory() {
        ui.set_data_folder_text(dir.display().to_string().into());
    }

    let hide_at_start = std::env::args().any(|arg| arg == "--autostart")
        && config.start_minimized
        && tray_available;

    let state = Rc::new(RefCell::new(UiState {
        config,
        engine,
        snapshot: Snapshot::default(),
        search: String::new(),
        sort_key: "total".into(),
        sort_asc: false,
        hover_idx: None,
        dark_mode,
        last_titlebar_click: None,
        tray_available,
        tray: tray_controller,
        single_instance: instance_server,
        focus: focus::FocusController::new(),
        window_visible: !hide_at_start,
        update_rx: None,
        available_release: None,
        prerelease_release: None,
        rollback_release: None,
        last_install_release: None,
        current_modal_update_id: String::new(),
        is_startup_check: false,
        pending_update_modal: false,
        update_modal_dismissed: false,
        refresh_timer: Timer::default(),
        tray_timer: Timer::default(),
        startup_update_timer: Timer::default(),
        toast_timer: Timer::default(),
    }));

    sync_settings_props(&ui, &state.borrow());
    sync_focus_props(&ui, &state.borrow());
    update_ui(&ui, &mut state.borrow_mut());
    start_refresh_timer(&ui, &state);
    start_tray_timer(&ui, &state);

    // Silent startup update check (modal only shown when GUI is visible)
    {
        let st = Rc::clone(&state);
        state.borrow().startup_update_timer.start(
            TimerMode::SingleShot,
            Duration::from_millis(1500),
            move || {
                spawn_update_check(&mut st.borrow_mut(), true);
            },
        );
    }

    // Toggle theme (instant save)
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_toggle_theme(move || {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                s.dark_mode = !s.dark_mode;
                s.config.theme = if s.dark_mode { "dark" } else { "light" }.into();
                let _ = storage::save("config.json", &s.config);
                sync_settings_props(&ui, &s);
                update_ui(&ui, &mut s);
            }
        });
    }

    // Search changed
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_search_changed(move |text| {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                s.search = text.to_string();
                update_ui(&ui, &mut s);
            }
        });
    }

    // Sort by column
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_sort_by(move |key| {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                let k = key.to_string();
                if s.sort_key == k {
                    s.sort_asc = !s.sort_asc;
                } else {
                    s.sort_asc = k == "name";
                    s.sort_key = k;
                }
                ui.set_sort_key(s.sort_key.clone().into());
                ui.set_sort_asc(s.sort_asc);
                update_ui(&ui, &mut s);
            }
        });
    }

    // Open settings tab
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_open_settings(move || {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                s.config.start_with_system = autostart::is_enabled();
                sync_settings_props(&ui, &s);
            }
        });
    }

    // Instant save: theme
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_set_theme(move |theme| {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                s.config.theme = theme.to_string();
                s.config.validate();
                s.dark_mode = resolve_dark(&s.config.theme);
                match storage::save("config.json", &s.config) {
                    Ok(()) => ui.set_settings_error("".into()),
                    Err(err) => ui.set_settings_error(err.into()),
                }
                sync_settings_props(&ui, &s);
                update_ui(&ui, &mut s);
            }
        });
    }

    // Instant save: refresh interval
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_set_refresh(move |ms| {
            if let Some(ui) = weak.upgrade() {
                {
                    let mut s = st.borrow_mut();
                    s.config.refresh_ms = ms.max(500) as u64;
                    s.config.validate();
                    match storage::save("config.json", &s.config) {
                        Ok(()) => ui.set_settings_error("".into()),
                        Err(err) => ui.set_settings_error(err.into()),
                    }
                    sync_settings_props(&ui, &s);
                }
                start_refresh_timer(&ui, &st);
            }
        });
    }

    // Instant save: start on boot
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_toggle_startup(move |enabled| {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                match autostart::set_enabled(enabled) {
                    Ok(()) => {
                        s.config.start_with_system = enabled;
                        let _ = storage::save("config.json", &s.config);
                        ui.set_settings_error("".into());
                        show_toast(
                            &ui,
                            &mut s,
                            if enabled {
                                "Start on boot enabled"
                            } else {
                                "Start on boot disabled"
                            },
                        );
                    }
                    Err(err) => {
                        ui.set_settings_error(err.into());
                    }
                }
                sync_settings_props(&ui, &s);
            }
        });
    }

    // Instant save: close to tray
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_toggle_close_to_tray(move |enabled| {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                s.config.close_to_tray = enabled && s.tray_available;
                match storage::save("config.json", &s.config) {
                    Ok(()) => ui.set_settings_error("".into()),
                    Err(err) => ui.set_settings_error(err.into()),
                }
                sync_settings_props(&ui, &s);
            }
        });
    }

    // Instant save: start minimized
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_toggle_start_minimized(move |enabled| {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                s.config.start_minimized = enabled && s.tray_available;
                match storage::save("config.json", &s.config) {
                    Ok(()) => ui.set_settings_error("".into()),
                    Err(err) => ui.set_settings_error(err.into()),
                }
                sync_settings_props(&ui, &s);
            }
        });
    }

    // Instant save: include pre-release update prompts
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_toggle_include_prereleases(move |enabled| {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                s.config.include_prereleases = enabled;
                match storage::save("config.json", &s.config) {
                    Ok(()) => ui.set_settings_error("".into()),
                    Err(err) => ui.set_settings_error(err.into()),
                }
                sync_settings_props(&ui, &s);
            }
        });
    }

    // Instant save: prefer X11 backend (Linux only)
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_toggle_prefer_x11(move |enabled| {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                s.config.prefer_x11 = enabled;
                match storage::save("config.json", &s.config) {
                    Ok(()) => {
                        ui.set_settings_error("".into());
                        show_toast(&ui, &mut s, "Restart NeTracker to apply backend change");
                    }
                    Err(err) => {
                        ui.set_settings_error(err.into());
                    }
                }
                sync_settings_props(&ui, &s);
            }
        });
    }

    // Reset usage
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_reset_usage(move || {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                match s.engine.reset() {
                    Ok(()) => {
                        ui.set_settings_error("".into());
                        update_ui(&ui, &mut s);
                        show_toast(&ui, &mut s, "Usage reset");
                    }
                    Err(err) => {
                        ui.set_settings_error(err.into());
                    }
                }
            }
        });
    }

    // Save window state on OS close request (hide to tray if enabled)
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.window().on_close_requested(move || {
            if let Some(ui) = weak.upgrade() {
                let hide = {
                    let mut s = st.borrow_mut();
                    save_window_state(&ui, &mut s);
                    s.config.close_to_tray && s.tray_available
                };
                if hide {
                    st.borrow_mut().window_visible = false;
                    let _ = ui.hide();
                    return slint::CloseRequestResponse::KeepWindowShown;
                }
                quit_app(&ui, &st);
                return slint::CloseRequestResponse::HideWindow;
            }
            let _ = slint::quit_event_loop();
            slint::CloseRequestResponse::HideWindow
        });
    }

    // Chart hover
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_chart_hover(move |rel_x| {
            if let Some(ui) = weak.upgrade() {
                let idx = (rel_x.clamp(0.0, 1.0) * 59.0).round() as usize;
                let mut s = st.borrow_mut();
                if s.hover_idx != Some(idx) {
                    s.hover_idx = Some(idx);
                    update_chart_and_tooltip(&ui, &s);
                }
            }
        });
    }

    // Chart resized
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_chart_resized(move || {
            if let Some(ui) = weak.upgrade() {
                let s = st.borrow();
                update_chart_and_tooltip(&ui, &s);
            }
        });
    }

    // Open external URL
    {
        ui.on_open_url(|url| {
            open_path_or_url(url.as_str());
        });
    }

    // Custom titlebar: drag window (handles double-click maximize without drag flicker)
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_drag_window(move || {
            if let Some(ui) = weak.upgrade() {
                let is_double = {
                    let mut s = st.borrow_mut();
                    let now = Instant::now();
                    if let Some(prev) = s.last_titlebar_click {
                        if now.duration_since(prev) <= Duration::from_millis(350) {
                            s.last_titlebar_click = None;
                            true
                        } else {
                            s.last_titlebar_click = Some(now);
                            false
                        }
                    } else {
                        s.last_titlebar_click = Some(now);
                        false
                    }
                };
                if is_double {
                    let next = !ui.window().is_maximized();
                    ui.window().set_maximized(next);
                    ui.set_is_maximized(next);
                    ui.window().request_redraw();
                } else {
                    ui.window().with_winit_window(|w| {
                        let _ = w.drag_window();
                    });
                }
            }
        });
    }

    // Custom titlebar: 8-edge/corner resize
    {
        let weak = ui.as_weak();
        ui.on_drag_resize(move |dir| {
            let direction = match dir {
                0 => ResizeDirection::North,
                1 => ResizeDirection::South,
                2 => ResizeDirection::West,
                3 => ResizeDirection::East,
                4 => ResizeDirection::NorthWest,
                5 => ResizeDirection::NorthEast,
                6 => ResizeDirection::SouthWest,
                7 => ResizeDirection::SouthEast,
                _ => return,
            };
            if let Some(ui) = weak.upgrade() {
                ui.window().with_winit_window(|w| {
                    let _ = w.drag_resize_window(direction);
                });
            }
        });
    }

    // Custom titlebar: minimize (use winit directly to avoid stale Slint cache on Linux)
    {
        let weak = ui.as_weak();
        ui.on_minimize_window(move || {
            if let Some(ui) = weak.upgrade() {
                ui.window().with_winit_window(|w| {
                    w.set_minimized(true);
                });
            }
        });
    }

    // Custom titlebar: maximize / restore
    {
        let weak = ui.as_weak();
        ui.on_toggle_maximize(move || {
            if let Some(ui) = weak.upgrade() {
                let next = !ui.window().is_maximized();
                ui.window().set_maximized(next);
                ui.set_is_maximized(next);
                ui.window().request_redraw();
            }
        });
    }

    // Custom titlebar: close (hide to tray if enabled)
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_close_window(move || {
            if let Some(ui) = weak.upgrade() {
                let hide = {
                    let mut s = st.borrow_mut();
                    save_window_state(&ui, &mut s);
                    s.config.close_to_tray && s.tray_available
                };
                if hide {
                    st.borrow_mut().window_visible = false;
                    let _ = ui.hide();
                } else {
                    quit_app(&ui, &st);
                }
            }
        });
    }

    // Focus Mode: master toggle
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_toggle_focus(move |enabled| {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                if enabled {
                    let apps = s.config.active_profile_apps().to_vec();
                    let shared = s.config.focus_shared_apps.clone();
                    match s.focus.enable(&apps, &shared) {
                        Ok(()) => {
                            ui.set_focus_error("".into());
                            show_toast(&ui, &mut s, "Focus Mode enabled");
                        }
                        Err(err) => {
                            ui.set_focus_error(err.into());
                        }
                    }
                } else {
                    s.focus.disable();
                    ui.set_focus_error("".into());
                    show_toast(&ui, &mut s, "Focus Mode disabled");
                }
                sync_focus_props(&ui, &s);
            }
        });
    }

    // Focus Mode: select profile
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_focus_select_profile(move |id| {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                let target_id = id.to_string();
                if s.config.focus_profiles.iter().any(|p| p.id == target_id) {
                    s.config.active_focus_profile = target_id;
                    let _ = storage::save("config.json", &s.config);
                    reapply_focus_if_active(&ui, &mut s);
                    sync_focus_props(&ui, &s);
                }
            }
        });
    }

    // Focus Mode: create profile
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_focus_create_profile(move |name| {
            let trimmed = name.trim().to_string();
            if trimmed.is_empty() {
                return;
            }
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                let id = unique_profile_id(&s.config.focus_profiles, &trimmed);
                s.config.focus_profiles.push(config::FocusProfile {
                    id: id.clone(),
                    name: trimmed,
                    apps: Vec::new(),
                });
                s.config.active_focus_profile = id;
                let _ = storage::save("config.json", &s.config);
                reapply_focus_if_active(&ui, &mut s);
                sync_focus_props(&ui, &s);
            }
        });
    }

    // Focus Mode: scan folder into a new profile (top-down exe priority)
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_focus_add_folder(move || {
            let Some(folder) = focus::FocusController::pick_folder() else {
                return;
            };
            let folder_path = std::path::Path::new(&folder);
            let exes = focus::scan_folder_exes(folder_path);
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                if exes.is_empty() {
                    ui.set_focus_error("No .exe files found in the selected folder.".into());
                    return;
                }
                let name = folder_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .filter(|n| !n.trim().is_empty())
                    .unwrap_or("Imported Folder")
                    .to_string();
                let count = exes.len();
                let id = unique_profile_id(&s.config.focus_profiles, &name);
                s.config.focus_profiles.push(config::FocusProfile {
                    id: id.clone(),
                    name: name.clone(),
                    apps: exes,
                });
                s.config.active_focus_profile = id;
                let _ = storage::save("config.json", &s.config);
                ui.set_focus_error("".into());
                reapply_focus_if_active(&ui, &mut s);
                sync_focus_props(&ui, &s);
                show_toast(&ui, &mut s, &format!("Created \"{}\" ({} apps)", name, count));
            }
        });
    }

    // Focus Mode: delete profile
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_focus_delete_profile(move |id| {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                if s.config.focus_profiles.len() <= 1 {
                    return;
                }
                let target_id = id.to_string();
                s.config.focus_profiles.retain(|p| p.id != target_id);
                if !s
                    .config
                    .focus_profiles
                    .iter()
                    .any(|p| p.id == s.config.active_focus_profile)
                {
                    s.config.active_focus_profile = s.config.focus_profiles[0].id.clone();
                }
                let _ = storage::save("config.json", &s.config);
                reapply_focus_if_active(&ui, &mut s);
                sync_focus_props(&ui, &s);
            }
        });
    }

    // Focus Mode: add .exe to active profile
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_focus_add_exe(move || {
            if let Some(path) = focus::FocusController::pick_exe() {
                if let Some(ui) = weak.upgrade() {
                    let mut s = st.borrow_mut();
                    let lower = path.to_lowercase();
                    if let Some(prof) = s.config.active_profile_mut() {
                        if !prof.apps.iter().any(|p| p.to_lowercase() == lower) {
                            prof.apps.push(path);
                            let _ = storage::save("config.json", &s.config);
                            reapply_focus_if_active(&ui, &mut s);
                        }
                    }
                    sync_focus_props(&ui, &s);
                }
            }
        });
    }

    // Focus Mode: remove item from active profile
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_focus_remove(move |idx| {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                let i = idx as usize;
                let mut changed = false;
                if let Some(prof) = s.config.active_profile_mut() {
                    if i < prof.apps.len() {
                        prof.apps.remove(i);
                        changed = true;
                    }
                }
                if changed {
                    let _ = storage::save("config.json", &s.config);
                    reapply_focus_if_active(&ui, &mut s);
                }
                sync_focus_props(&ui, &s);
            }
        });
    }

    // Focus Mode: move priority up in active profile
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_focus_move_up(move |idx| {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                let i = idx as usize;
                let mut changed = false;
                if let Some(prof) = s.config.active_profile_mut() {
                    if i > 0 && i < prof.apps.len() {
                        prof.apps.swap(i, i - 1);
                        changed = true;
                    }
                }
                if changed {
                    let _ = storage::save("config.json", &s.config);
                    reapply_focus_if_active(&ui, &mut s);
                }
                sync_focus_props(&ui, &s);
            }
        });
    }

    // Focus Mode: move priority down in active profile
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_focus_move_down(move |idx| {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                let i = idx as usize;
                let mut changed = false;
                if let Some(prof) = s.config.active_profile_mut() {
                    if i + 1 < prof.apps.len() {
                        prof.apps.swap(i, i + 1);
                        changed = true;
                    }
                }
                if changed {
                    let _ = storage::save("config.json", &s.config);
                    reapply_focus_if_active(&ui, &mut s);
                }
                sync_focus_props(&ui, &s);
            }
        });
    }

    // Focus Mode: add .exe to shared Always Allowed list
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_focus_shared_add_exe(move || {
            if let Some(path) = focus::FocusController::pick_exe() {
                if let Some(ui) = weak.upgrade() {
                    let mut s = st.borrow_mut();
                    let lower = path.to_lowercase();
                    if !s
                        .config
                        .focus_shared_apps
                        .iter()
                        .any(|p| p.to_lowercase() == lower)
                    {
                        s.config.focus_shared_apps.push(path);
                        let _ = storage::save("config.json", &s.config);
                        reapply_focus_if_active(&ui, &mut s);
                    }
                    sync_focus_props(&ui, &s);
                }
            }
        });
    }

    // Focus Mode: remove item from shared Always Allowed list
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_focus_shared_remove(move |idx| {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                let i = idx as usize;
                if i < s.config.focus_shared_apps.len() {
                    s.config.focus_shared_apps.remove(i);
                    let _ = storage::save("config.json", &s.config);
                    reapply_focus_if_active(&ui, &mut s);
                }
                sync_focus_props(&ui, &s);
            }
        });
    }

    // Focus Mode: move priority up in shared Always Allowed list
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_focus_shared_move_up(move |idx| {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                let i = idx as usize;
                if i > 0 && i < s.config.focus_shared_apps.len() {
                    s.config.focus_shared_apps.swap(i, i - 1);
                    let _ = storage::save("config.json", &s.config);
                    reapply_focus_if_active(&ui, &mut s);
                }
                sync_focus_props(&ui, &s);
            }
        });
    }

    // Focus Mode: move priority down in shared Always Allowed list
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_focus_shared_move_down(move |idx| {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                let i = idx as usize;
                if i + 1 < s.config.focus_shared_apps.len() {
                    s.config.focus_shared_apps.swap(i, i + 1);
                    let _ = storage::save("config.json", &s.config);
                    reapply_focus_if_active(&ui, &mut s);
                }
                sync_focus_props(&ui, &s);
            }
        });
    }

    // Open data folder
    {
        ui.on_open_data_folder(|| {
            if let Ok(dir) = storage::directory() {
                open_path_or_url(&dir.to_string_lossy());
            }
        });
    }

    // Auto-updater: check for updates
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_check_for_updates(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_update_status(1);
                ui.set_update_error("".into());
                spawn_update_check(&mut st.borrow_mut(), false);
            }
        });
    }

    // Auto-updater: download & install update (primary / official / retry)
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_install_update(move || {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                let target = if ui.get_update_status() == 6 {
                    s.last_install_release
                        .clone()
                        .or_else(|| s.available_release.clone())
                } else {
                    s.available_release.clone()
                };
                if let Some(info) = target {
                    s.last_install_release = Some(info.clone());
                    let token = s.single_instance.exit_token().to_string();
                    let (tx, rx) = mpsc::channel();
                    s.update_rx = Some(rx);
                    s.is_startup_check = false;
                    ui.set_update_error("".into());
                    ui.set_update_progress(0.0);
                    ui.set_update_status(4);
                    std::thread::spawn(move || updater::download_and_launch_updater(info, token, tx));
                }
            }
        });
    }

    // Auto-updater: download & install pre-release build
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_install_prerelease(move || {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                if let Some(info) = s.prerelease_release.clone() {
                    s.last_install_release = Some(info.clone());
                    let token = s.single_instance.exit_token().to_string();
                    let (tx, rx) = mpsc::channel();
                    s.update_rx = Some(rx);
                    s.is_startup_check = false;
                    ui.set_update_error("".into());
                    ui.set_update_progress(0.0);
                    ui.set_update_status(4);
                    std::thread::spawn(move || updater::download_and_launch_updater(info, token, tx));
                }
            }
        });
    }

    // Auto-updater: rollback from pre-release to latest official
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_install_rollback(move || {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                if let Some(info) = s.rollback_release.clone() {
                    s.last_install_release = Some(info.clone());
                    let token = s.single_instance.exit_token().to_string();
                    let (tx, rx) = mpsc::channel();
                    s.update_rx = Some(rx);
                    s.is_startup_check = false;
                    ui.set_update_error("".into());
                    ui.set_update_progress(0.0);
                    ui.set_update_status(4);
                    std::thread::spawn(move || updater::download_and_launch_updater(info, token, tx));
                }
            }
        });
    }

    // Auto-updater: dismiss modal (persisted until a newer version/commit arrives)
    {
        let weak = ui.as_weak();
        let st = Rc::clone(&state);
        ui.on_dismiss_update_modal(move || {
            if let Some(ui) = weak.upgrade() {
                let mut s = st.borrow_mut();
                s.update_modal_dismissed = true;
                s.pending_update_modal = false;
                if !s.current_modal_update_id.is_empty() {
                    s.config.dismissed_update_id = s.current_modal_update_id.clone();
                    let _ = storage::save("config.json", &s.config);
                }
                ui.set_update_modal_open(false);
            }
        });
    }

    if !hide_at_start {
        ui.show()?;
        #[cfg(all(unix, not(target_os = "macos")))]
        apply_linux_min_size(&ui);
        #[cfg(all(unix, not(target_os = "macos")))]
        let _linux_min_timer = {
            let weak = ui.as_weak();
            let t = Timer::default();
            t.start(TimerMode::SingleShot, Duration::from_millis(80), move || {
                if let Some(ui) = weak.upgrade() {
                    apply_linux_min_size(&ui);
                }
            });
            t
        };
    }
    slint::run_event_loop_until_quit()?;
    {
        let mut s = state.borrow_mut();
        s.refresh_timer.stop();
        s.tray_timer.stop();
        s.startup_update_timer.stop();
        s.toast_timer.stop();
        if let Some(mut tray) = s.tray.take() {
            tray.shutdown();
        }
        s.focus.disable();
        s.engine.stop();
    }
    Ok(())
}
