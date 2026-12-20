# Netracker

See where your data goes.

A privacy-focused desktop network usage monitor built
with Rust and Tauri.

## Features

- Live per-application network usage
- Download and upload counters
- Daily statistics
- Live bandwidth chart
- Dark and light appearances
- System tray
- Optional launch at sign-in
- Local data storage
- Independent background monitoring thread
- No persistent service
- No cloud synchronization
- No analytics

## Platforms

### Windows

Windows 10 or Windows 11 x64.

Requires Microsoft Edge WebView2 Runtime.

The ETW monitoring backend may require administrator
access. If monitoring is denied, close Netracker and
choose Run as administrator.

Automatic launch at sign-in does not automatically
grant administrative privileges.

### Linux

Requires NetHogs and the distribution's Tauri runtime
dependencies, including WebKitGTK 4.1.

Install NetHogs using your distribution's package
manager.

For Ubuntu:

    sudo apt install nethogs

NetHogs requires appropriate packet-capture permissions.

System tray support depends on the desktop environment.

### macOS

Uses the built-in nettop command.

Intel and Apple Silicon targets are included.

The GitHub build is ad-hoc signed, not notarized.

## GitHub Actions

Open:

    Actions > Netracker Cross Platform Build

Select Run workflow.

Download the desired artifact.

## Local development

Install Rust stable and the platform-specific Tauri
development prerequisites.

Build:

    cargo build --release

Tests:

    cargo test

## Privacy

Netracker stores network usage statistics locally.

No remote API is required for application monitoring.

## Limitations

- Statistics begin when monitoring starts.
- No historical traffic is recovered from before startup.
- Local network and VPN accounting may affect totals.
- Per-process traffic is best effort.
- Platform monitoring permissions are required.
- NetHogs and nettop output formats can differ by version.
- Closing the application completely stops monitoring.
- Linux and macOS monitoring helpers run only while
  the application is active.
- ETW event-loss reporting is not yet implemented.
- The current build is not intended for billing purposes.

## Status

Development build 0.3.0.

Cross-platform compilation and runtime validation are
required before a stable release.
