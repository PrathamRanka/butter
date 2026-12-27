# Butter

A native Windows 11 floating dock, built in Rust.

Butter is a lightweight desktop companion. It runs alongside the Windows taskbar and does not hide, replace, or modify it.

## Current status

**Phase 1: interactive dock prototype.** Butter creates a frameless, always-on-top dock, discovers Start Menu shortcuts, and launches them through the Windows shell. It falls back to Explorer, Notepad, and Terminal when no shortcuts are found.

The dock uses a rounded dark surface with compact app-icon buttons. Preferences are stored in `%APPDATA%/Butter/preferences.json`. Butter restores the saved app order and top/bottom edge position. At startup it selects the monitor containing the foreground window.
If Windows cannot launch a selected shortcut, Butter now displays the shell error instead of failing silently.

Hover magnification, window previews, live running-app indicators, interactive drag reordering, full per-monitor DPI adaptation, installer validation, and manual Windows 11 testing remain incomplete. See [docs/ROADMAP.md](docs/ROADMAP.md) for the current acceptance gate.

The visual direction is documented in [docs/DESIGN.md](docs/DESIGN.md). It favors a quiet, native Windows feel over decorative effects.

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

- `butter-core`: platform-independent dock layout and preference models with unit tests.
- `butter-app`: Windows windowing, Start Menu shortcut discovery, settings persistence, and shell launching.

## Project guides

- [AGENTS.md](AGENTS.md): required instructions for coding agents.
- [DEVELOPMENT.md](DEVELOPMENT.md): architecture, engineering standards, lifecycle, and validation.
- [CONTRIBUTING.md](CONTRIBUTING.md): contribution and pull-request process.
- [docs/ROADMAP.md](docs/ROADMAP.md): product phases and verified progress.
- [docs/DESIGN.md](docs/DESIGN.md): visual direction and interaction principles.
