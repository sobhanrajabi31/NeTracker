#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod config;
mod engine;
mod gui;
mod platform;
mod storage;

use config::Config;
use engine::Engine;
use eframe::egui;

fn load_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../icons/icon.png");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() -> eframe::Result<()> {
    let mut config = storage::load::<Config>("config.json").unwrap_or_default();
    config.validate();

    let engine = Engine::start().expect("Unable to start monitoring engine");

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("NeTracker")
        .with_inner_size([1060.0, 790.0])
        .with_min_inner_size([780.0, 580.0]);

    if let Some(icon) = load_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "NeTracker",
        options,
        Box::new(move |cc| Ok(Box::new(gui::NetrackerApp::new(cc, config, engine)))),
    )
}
