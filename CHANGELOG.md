# Changelog

All notable changes to NeTracker follow [Semantic Versioning](https://semver.org/).

## [0.3.4] - 2026-12-20

- **Native Slint UI (`ui/app.slint`, `src/main.rs`, `src/chart.rs`, `Cargo.toml`, `build.rs`):** Migrate desktop UI from Tauri v2/WebView2 to native Slint `1.9` (`femtovg` + software fallback) with dark/light palettes, animated settings modal, toast pill, expandable per-app breakdown drawers, animated usage bars, and pure-Rust anti-aliased RGBA8 60s bandwidth chart with hover crosshair/tooltip.
- **Cleanup:** Remove `src/tray.rs`, `tauri.conf.json`, `capabilities/default.json`, and `ui/{index.html,style.css,app.js,logo.svg}`.
- **CI (`.github/workflows/build.yml`):** Switch Linux build dependencies to Slint/fontconfig/X11/Wayland/OpenGL packages.

## [0.3.2] - 2026-12-20

- **UI (`ui/`, `src/main.rs`, `src/tray.rs`, `tauri.conf.json`, `capabilities/default.json`):** Keep Tauri v2 HTML/CSS/JS frontend with system tray, single-instance, and sign-in autostart.
- **CI (`.github/workflows/build.yml`, `.github/workflows/sync-release-notes.yml`):** Add `concurrency` cancellation, `retention-days: 7`, dedicated `cleanup` job (`if: always()`) pruning old completed runs while keeping the latest run, `fix/**` pre-releases, no-delete tag/release policy, and automatic `README.md` official-release version sync.

## [0.3.1] - 2026-12-20

- **Version sync (`Cargo.toml`, `tauri.conf.json`, `ui/index.html`):** Bump `0.3.0 -> 0.3.1` as single source of truth enforced by CI.
- **Auto-release CI (`.github/workflows/build.yml`):** Add `version` verification job, inject `CFBundleVersion`/`CFBundleShortVersionString` in macOS `Info.plist`, rename Windows binary to `Netracker-Windows-x64.exe`, and add `release` job to tag `v<version>` and publish GitHub Release with all 5 builds + `SHA256SUMS.txt` + extracted changelog notes.
- **README (`README.md`):** Replace header with hero tagline/badge layout and tighten sections into Overview, Features, Platform Support table, Releases & Versioning, Build from Source, and Limitations.
- **Docs skill (`.agents/skills/concise-release-docs/SKILL.md`):** Add repository writing rules for commits, changelog, README, tags, and release notes.

## [0.3.0] - 2026-12-20

- **Monitoring (`src/platform/`, `native/windows.cpp`, `src/engine.rs`):** Per-application download/upload counters using Windows ETW, Linux NetHogs, and macOS `nettop` on an independent background thread.
- **Desktop UI (`ui/`, `src/tray.rs`, `src/storage.rs`):** Tauri v2 window with live bandwidth chart, daily statistics, dark/light themes, system tray, optional launch at sign-in, and local-only storage.
- **CI (`.github/workflows/build.yml`):** 5-artifact cross-platform matrix build (Windows x64, Linux x64, macOS ARM64, macOS Intel, Source archive).
