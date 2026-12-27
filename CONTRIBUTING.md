# Contributing

## Pull requests

Keep PRs focused. Describe user-visible behavior, add tests for logic changes, update docs when behavior or architecture changes, and provide evidence for platform-specific behavior. Do not claim Windows behavior is verified unless tested on Windows.

## Automatic formatting after commits

Install the post-commit hook once in each clone.

On Git Bash, WSL, or macOS/Linux:

```bash
bash scripts/setup-hooks.sh
```

On Windows PowerShell with Git for Windows installed:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/setup-hooks.ps1
```

After installation, every successful commit triggers the formatter for supported files included in that commit:

- Rust: rustfmt using Rust edition 2024.
- Markdown, JSON, and YAML: Prettier 3.5.3, following the repository's Prettier configuration.

The hook runs after the original commit exists. If it changes formatting, it creates a second commit named `style: auto-format committed files`. Your normal `git push` pushes both commits. The hook avoids recursively formatting its own follow-up commit and skips files that already have uncommitted edits, so it does not overwrite those edits.

To format the entire repository manually:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/format.ps1
```

Git hooks are local and are not installed automatically by cloning. Install the hook once per clone. CI remains the final gate for compilation, tests, lint, and platform-specific behavior. Formatting cannot fix those failures.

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
