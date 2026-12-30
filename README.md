<div align="center">

<h1>
  <img src="assets/logo.svg" alt="NeTracker" width="38" height="38" align="absmiddle" />
  &nbsp;NeTracker
</h1>

<p><strong>Pure Rust | Real-Time Per-App Monitor | Windows Focus Mode | Ed25519 Signed Updater | Zero Telemetry</strong></p>

<p>
  <a href="https://github.com/sobhanrajabi31/NeTracker/releases/latest">
    <img src="https://img.shields.io/badge/VERSION-v0.5.0-2563EB?style=for-the-badge&logo=github&logoColor=white" alt="Latest Version" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/LICENSE-MIT-16A34A?style=for-the-badge" alt="MIT License" />
  </a>
  <a href="#overview">
    <img src="https://img.shields.io/badge/UI-SLINT_1.9-38BDF8?style=for-the-badge&logoColor=0D1012" alt="Slint 1.9 UI" />
  </a>
  <a href="https://sobhanrajabi31.github.io/NeTracker/">
    <img src="https://img.shields.io/badge/WEBSITE-LIVE_SITE-1E293B?style=for-the-badge" alt="Live Website" />
  </a>
</p>

<p>
  <a href="#platform-support">
    <img src="https://img.shields.io/badge/PLATFORMS-WIN_%7C_MACOS_%7C_LINUX-10B981?style=for-the-badge" alt="Platforms" />
  </a>
  <a href="https://github.com/sobhanrajabi31/cross-platform-updater-skill">
    <img src="https://img.shields.io/badge/UPDATER-ED25519_%2B_SHA--256-D97706?style=for-the-badge" alt="Ed25519 + SHA-256 Updater" />
  </a>
  <a href="#overview">
    <img src="https://img.shields.io/badge/PRIVACY-ZERO_TELEMETRY-16A34A?style=for-the-badge" alt="Zero Telemetry" />
  </a>
</p>

<p>
  <a href="https://github.com/sobhanrajabi31/NeTracker/actions/workflows/build.yml">
    <img src="https://github.com/sobhanrajabi31/NeTracker/actions/workflows/build.yml/badge.svg" alt="Build Status" />
  </a>
  <a href="https://github.com/sobhanrajabi31/NeTracker/actions/workflows/pages.yml">
    <img src="https://github.com/sobhanrajabi31/NeTracker/actions/workflows/pages.yml/badge.svg" alt="Pages Status" />
  </a>
  <img src="https://img.shields.io/badge/Rust-stable-000000?style=flat&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Slint-1.9-2379F4?style=flat" alt="Slint 1.9" />
  <img src="https://img.shields.io/badge/Windows-ETW_%2B_WFP-0078D4?style=flat" alt="Windows ETW + WFP" />
  <a href="https://github.com/sobhanrajabi31/cross-platform-updater-skill">
    <img src="https://img.shields.io/badge/Blueprint-cross--platform--updater--skill-1E293B?style=flat" alt="cross-platform-updater-skill" />
  </a>
</p>

<p>
  A lightweight, privacy-first, <strong>real-time network monitor</strong> with gaming Focus Mode for Windows, macOS, and Linux.<br />
  Built in pure Rust with native Slint UI - zero WebView2, zero background services, zero telemetry.
</p>

<p>
  <a href="https://sobhanrajabi31.github.io/NeTracker/">Live Website &amp; Simulator</a> |
  <a href="#installation">Installation</a> |
  <a href="#focus-mode-windows">Focus Mode</a> |
  <a href="https://github.com/sobhanrajabi31/NeTracker/releases">Releases</a> |
  <a href="https://github.com/sobhanrajabi31/cross-platform-updater-skill">Updater Skill</a>
</p>

<p>
  <strong>English</strong> | <a href="README.fa.md">فارسی</a>
</p>

</div>

---

<p align="center">
  <img src="assets/preview.jpg" alt="NeTracker Light & Dark UI Preview" width="100%" />
</p>

## Overview

Windows services, updaters, and background apps often download or upload silently, spiking ping in online games and saturating bandwidth. NeTracker monitors per-application traffic locally with zero cloud sync, analytics, or persistent daemons - and adds Windows **Focus Mode** (WFP) to restrict internet access to your active game profile and shared **Always Allowed** apps. Built in pure Rust with native Slint `1.9` UI (no WebView2/WebKitGTK), it runs only while the app is open.

## Features

- **Gaming Focus Mode (Windows):** Block silent background apps via crash-safe kernel WFP sessions with per-game profiles, folder auto-scan, shared **Always Allowed** tier, and outbound QoS priority - see [Focus Mode](#focus-mode-windows).
- Live per-application download/upload counters and smooth HiDPI 60s bandwidth chart with hover tooltip
- Responsive 5-tab layout (`Overview`, `Applications`, `Focus`, `Settings`, `About`): sidebar on wide screens, bottom bar when narrow
- Expandable per-application breakdown rows (down/up share, live rates, process name)
- Daily usage statistics stored locally with screen-aware default sizing and persisted window state
- Cross-platform system tray, start on boot, and single-instance window wake
- Built-in auto-updater (`NeTracker-Updater`) with Ed25519 signatures (`SHA256SUMS.txt.sig`), constant-time `SHA256SUMS.txt` verification, Named Pipe / `0600` Unix Domain Socket IPC, `--token-stdin` handoff, startup health-check auto-rollback, and official/pre-release channels - built with [cross-platform-updater-skill](https://github.com/sobhanrajabi31/cross-platform-updater-skill)
- Dark and light themes with vector branding
- Independent monitoring thread; stops completely on exit
- No WebView2/WebKitGTK, persistent service, cloud sync, or telemetry

## Focus Mode (Windows)

Windows services, updaters, and background apps often download or upload silently, spiking ping in online games. **Focus Mode** uses Windows Filtering Platform (WFP) dynamic sessions to block all non-essential apps so only your allowed executables use the network.

- **Per-game profiles & folder scan:** Create, switch, and delete named profiles (with delete confirmation; one active at a time). Add a single `.exe` to the active profile, or scan a game/app folder to create a new profile named after the folder with every `.exe` inside ranked top-down by directory depth.
- **Shared `Always Allowed` tier:** Keep apps like Discord or TeamSpeak connected across every profile without duplicating them. Every active profile app strictly outranks `Always Allowed`.
- **Outbound QoS priority (`ActiveStore`) & limits:** Applies RAM-only DSCP tags (`46`/`40`/`34`/`30` for the active profile; `26`/`18`/`14`/`10` for `Always Allowed`) with zero speed throttling. DSCP only tags **outbound (upload)** packets - it can help streaming, voice, or uploads on Wi-Fi (WMM) and QoS-capable routers, does **not** affect inbound (download) traffic, and many ISPs ignore DSCP tags. Shaping inbound traffic requires a Microsoft-signed kernel driver (EV/WHQL), which adds significant cost and complexity outside the current scope (may be considered later).
- **Connection behavior & crash safety:** WFP blocks **new** connections only, so already-open downloads/TCP streams may continue until closed (close background apps before enabling for best results). Loopback, ICMPv4/ICMPv6 (Path MTU Discovery), DNS/DoT/DHCP, and `NT SERVICE\Dnscache` remain allowed while Windows Update stays blocked. `FWPM_SESSION_FLAG_DYNAMIC`, RAM-only `ActiveStore` policies, and ETW error `183` auto-recovery ensure network access and monitoring recover cleanly after exit or Task Manager kill.

## Platform Support

| Platform | Backend | Requirements & Notes |
| --- | --- | --- |
| Windows 10/11 x64 | ETW (`native/windows.cpp`) | No WebView2 required. Uses synchronous `winit-software` rendering for tear-free resizing. Run as administrator if ETW access is denied. |
| Linux x64 | NetHogs (`nethogs`) | Install `nethogs` and X11/Wayland/OpenGL runtime libs (`libfontconfig1-dev`, `libxkbcommon-dev`, etc. for builds). Requires packet-capture permissions. |
| macOS ARM64 & Intel | `nettop` (built-in) | Ad-hoc signed, not notarized. |

## Installation

Download the latest archive for your platform from [Releases](https://github.com/sobhanrajabi31/NeTracker/releases).

### Windows

Extract `NeTracker-Windows-x64.zip` and run `NeTracker.exe` - no installer or WebView2 required (`NeTracker-Updater.exe` is included in the same folder for automatic and standalone updates). If ETW monitoring is denied, right-click `NeTracker.exe` and choose **Run as administrator**.

### Linux (Ubuntu / Debian)

Install `nethogs` and grant packet-capture capabilities so NeTracker runs without `sudo`:

```bash
sudo apt update && sudo apt install -y nethogs
sudo setcap "cap_net_admin,cap_net_raw+ep" "$(which nethogs)"
```

Extract and launch `NeTracker-Linux-x64.tar.gz`:

```bash
mkdir -p ~/.local/share/netracker
tar -xzf ~/Downloads/NeTracker-Linux-x64.tar.gz -C ~/.local/share/netracker
chmod +x ~/.local/share/netracker/NeTracker ~/.local/share/netracker/NeTracker-Updater
~/.local/share/netracker/NeTracker
```

Optional app-launcher entry:

```bash
mkdir -p ~/.local/share/applications
cat > ~/.local/share/applications/netracker.desktop <<EOF
[Desktop Entry]
Name=NeTracker
Comment=Real-time network usage monitor
Exec=$HOME/.local/share/netracker/NeTracker
Icon=$HOME/.local/share/netracker/icon.png
Terminal=false
Type=Application
Categories=Network;System;Monitor;
EOF
```

### macOS (Apple Silicon & Intel)

Download `NeTracker-macOS-ARM64.zip` (M-series) or `NeTracker-macOS-Intel.zip`, then move the app bundle and clear the Gatekeeper quarantine flag (builds are ad-hoc signed, not notarized):

```bash
unzip ~/Downloads/NeTracker-macOS-*.zip -d /Applications
xattr -dr com.apple.quarantine /Applications/NeTracker.app
open /Applications/NeTracker.app
```

## Releases & Versioning

NeTracker uses [Semantic Versioning](https://semver.org/) (`MAJOR.MINOR.PATCH`). `Cargo.toml` is the single source of truth.

On every push to `main`/`master` (or manual dispatch), `.github/workflows/build.yml`:

1. Verifies the version from `Cargo.toml`.
2. Builds 5 artifacts: `NeTracker-Windows-x64.zip`, `NeTracker-Linux-x64.tar.gz`, `NeTracker-macOS-ARM64.zip`, `NeTracker-macOS-Intel.zip`, and `NeTracker-Source.zip`.
3. `main`/`master` publishes official `v<version>` releases; `fix/**`, `feat/**`, and `hotfix/**` publish SemVer 2.0 `v<version>-test.<N>` pre-releases (e.g. `v0.5.1-test.1` -> `v0.5.1-test.2` -> `v0.5.1`) with `SHA256SUMS.txt`, Ed25519 signature `SHA256SUMS.txt.sig`, `Rollback-Lock: v<min_rollback_version>`, and extracted notes from [CHANGELOG.md](CHANGELOG.md). Publishing an official release deletes all pre-releases and tags in `(prev_official, target_official]` after publish succeeds.
4. `lock_rollback` and `min_rollback_version` in `Cargo.toml` are compiled into both binaries (no user-editable lock file) and published as `Rollback-Lock` metadata; when locked, rollback options are silently hidden in both GUI and `NeTracker-Updater`.
5. Official (non-prerelease) releases auto-update the version badge in `README.md` and `README.fa.md`, and `.github/workflows/sync-release-notes.yml` keeps release notes (preserving `Rollback-Lock`) and the README version badges synced. Every workflow run prunes previous completed Actions runs and artifacts while keeping only the latest run (`retention-days: 7`).

## Build from Source

Requires Rust stable and platform Slint/fontconfig/windowing prerequisites.

```bash
# Ubuntu runtime dependency
sudo apt install nethogs

# Build release binaries
cargo build --release --workspace

# Run tests
cargo test --workspace
```

## Limitations

- Counters start when the app launches; no pre-startup traffic is recovered.
- Per-process attribution is best effort; VPN and local network traffic may affect totals.
- `nethogs` and `nettop` output formats can vary by OS/version.
- Platform monitoring permissions are required; helpers run only while NeTracker is open.
- ETW event-loss reporting is not yet implemented; not intended for billing.

## License

[MIT](LICENSE)
