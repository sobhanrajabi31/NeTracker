# Changelog

All notable changes to NeTracker follow [Semantic Versioning](https://semver.org/).

## [0.5.1] - 2026-12-30

### Highlights

- **Windows `--version` Fix:** Running `NeTracker --version` (or `-V`) in Windows PowerShell or Command Prompt now prints the version instead of staying blank.

### Technical Changes

- **Windows CLI stdout attachment (`src/main.rs`):** Because release builds use `#![windows_subsystem = "windows"]`, interactive terminals detach `stdout`. Add `print_version_line` using `GetStdHandle` + `GetFileType` to preserve piped/redirected output, and fall back to `AttachConsole(ATTACH_PARENT_PROCESS)` + `WriteFile` + `FreeConsole()` for interactive shells. Also accept `-V`.

## [0.5.0] - 2026-12-26

### Highlights

- **Verified Updates:** Updates are now cryptographically signed and checked automatically before installing, protecting against tampered downloads.
- **Automatic Crash Recovery:** If a newly installed update fails to start, NeTracker automatically restores the previous working version.
- **Quieter & Faster Background Behavior:** Removed fixed local network ports (no Windows Firewall prompts) and cached update checks so startup stays fast and avoids rate limits.
- **Smoother Windows Updates:** The standalone updater can now update itself in place and retries automatically if Windows Defender briefly scans new files.
- **Protected History & Settings:** Prevents accidental downgrades across incompatible data changes so saved usage stats and profiles stay safe.

### Technical Changes

- **Data-compatibility rollback lock (`Cargo.toml`, `build.rs`, `updater/build.rs`, `src/updater.rs`, `updater/src/main.rs`, `src/main.rs`, `ui/app.slint`):** Set `v0.5.0` as the new locked baseline (`lock_rollback = true`, `min_rollback_version = "0.5.0"`), compiled directly into both binaries with zero disk `.txt` files, enforce release `Rollback-Lock` metadata, silently omit all rollback UI/CLI options when locked, and warn before one-way upgrades.
- **Range pre-release cleanup (`.github/workflows/build.yml`, `.github/workflows/sync-release-notes.yml`, `README.md`):** On official release publish, delete every pre-release and tag in `(prev_official, target_official]` **after** the official release succeeds (zero risk of losing pre-releases on publish failure), and preserve `Rollback-Lock` metadata when syncing release notes from `CHANGELOG.md`.
- **Hardened IPC, caching, and download limits (`src/single_instance.rs`, `src/updater.rs`, `updater/src/main.rs`, `src/main.rs`, `Cargo.toml`, `build.rs`, `updater/build.rs`):** Replace the fixed loopback TCP port with a per-user Windows Named Pipe (`SY`/`BA`/`IU` SDDL) and `0600` Unix Domain Socket (`MSG_SHOW`, `MSG_PING`/`MSG_PONG`, `MSG_EXIT_FOR_UPDATE`), add `ETag`/`If-None-Match` (`304`) caching in `releases-cache.json` with a 30-minute startup cooldown and clear `403`/`429` rate-limit errors, expand release discovery to `per_page=100` (4 MB API cap) with `/releases/latest` fallback feeding into `effective_floor`, and make `max_asset_mb` configurable (`10..=2048`, default `100`) at build time.
- **Windows standalone updater self-update & Defender retries (`updater/src/main.rs`, `src/updater.rs`):** Support in-place self-updating via `.NeTracker-Updater.exe.old` with rollback on failure and cleanup on next launch, plus retry loops around rename/remove operations to avoid transient Windows Defender scan locks.
- **Ed25519 update signatures (`Cargo.toml`, `updater/Cargo.toml`, `build.rs`, `updater/build.rs`, `src/updater.rs`, `updater/src/main.rs`, `.github/workflows/`):** Sign `SHA256SUMS.txt` into `SHA256SUMS.txt.sig` in CI (`UPDATER_SIGNING_KEY` secret) and verify with the compiled Ed25519 public key via `ring` before parsing checksums.
- **Updater hardening (`src/updater.rs`, `updater/src/main.rs`, `.github/workflows/build.yml`):** Pass the `exit_for_update` token via `stdin` (`--token-stdin`) instead of argv, use SemVer 2.0 `v<version>-test.<N>` pre-releases with exact `(major, minor, patch, !is_pre, pre_num)` `effective_floor` comparison, run post-launch IPC health-checks with automatic `.old` rollback on startup crash, launch the sibling updater directly on POSIX (and as a fallback on Windows for `noexec`/AppLocker), and verify `/proc/<pid>/exe` on Linux to eliminate PID-reuse false positives.
- **Plain-ASCII docs & production CI (`README.md`, `CHANGELOG.md`, `.github/workflows/`):** Replace non-ASCII punctuation with plain ASCII, remove temporary `stage/**` test triggers, and standardize release artifact names to `NeTracker-*`.

## [0.4.3] - 2026-12-26

- **Smart multi-channel updater (`src/updater.rs`, `updater/src/main.rs`, `src/main.rs`, `src/config.rs`, `ui/app.slint`):** Detect same-version pre-release commit changes via `+sha` build metadata (`NeTracker --version`, `version.txt`, GitHub `target_commitish` + body fallback), replace stacked amber banners with a unified `Official` / `Pre-release` segmented channel switcher and explicit `(new)` labels in About, keep the startup modal single-action, persist `dismissed_update_id` in `config.json`, gate official-user startup pre-release popups behind `include_prereleases`, raise release fetch window to `per_page=30`, and add decision-matrix unit tests.

## [0.4.2] - 2026-12-23

- **Windows ghost tray icon fix (`Cargo.toml`, `src/tray.rs`, `src/main.rs`):** Upgrade `tray-icon` `0.19 -> 0.29` (`default-features = false`) so `Shell_NotifyIconW(NIM_DELETE)` sets a valid `NOTIFYICONDATAW.cbSize` on exit instead of failing silently, remove redundant `set_visible(false)` before drop, poll built-in `MenuEvent`/`TrayIconEvent` receivers directly, and route `on_close_requested` (Alt+F4 / taskbar close) through `quit_app()`.
- **README preview banner (`README.md`, `assets/preview.jpg`, `.github/workflows/`):** Add light/dark UI preview image at the top of `README.md` and switch CI version-sync `sed` from line `1` to the first `^# NeTracker` heading.

## [0.4.1] - 2026-12-23

- **Compact update modal (`ui/app.slint`, `src/updater.rs`, `src/main.rs`):** Shrink and center the startup update modal (`min(320px, root.width - 48px)`) and replace the inline release notes dump with a clickable `View release notes on GitHub` link.
- **Ghost tray icon fix (`src/tray.rs`, `src/main.rs`):** Break the exit `Rc` timer cycle with `quit_app()`, call `TrayController::shutdown()` (`set_visible(false)` + explicit `drop` on Windows/macOS; `handle.shutdown()` on Linux) on every exit path, and gate macOS-only timer imports.
- **Remove Speed units (`src/config.rs`, `src/main.rs`, `ui/app.slint`):** Remove `speed_unit` setting and `Bytes/s` / `Bits/s` toggle; display all speeds consistently in `Bytes/s`.

## [0.4.0] - 2026-12-22

- **Focus Mode profiles (`src/config.rs`, `src/focus.rs`, `ui/app.slint`, `src/main.rs`, `native/focus_windows.cpp`):** Create, select, and delete named Focus Mode profiles (with delete confirmation dialog and automatic migration of legacy `focus_apps` into `Default`), add `?` help modals explaining WFP connection behavior and QoS DSCP limits, and add a single-file vs. folder-scan import menu (`IFileOpenDialog` + BFS top-down `.exe` priority).
- **Shared `Always Allowed` profile (`src/config.rs`, `src/focus.rs`, `ui/app.slint`):** Add a shared, reorderable `Always Allowed` app list active across every profile (e.g. Discord, TeamSpeak). Active profile apps receive primary QoS DSCP tiers (`46`/`40`/`34`/`30`), strictly outranking `Always Allowed` tiers (`26`/`18`/`14`/`10`) while preserving internal order in both lists.
- **Instant `ActiveStore` QoS & WFP download fix (`src/focus.rs`, `src/main.rs`, `native/focus_windows.cpp`):** Switch QoS priority rules from persistent registry writes to RAM-only `New-NetQosPolicy -PolicyStore ActiveStore -DSCPAction` (zero throttling) with background startup cleanup, and permit ICMPv4/ICMPv6 (Path MTU Discovery), DNS/DoT/DHCP on both `CONNECT` and `RECV_ACCEPT`, and the `NT SERVICE\Dnscache` service SID so direct browser downloads never hang while Windows Update stays blocked.
- **Crash-safe ETW recovery (`native/windows.cpp`):** Automatically stop and recreate an orphaned `NeTracker.Network.7A241B97` kernel ETW session on `ERROR_ALREADY_EXISTS` (`183`) so monitoring resumes immediately after a crash or Task Manager kill.
- **Consistent `NeTracker` naming (`src/storage.rs`, `src/tray.rs`, `native/windows.cpp`, `src/updater.rs`, `updater/`, `.github/workflows/`, `README.md`):** Standardize `Netracker` -> `NeTracker` and `netracker-updater` -> `NeTracker-Updater` across code, binaries, archives, `ProjectDirs`, and docs while retaining legacy asset fallback during upgrades.

## [0.3.10] - 2026-12-21

- **Auto-updater (`src/updater.rs`, `updater/`, `Cargo.toml`):** Cross-platform HTTPS update checker (`ureq` + rustls) with strict host allowlisting, 64 KB single-pass streaming download with `SHA256SUMS.txt` constant-time verification, PID-scoped `update-staging-<pid>` cleanup (plus stale-dir pruning), skip-if-identical updater copy with retry, immediate `.old` removal, and dual-mode `netracker-updater` workspace crate (`icons/updater.ico`).
- **Official & pre-release channels (`src/updater.rs`, `updater/src/main.rs`, `ui/app.slint`, `build.rs`):** Append `-test` to pre-release versions in About, detect installed version directly via `--version`, compare SemVer ignoring `-test` to prevent false downgrades, prompt before downloading in all actionable cases, allow optional rollback from a pre-release to the latest official release, and skip auto-relaunch in interactive console mode.
- **Graceful `exit_for_update` handoff (`src/single_instance.rs`, `src/main.rs`):** Per-process 128-bit loopback token lets the updater ask NeTracker to save state, release WFP/ETW handles, and exit cleanly before file replacement.
- **About & startup update UI (`ui/app.slint`, `build.rs`, `src/main.rs`):** Embed short Git commit hash next to the version in About (`v0.3.10 (<sha>)`), add animated `Check for updates` / `Install` / progress / error states inline in About, and show a tray-aware startup update modal only when the window is visible.
- **CI packaging (`.github/workflows/build.yml`, `.github/workflows/build-macos-attach.yml`, `README.md`):** Package Windows as a single `Netracker-Windows-x64.zip` bundling `NeTracker.exe` and `NeTracker-Updater.exe`, allow releases to publish without macOS only when `build-macos` is cancelled by GitHub runner capacity, and add a manual workflow to build and attach macOS artifacts + updated `SHA256SUMS.txt` to any existing release tag.

## [0.3.9] - 2026-12-21

- **Single instance (`src/single_instance.rs`, `src/main.rs`):** Bind loopback `127.0.0.1:47391` on startup so launching NeTracker again signals the running instance to show and focus its window (even when minimized or in the system tray) and exits immediately.
- **ETW message cleanup (`src/platform/windows.rs`):** Remove the duplicate-session error branch (`183`) superseded by single-instance enforcement.
- **Linux tray unminimize (`src/main.rs`):** Toggle window visibility and refocus inside `with_winit_window` before `ui.show()`/`apply_linux_min_size` so tray `Open` restores minimized windows on X11/Wayland.
- **Pre-release cleanup on official release (`.github/workflows/build.yml`):** Automatically delete any matching `v<version>-*` pre-release and tag in the `release` job after all builds/tests pass and immediately before publishing the official `v<version>` release.

## [0.3.8] - 2026-12-21

- **Linux X11/XWayland default backend (`src/main.rs`, `src/config.rs`, `ui/app.slint`):** Auto-enable `WINIT_UNIX_BACKEND=x11` on Linux when X11/XWayland (`DISPLAY`) is available (default `prefer_x11: true`) and add a Linux-only Settings toggle (`Use X11 backend (XWayland)`) taking effect after restart. Windows and macOS remain unchanged.

## [0.3.7] - 2026-12-20

- **Focus Mode (`native/focus_windows.cpp`, `src/focus.rs`, `build.rs`):** Windows-only dynamic WFP allowlist (`FWPM_SESSION_FLAG_DYNAMIC`) that blocks all outbound/inbound traffic except selected `.exe` files, loopback, DNS (`53`), and DHCP (`67`/`68`/`546`/`547`); crash-safe cleanup on close/exit.
- **Multi-app priority ordering (`src/focus.rs`, `src/config.rs`):** Reorderable allowlist applying Windows QoS DSCP tiers (`46`/`34`/`26`/`18`/`10`) by rank (`#1` highest) and native `GetOpenFileNameW` `.exe` picker; persisted in `config.json`.
- **Focus tab UI (`ui/app.slint`, `src/main.rs`):** Add `Focus` tab with `Windows only` badge, master toggle, status/error banners, rank/priority pills, up/down reorder controls, remove button, and custom scrollbar.

## [0.3.6] - 2026-12-20

- **Instant-save Settings (`ui/app.slint`, `src/main.rs`):** Remove the `Save changes` button; every setting (theme, refresh rate, speed units, startup, tray behavior) persists to `config.json` immediately on change.
- **Cross-platform System Tray (`src/tray.rs`, `Cargo.toml`):** Add native tray icon with `Open NeTracker`, `Settings`, and `Quit` menu using `tray-icon` on Windows/macOS and pure-Rust D-Bus `ksni` on Linux; support `Close to tray` and `Start minimized` using `run_event_loop_until_quit()`.
- **Cross-platform Start on boot (`src/autostart.rs`):** Toggle native startup registration via `HKCU\...\Run` on Windows, `LaunchAgents` plist on macOS, and `~/.config/autostart/netracker.desktop` on Linux.
- **Windows executable icon (`build.rs`, `Cargo.toml`):** Embed `icons/icon.ico` and version metadata into `Netracker-Windows-x64.exe` via `winresource`.

## [0.3.5] - 2026-12-20

- **Frameless custom titlebar (`ui/app.slint`, `src/main.rs`, `Cargo.toml`):** Enable `no-frame: true` with an integrated `36px` titlebar (vector logo, active tab indicator, minimize/maximize/restore/close controls) styled for dark/light themes.
- **Native drag & 8-edge resize (`src/main.rs`, `ui/app.slint`):** Wire `i-slint-backend-winit` `WinitWindowAccessor` for native OS `drag_window()` (plus double-click maximize) and 8-edge/corner `drag_resize_window(ResizeDirection)` across Windows, macOS, and Linux.

## [0.3.4] - 2026-12-20

- **4-tab responsive layout (`ui/app.slint`):** Left sidebar (`216px`) on wide windows switching to bottom navigation bar (`< 680px`) with `Overview`, `Applications`, `Settings`, and `About` tabs; add Applications shortcut card on Overview and `About` card with version, backend, updates link, GitHub link, and local data folder opener (`src/storage.rs`, `src/main.rs`).
- **Table alignment (`ui/app.slint`):** Lock numeric columns to fixed pixel widths (`92px`, or `82px`/`86px` in narrow view) with `horizontal-stretch: 1` + `overflow: elide` on `Application` so headers and rows align across every width.
- **Windows resize fix (`src/main.rs`):** Default `SLINT_BACKEND=winit-software` on Windows to stop asynchronous OpenGL/WGL swapchain tearing and transparent gaps during window resize.
- **Native Slint UI (`ui/app.slint`, `src/chart.rs`, `Cargo.toml`, `build.rs`):** Dark/light palettes, animated usage bars, expandable per-app breakdown drawers, toast pill, and pure-Rust anti-aliased RGBA8 60s bandwidth chart with hover crosshair/tooltip.
- **Cleanup & CI:** Remove Tauri files (`src/tray.rs`, `tauri.conf.json`, `capabilities/default.json`, `ui/{index.html,style.css,app.js,logo.svg}`) and switch Linux CI deps to Slint/fontconfig/X11/Wayland/OpenGL.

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
