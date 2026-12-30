![NeTracker Light & Dark UI Preview](assets/preview.jpg)

# NeTracker `v0.5.0`

**See where your data goes.**

A lightweight, privacy-first, real-time network monitor with gaming Focus Mode for Windows, macOS, and Linux

`Rust` | `Cross-platform` | `Open Source` | `No Telemetry` | `No Background Services` | [Website](https://sobhanrajabi31.github.io/NeTracker/)

## Overview

Windows services, updaters, and background apps often download or upload silently, spiking ping in online games and saturating bandwidth. NeTracker monitors per-application traffic locally with zero cloud sync, analytics, or persistent daemons - and adds Windows **Focus Mode** (WFP) to restrict internet access to your active game profile and shared **Always Allowed** apps. Built in pure Rust with native Slint `1.9` UI (no WebView2/WebKitGTK), it runs only while the app is open.

## Features

- **Gaming Focus Mode (Windows):** Block silent background apps via crash-safe kernel WFP sessions with per-game profiles, folder auto-scan, shared **Always Allowed** tier, and outbound QoS priority - see [Focus Mode](#focus-mode-windows).
- Live per-application download/upload counters and smooth HiDPI 60s bandwidth chart with hover tooltip
- Responsive 5-tab layout (`Overview`, `Applications`, `Focus`, `Settings`, `About`): sidebar on wide screens, bottom bar when narrow
- Expandable per-application breakdown rows (down/up share, live rates, process name)
- Daily usage statistics stored locally with screen-aware default sizing and persisted window state
- Cross-platform system tray, start on boot, and single-instance window wake
- Built-in auto-updater (`NeTracker-Updater`) with HTTPS host allowlisting, `SHA256SUMS.txt` verification, official/pre-release channels, and silent or interactive terminal modes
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
5. Official (non-prerelease) releases auto-update the version badge in `README.md`, and `.github/workflows/sync-release-notes.yml` keeps release notes (preserving `Rollback-Lock`) and the README version synced. Every workflow run prunes previous completed Actions runs and artifacts while keeping only the latest run (`retention-days: 7`).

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
