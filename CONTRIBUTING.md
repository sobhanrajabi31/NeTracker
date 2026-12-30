# Contributing to NeTracker

Thanks for contributing to NeTracker. Keep pull requests focused, small, and tested on the platforms you touch.

## Prerequisites

- **Rust** stable toolchain (`cargo` and `rustc`)
- **Windows:** Visual Studio C++ Build Tools (for `native/windows.cpp` and `native/focus_windows.cpp`)
- **Linux:** `nethogs` plus Slint/X11/Wayland dev packages (`build-essential`, `pkg-config`, `libssl-dev`, `libdbus-1-dev`, `libfontconfig1-dev`, `libxkbcommon-dev`, `libxcb-shape0-dev`, `libxcb-xfixes0-dev`, `libxcb-render0-dev`, `libgl1-mesa-dev`, `libegl1-mesa-dev`, `libwayland-dev`, `libx11-dev`, `libxi-dev`, `libxcursor-dev`, `libxrandr-dev`)
- **macOS:** Xcode Command Line Tools

## Development Commands

```bash
# Type-check both main app and standalone updater
cargo check --workspace

# Run unit tests
cargo test --workspace

# Build release binaries
cargo build --release --workspace
```

## Branches & Commits

- Create feature or bug-fix branches using `feat/<topic>` or `fix/<topic>`.
- Use concise imperative commit messages: `<type>(<scope>): <summary>` (for example, `fix(updater): handle transient Defender lock`).
- Follow `.agents/skills/concise-release-docs/SKILL.md` for repository documentation.

## Changelog Convention

Under each `## [X.Y.Z] - YYYY-MM-DD` heading in `CHANGELOG.md`:
- **`### Highlights`**: short, plain-language bullets for end users (used directly in GitHub Releases).
- **`### Technical Changes`**: concise engineering bullets with file paths, identifiers, and root cause -> fix.

## Security & Release Rules

- Do **not** commit private signing keys (`.pem`, `.key`) or alter `updater_public_key` / `lock_rollback` unless explicitly coordinating a release.
- Keep workflow files and developer docs ASCII-only to avoid encoding issues across platforms.
