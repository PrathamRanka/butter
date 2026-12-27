# Butter

A native Windows 11 floating dock, built in Rust.

Butter is a lightweight desktop companion. It runs alongside the Windows taskbar and does not hide, replace, or modify it.

## Current status

**Phase 1: interactive dock prototype.** Butter creates a frameless, always-on-top dock and discovers shortcuts from the current-user and all-users Start Menu. Clicking a dock button opens its shortcut through the Windows shell. If no shortcuts are found, a small Explorer, Notepad, and Terminal fallback set is shown.

The dock uses a rounded dark surface with evenly spaced app-icon buttons. Icons are extracted from Start Menu shortcuts through the Windows Shell, with text labels as a fallback when icon extraction fails. Further custom control styling, running-app indicators, hover magnification, window previews, drag reordering, settings persistence, and multi-monitor support are not implemented yet.

The visual direction for future work is documented in [docs/DESIGN.md](docs/DESIGN.md). It prioritizes a quiet, native Windows feel over decorative effects.

## Requirements

- Windows 11 x64 for the native application.
- Rust stable toolchain (MSRV: 1.85, edition 2024).
- Visual Studio C++ Build Tools with the Windows SDK.

## Build and test

Run these commands from the repository root:

```powershell
cargo build --workspace
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p butter-app
```

## Workspace

- `butter-core`: platform-independent dock layout model and unit tests.
- `butter-app`: Windows windowing, Start Menu shortcut discovery, and shell launching.

## Project guides

- [AGENTS.md](AGENTS.md): required instructions for coding agents.
- [DEVELOPMENT.md](DEVELOPMENT.md): architecture, engineering standards, lifecycle, and validation.
- [CONTRIBUTING.md](CONTRIBUTING.md): contribution and pull-request process.
- [docs/ROADMAP.md](docs/ROADMAP.md): product phases and verified progress.
- [docs/DESIGN.md](docs/DESIGN.md): visual direction and interaction principles.
