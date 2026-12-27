# Git hooks

Run `bash scripts/setup-hooks.sh` once after cloning on Git Bash, WSL, macOS, or Linux. On Windows PowerShell, run `powershell -ExecutionPolicy Bypass -File scripts/setup-hooks.ps1` (Git Bash is required).

Git then runs `.githooks/post-commit` after every commit. It formats only supported files included in the commit: Rust with rustfmt, and Markdown/JSON/YAML with the repository-pinned Prettier version.

If formatting changes a committed file, the hook creates a separate `style: auto-format committed files` commit. Push normally to send both commits. The hook does not recursively process its own formatting commit. Files with uncommitted edits are skipped to avoid overwriting work.

Git hooks are local and are not installed automatically by clone. CI remains the authoritative check. Formatting cannot fix compilation, test, lint, or platform-specific failures.
