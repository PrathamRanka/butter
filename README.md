# Butter

A native Windows 11 floating dock, built in Rust.

Butter is being developed as a safe, incremental desktop-shell companion. During Phase 1 it runs beside the Windows taskbar and does not hide, replace, or modify it.

## Status

**Phase 1: foundation and floating dock prototype.** The initial workspace establishes the native Win32 application, deterministic layout primitives, formatting, linting, tests, and CI. Application discovery, launching, hover interactions, and multi-monitor behavior are future Phase 1 work.

## Requirements

- Windows 11 x64 for the native application.
- Rust stable toolchain (MSRV: 1.85, edition 2024).
- Visual Studio C++ Build Tools with the Windows SDK.

## Build and test

```powershell
cargo build --workspace
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p butter-app
```

## Workspace

- `butter-core`: platform-independent dock layout model and unit tests.
- `butter-app`: native Windows entry point and window setup.

See [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/ROADMAP.md](docs/ROADMAP.md).
