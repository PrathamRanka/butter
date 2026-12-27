# Contributing

## Before you start

Read [AGENTS.md](AGENTS.md), [DEVELOPMENT.md](DEVELOPMENT.md), and [docs/ROADMAP.md](docs/ROADMAP.md) before changing code. Inspect the current implementation and CI workflow. Do not rely on stale assumptions or mark planned behavior as implemented.

## Pull requests

Keep PRs focused. Describe the user problem, scope, and acceptance criteria. Add tests for logic changes, update relevant documentation in the same change, and provide evidence for platform-specific behavior. Do not claim Windows runtime behavior is verified unless it was tested on Windows 11.

Before requesting review:

- Inspect the complete diff and remove unrelated changes.
- Run the relevant formatting, test, lint, and build checks.
- Confirm required GitHub Actions checks pass on the final commit.
- State any checks that could not run and any manual testing that remains.

Do not disable or weaken a check to make CI pass. See [DEVELOPMENT.md](DEVELOPMENT.md) for the full development lifecycle and validation rules.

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
