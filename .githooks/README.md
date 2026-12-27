# Git hooks

Run `powershell -ExecutionPolicy Bypass -File scripts/setup-hooks.ps1` once after cloning Butter.

Git will then run `.githooks/pre-commit` before every commit. It formats staged Rust files with rustfmt and staged Markdown, JSON, and YAML files with the repository-pinned Prettier version. Changed staged files are re-staged automatically.

To format the whole repository manually, run:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/format.ps1
```

The hook is a local developer safeguard. Git hooks are not copied by clone and can be bypassed with `git -c core.hooksPath=/dev/null commit`; CI remains the authoritative check. Install the hook on every clone. Formatting cannot prevent compile, test, lint, or platform-specific failures.
