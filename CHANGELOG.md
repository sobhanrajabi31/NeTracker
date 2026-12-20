# Changelog

All notable changes to NeTracker follow [Semantic Versioning](https://semver.org/).

## [0.4.1] - 2026-12-20

- **Restore Tauri v2 UI (`ui/`, `src/main.rs`, `src/tray.rs`, `tauri.conf.json`, `capabilities/default.json`):** Restore the HTML/CSS/JS frontend with system tray, single-instance, and sign-in autostart; remove `src/gui.rs` (`eframe`/`egui`).
- **CI & Docs (`.github/workflows/build.yml`, `README.md`):** Restore Linux WebKitGTK build dependencies while keeping always-on workflow run cleanup, `fix/**` pre-releases, no-delete tag policy, and README version sync.

## [0.4.0] - 2026-12-20

- **Pure Rust UI (`src/gui.rs`, `src/main.rs`, `Cargo.toml`, `build.rs`):** Migrate desktop UI from Tauri v2/WebView to native `eframe`/`egui` `0.29.1` with dark/light palettes, custom 60s dual-series bandwidth graph, sortable/searchable application table, and settings modal; removes WebView2/WebKitGTK runtime dependencies.
- **Cleanup:** Remove `src/tray.rs`, `tauri.conf.json`, `capabilities/default.json`, and `ui/`.
- **CI (`.github/workflows/build.yml`):** Switch Linux build dependencies to OpenGL/X11/Wayland packages for `eframe`.

## [0.3.1] - 2026-12-20

- **Version sync (`Cargo.toml`, `tauri.conf.json`, `ui/index.html`):** Bump `0.3.0 -> 0.3.1` as single source of truth enforced by CI.
- **Auto-release CI (`.github/workflows/build.yml`):** Add `version` verification job, inject `CFBundleVersion`/`CFBundleShortVersionString` in macOS `Info.plist`, rename Windows binary to `Netracker-Windows-x64.exe`, and add `release` job to tag `v<version>` and publish GitHub Release with all 5 builds + `SHA256SUMS.txt` + extracted changelog notes.
- **README (`README.md`):** Replace header with hero tagline/badge layout and tighten sections into Overview, Features, Platform Support table, Releases & Versioning, Build from Source, and Limitations.
- **Docs skill (`.agents/skills/concise-release-docs/SKILL.md`):** Add repository writing rules for commits, changelog, README, tags, and release notes.

## [0.3.0] - 2026-12-20

- **Monitoring (`src/platform/`, `native/windows.cpp`, `src/engine.rs`):** Per-application download/upload counters using Windows ETW, Linux NetHogs, and macOS `nettop` on an independent background thread.
- **Desktop UI (`ui/`, `src/tray.rs`, `src/storage.rs`):** Tauri v2 window with live bandwidth chart, daily statistics, dark/light themes, system tray, optional launch at sign-in, and local-only storage.
- **CI (`.github/workflows/build.yml`):** 5-artifact cross-platform matrix build (Windows x64, Linux x64, macOS ARM64, macOS Intel, Source archive).
