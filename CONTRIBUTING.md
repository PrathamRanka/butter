# Contributing

## Pull requests

Keep PRs focused. Describe user-visible behavior, add tests for logic changes, update docs when behavior or architecture changes, and provide evidence for platform-specific behavior. Do not claim Windows behavior is verified unless tested on Windows.

## Automatic formatting before commits

Install the repository hook once on each clone:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/setup-hooks.ps1
```

After installation, every commit automatically formats staged Rust files with rustfmt and staged Markdown, JSON, and YAML files with Prettier. The hook re-stages the formatted files. To format the entire repository manually:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/format.ps1
```

Git hooks are local and are not installed automatically by cloning. CI remains the final gate and catches compilation, test, lint, and platform-specific failures that formatting cannot fix.

## Local checks

```powershell
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
```

## Style

- Use rustfmt as the canonical Rust formatter.
- Use Prettier for Markdown, JSON, YAML, and supported text files. Rust is excluded.
- Prefer small modules and typed errors.
- Keep unsafe blocks narrow and document their safety invariants.
- Keep platform-independent behavior in `butter-core`; isolate Win32 calls in `butter-app`.

The workspace uses Rust edition 2024 and declares Rust 1.85 as its MSRV.
