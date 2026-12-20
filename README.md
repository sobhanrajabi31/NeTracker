# NeTracker `v0.3.4`

**See where your data goes.**

A lightweight, privacy-first, real-time network usage monitor for Windows, macOS and Linux.

`Rust` · `Cross-platform` · `Open Source` · `No Telemetry` · `No Background Services`

## Overview

NeTracker tracks per-application download and upload traffic locally with zero cloud sync, analytics, or persistent daemons. Built in pure Rust with native Slint `1.9` UI (no WebView2/WebKitGTK), it runs a background monitoring thread only while the app is open.

## Features

- Live per-application download/upload counters and smooth HiDPI 60s bandwidth chart with hover tooltip
- Responsive 4-tab layout (`Overview`, `Applications`, `Settings`, `About`): sidebar on wide screens, bottom bar when narrow
- Expandable per-application breakdown rows (down/up share, live rates, process name)
- Daily usage statistics stored locally with screen-aware default sizing and persisted window state
- Dark and light themes with vector branding
- Independent monitoring thread; stops completely on exit
- No WebView2/WebKitGTK, persistent service, cloud sync, or telemetry

## Platform Support

| Platform | Backend | Requirements & Notes |
| --- | --- | --- |
| Windows 10/11 x64 | ETW (`native/windows.cpp`) | No WebView2 required. Uses synchronous `winit-software` rendering for tear-free resizing. Run as administrator if ETW access is denied. |
| Linux x64 | NetHogs (`nethogs`) | Install `nethogs` and X11/Wayland/OpenGL runtime libs (`libfontconfig1-dev`, `libxkbcommon-dev`, etc. for builds). Requires packet-capture permissions. |
| macOS ARM64 & Intel | `nettop` (built-in) | Ad-hoc signed, not notarized. |

## Installation

Download the latest archive for your platform from [Releases](https://github.com/sobhanrajabi31/NeTracker/releases).

### Windows

Run `Netracker-Windows-x64.exe` directly — no installer or WebView2 required. If ETW monitoring is denied, right-click the executable and choose **Run as administrator**.

### Linux (Ubuntu / Debian)

Install `nethogs` and grant packet-capture capabilities so NeTracker runs without `sudo`:

```bash
sudo apt update && sudo apt install -y nethogs
sudo setcap "cap_net_admin,cap_net_raw+ep" "$(which nethogs)"
```

Extract and launch `Netracker-Linux-x64.tar.gz`:

```bash
mkdir -p ~/.local/share/netracker
tar -xzf ~/Downloads/Netracker-Linux-x64.tar.gz -C ~/.local/share/netracker
chmod +x ~/.local/share/netracker/netracker
~/.local/share/netracker/netracker
```

Optional app-launcher entry:

```bash
mkdir -p ~/.local/share/applications
cat > ~/.local/share/applications/netracker.desktop <<EOF
[Desktop Entry]
Name=NeTracker
Comment=Real-time network usage monitor
Exec=$HOME/.local/share/netracker/netracker
Icon=$HOME/.local/share/netracker/icon.png
Terminal=false
Type=Application
Categories=Network;System;Monitor;
EOF
```

If Wayland shows rendering issues, launch via XWayland: `WINIT_UNIX_BACKEND=x11 ~/.local/share/netracker/netracker`.

### macOS (Apple Silicon & Intel)

Download `Netracker-macOS-ARM64.zip` (M-series) or `Netracker-macOS-Intel.zip`, then move the app bundle and clear the Gatekeeper quarantine flag (builds are ad-hoc signed, not notarized):

```bash
unzip ~/Downloads/Netracker-macOS-*.zip -d /Applications
xattr -dr com.apple.quarantine /Applications/Netracker.app
open /Applications/Netracker.app
```

## Releases & Versioning

NeTracker uses [Semantic Versioning](https://semver.org/) (`MAJOR.MINOR.PATCH`). `Cargo.toml` is the single source of truth.

On every push to `main`/`master` (or manual dispatch), `.github/workflows/build.yml`:

1. Verifies the version from `Cargo.toml`.
2. Builds 5 artifacts: `Netracker-Windows-x64.exe`, `Netracker-Linux-x64.tar.gz`, `Netracker-macOS-ARM64.zip`, `Netracker-macOS-Intel.zip`, and `Netracker-Source.zip`.
3. `main`/`master` publishes official `v<version>` releases; `fix/**`, `feat/**`, `hotfix/**`, and `stage/**` publish `v<version>-test` pre-releases with `SHA256SUMS.txt` and extracted notes from [CHANGELOG.md](CHANGELOG.md). Existing releases and tags are never deleted.
4. Official (non-prerelease) releases auto-update the version badge on line 1 of `README.md`, and `.github/workflows/sync-release-notes.yml` keeps release notes and the README version synced. Every workflow run prunes previous completed Actions runs and artifacts while keeping only the latest run (`retention-days: 7`).

## Build from Source

Requires Rust stable and platform Slint/fontconfig/windowing prerequisites.

```bash
# Ubuntu runtime dependency
sudo apt install nethogs

# Build release binary
cargo build --release

# Run tests
cargo test
```

## Limitations

- Counters start when the app launches; no pre-startup traffic is recovered.
- Per-process attribution is best effort; VPN and local network traffic may affect totals.
- `nethogs` and `nettop` output formats can vary by OS/version.
- Platform monitoring permissions are required; helpers run only while NeTracker is open.
- ETW event-loss reporting is not yet implemented; not intended for billing.

## License

[MIT](LICENSE)
