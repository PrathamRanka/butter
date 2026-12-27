# Development guide

Read [AGENTS.md](AGENTS.md) before making changes. This guide describes the current Butter codebase and must be checked against source and CI.

## Product and architecture

Butter is a native Windows 11 floating dock that coexists with the Windows taskbar. `butter-core` owns platform-independent geometry and validated preferences. `butter-app` owns Win32 windowing, Start Menu discovery, shell launching, and Windows application-data persistence.

The current prototype persists app order and the dock's top/bottom position in `%APPDATA%/Butter/preferences.json`. It chooses the monitor containing the foreground window at startup. These are startup behaviors, not full multi-monitor or interactive settings support.

Still incomplete: live running-app detection and focus, hover magnification, previews, drag reordering, per-monitor DPI adaptation, keyboard/accessibility review, installer validation, and manual Windows 11 testing. Do not describe planned work as implemented.

## Implementation standards

- Match the workspace edition, MSRV, dependency versions, and established conventions.
- Keep Windows handles and APIs in `butter-app`; keep reusable calculations in `butter-core`.
- Prefer the standard library and existing dependencies. Add dependencies only for concrete needs.
- Keep unsafe blocks narrow and document their safety invariants.
- Check return values and report failures explicitly.
- Preserve the Windows taskbar and existing desktop behavior.
- Check `ShellExecuteW` return values and surface launch failures to the user; do not silently discard shell errors.
- Update documentation in the same change as user-visible behavior or architecture changes.

## Development lifecycle

1. Read `AGENTS.md`, `README.md`, `CONTRIBUTING.md`, and `docs/ROADMAP.md`.
2. Inspect current implementations, callers, tests, manifests, and CI.
3. Define acceptance criteria and choose the smallest correct implementation.
4. Implement focused regression tests and update documentation.
5. Run formatting, tests, lint, and build checks.
6. Review the complete diff and verify CI on the final commit.
7. Report automated CI separately from manual Windows 11 testing.

## Validation

```powershell
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
```

Use `.github/workflows/ci.yml` as the authority for the CI matrix. For Windows-specific changes, successful Windows CI does not replace manual Windows 11 runtime verification.

## Automatic formatting

After pushes, `.github/workflows/ci.yml` runs `scripts/auto-format.sh`. The workflow applies rustfmt and Prettier, then commits formatting changes to the same-repository branch when needed. Do not add local hooks or a second formatter workflow. Fork PRs cannot use the repository token to push formatter commits.

## Roadmap discipline

`docs/ROADMAP.md` is the source of truth for phase scope and verified progress. Check an item only after its behavior exists and the relevant validation passes. Record manual Windows testing separately from CI.
