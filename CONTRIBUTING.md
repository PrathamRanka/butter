# Contributing

## Pull requests

Keep PRs focused. Describe user-visible behavior, add tests for logic changes, update docs when behavior or architecture changes, and provide evidence for platform-specific behavior. Do not claim Windows behavior is verified unless tested on Windows.

## Automatic formatting

Formatting is handled by GitHub Actions. After you push a commit, the workflow runs:

- Rust formatting with rustfmt using the workspace's Rust toolchain.
- Markdown, JSON, and YAML formatting with Prettier 3.5.3.

If formatting changes files, the workflow commits the result to the same branch as `style: auto-format`. The Rust validation jobs then run against that formatted commit. You do not need to install Git hooks, run a local formatter, or push a formatting commit yourself.

This automatic push works for branches in this repository. GitHub does not grant the repository token permission to push commits to fork branches, so fork pull requests cannot use this auto-commit flow.

## Local checks

You can still run these checks locally before pushing:

```powershell
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
```

## Style

- Use rustfmt as the canonical Rust formatter.
- Use Prettier for Markdown, JSON, and YAML. Rust is excluded.
- Prefer small modules and typed errors.
- Keep unsafe blocks narrow and document their safety invariants.
- Keep platform-independent behavior in `butter-core`; isolate Win32 calls in `butter-app`.

The workspace uses Rust edition 2024 and declares Rust 1.85 as its MSRV.
