# NeTracker `v0.4.0`

**See where your data goes.**

A lightweight, privacy-first, real-time network usage monitor for Windows, macOS and Linux.

`Rust` · `Cross-platform` · `Open Source` · `No Telemetry` · `No Background Services`

## Overview

NeTracker tracks per-application download and upload traffic locally with zero cloud sync, analytics, or persistent daemons. Built with Rust and Tauri v2, it runs a background monitoring thread only while the app is open.

## Features

- Live per-application download/upload counters and bandwidth chart
- Daily usage statistics stored locally
- Dark and light themes with system tray integration
- Optional launch at sign-in
- Independent monitoring thread; stops completely on exit
- No persistent service, cloud sync, or telemetry

## Platform Support

| Platform | Backend | Requirements & Notes |
| --- | --- | --- |
| Windows 10/11 x64 | ETW (`native/windows.cpp`) | Edge WebView2 Runtime. Run as administrator if ETW access is denied. Auto-start does not elevate privileges. |
| Linux x64 | NetHogs (`nethogs`) | Install `nethogs` and WebKitGTK 4.1 (`libwebkit2gtk-4.1-dev` for builds). Requires packet-capture permissions. Tray support depends on desktop environment. |
| macOS ARM64 & Intel | `nettop` (built-in) | Ad-hoc signed, not notarized. |

## Releases & Versioning

NeTracker uses [Semantic Versioning](https://semver.org/) (`MAJOR.MINOR.PATCH`). `Cargo.toml` is the single source of truth; CI fails if `tauri.conf.json` or `ui/index.html` diverges.

On every push to `main`/`master` (or manual dispatch), `.github/workflows/build.yml`:

1. Verifies the version across `Cargo.toml`, `tauri.conf.json`, and `ui/index.html`.
2. Builds 5 artifacts: `Netracker-Windows-x64.exe`, `Netracker-Linux-x64.tar.gz`, `Netracker-macOS-ARM64.zip`, `Netracker-macOS-Intel.zip`, and `Netracker-Source.zip`.
3. `main`/`master` publishes official `v<version>` releases; `fix/**`, `feat/**`, `hotfix/**`, and `stage/**` publish `v<version>-test` pre-releases with `SHA256SUMS.txt` and extracted notes from [CHANGELOG.md](CHANGELOG.md). Existing releases and tags are never deleted.
4. Official (non-prerelease) releases auto-update the version badge on line 1 of `README.md`, and `.github/workflows/sync-release-notes.yml` keeps release notes and the README version synced. Every workflow run prunes previous completed Actions runs and artifacts while keeping only the latest run (`retention-days: 7`).

## Build from Source

Requires Rust stable and platform Tauri prerequisites.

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
