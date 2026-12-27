# Development guide

This guide describes how to make changes to the current Butter codebase. Read it after [AGENTS.md](AGENTS.md), and verify every detail against the checked-out source before implementation.

## 1. Product and current scope

Butter is a native Windows 11 floating dock built in Rust. It is designed to run alongside the Windows taskbar without hiding, replacing, or modifying it.

The current Phase 1 prototype creates a frameless, always-on-top dock, discovers Start Menu shortcuts, and launches them through the Windows shell. A small fallback set is used when shortcut discovery returns no entries. The dock has a rounded dark window surface and evenly spaced native Windows buttons with icons extracted from each Start Menu shortcut through the Windows Shell. If icon extraction fails, the button falls back to its text label.

Do not describe planned work as implemented. In particular, further custom control styling, running-app indicators, hover magnification, window previews, drag reordering, persisted settings, and multi-monitor support remain roadmap items until the code and tests prove otherwise.

## 2. Repository structure

| Path                       | Responsibility                                                             |
| -------------------------- | -------------------------------------------------------------------------- |
| `crates/butter-core`       | Platform-independent dock models, geometry, and unit tests.                |
| `crates/butter-app`        | Desktop application entry point and Windows-specific application behavior. |
| `docs/ROADMAP.md`          | Product phases, current completion state, and planned work.                |
| `scripts/auto-format.sh`   | Formatter invoked by GitHub Actions after pushes.                          |
| `.github/workflows/ci.yml` | Automatic formatting and cross-platform Rust validation.                   |

This table is a starting map, not a substitute for inspecting the actual files. Update it when the repository structure changes.

## 3. Architecture boundaries

- Keep platform-independent models and calculations in `butter-core`.
- Keep Win32 windowing, shell integration, and other Windows APIs in `butter-app`.
- Do not move Windows handles or API-specific types into the core crate.
- Prefer existing workspace types and crate boundaries over new abstractions.
- Add a module only when it owns a coherent responsibility and improves the existing structure.
- Keep cross-crate APIs narrow and intentional.

Before changing a boundary, inspect the workspace manifests and all callers. Update this guide if the architecture actually changes.

## 4. Implementation standards

### Rust and dependencies

- Use the workspace edition, MSRV, and dependency declarations in the current root `Cargo.toml`. Do not copy version assumptions from old notes.
- Prefer straightforward, idiomatic Rust and the standard library.
- Add dependencies only when they provide necessary functionality that existing dependencies cannot reasonably provide. Explain the need in the PR.
- Avoid unnecessary helper functions. A helper is justified when it removes meaningful duplication, names a non-obvious operation, or creates a useful independently testable unit. Do not create one-use wrappers by default.
- Avoid repeated logic, duplicated state, needless cloning, and broad public APIs.
- Keep changes scoped. Do not reformat or refactor unrelated code.

### Windows and unsafe code

- Verify Windows API types, signatures, feature flags, ownership, and handle lifetimes against the current `windows` crate version.
- Keep unsafe blocks narrow. Add a brief safety comment that states the invariant being relied on.
- Check return values and propagate errors using the existing error conventions.
- Do not claim runtime behavior is verified merely because the code compiles. Record manual Windows 11 testing separately.

### User experience

- Preserve the taskbar and existing desktop behavior unless a roadmap-approved feature explicitly requires otherwise.
- Keep interactions predictable and keyboard/accessibility behavior in mind.
- Avoid adding UI states or settings that are not backed by working behavior.
- Update the README and roadmap when user-visible capabilities or limitations change.

## 5. Standard development lifecycle

Use this sequence for every non-trivial task:

1. **Orient:** Read `AGENTS.md`, this guide, `README.md`, `CONTRIBUTING.md`, and `docs/ROADMAP.md`. Inspect the branch and working tree.
2. **Define:** Identify the user problem, acceptance criteria, affected crates/files, platform constraints, and tests. Keep the scope to one coherent change.
3. **Inspect:** Read current implementations, call sites, tests, manifests, and CI. Search for existing behavior before writing anything.
4. **Plan:** Choose the smallest implementation that meets the acceptance criteria. Identify documentation that must change in the same commit.
5. **Implement:** Follow existing architecture and conventions. Avoid unrelated changes and speculative abstractions.
6. **Test:** Add or update regression tests. Run formatting, tests, lint, and build checks appropriate to the change.
7. **Review:** Inspect the full diff for correctness, unnecessary code, stale comments, secrets, accidental files, and documentation accuracy.
8. **Deliver:** Commit focused changes, open a focused PR, and verify required GitHub Actions checks on the final commit.

For small changes, combine steps naturally, but do not skip source inspection, validation, or final diff review.

## 6. Validation

The repository's documented baseline commands are:

```powershell
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
```

Run them from the repository root. Use the current CI workflow as the final authority for the exact matrix and commands. CI currently validates the Rust workspace on Windows and Ubuntu after the automatic formatting job.

For a Windows-specific change:

- Confirm the Windows CI job compiles and passes.
- Run the application and manually verify the affected behavior on Windows 11 when a Windows runtime is available.
- State clearly when manual runtime testing was not performed.

Never mark a check as passed based on an earlier commit, a local-only result, or an unverified assumption. The final commit must have green required checks before the work is called complete.

## 7. Formatting and GitHub Actions

After a push, `.github/workflows/ci.yml` runs `scripts/auto-format.sh`. It applies rustfmt and Prettier to the supported file types. If formatting changes tracked files, the workflow commits and pushes those changes to the same repository branch. Validation then runs against the formatted commit.

- Do not add local Git hooks or ask contributors to create a formatting commit.
- Do not create a parallel formatter workflow.
- Do not weaken CI or suppress lint errors to get a green result.
- Fork pull requests cannot use the repository token to push formatter commits. Keep this limitation explicit.

Always inspect the current workflow before changing CI assumptions. Update this guide and CONTRIBUTING if the formatting or validation process changes.

## 8. Documentation and roadmap discipline

Documentation is part of the implementation, not a later cleanup task.

- Update the roadmap in the same commit when a milestone's scope or verified status changes.
- Update README when product capabilities, setup, requirements, or user-facing behavior changes.
- Update this guide when architecture, development commands, dependencies, or engineering rules change.
- Update CONTRIBUTING when PR, review, or CI processes change.
- Keep each document focused and link to canonical guidance instead of copying it.
- A roadmap item may be checked only after the behavior exists and its acceptance criteria have been validated. Mark manual verification separately from CI verification.
- Do not create speculative dates, release promises, performance claims, or completion percentages.

## 9. Product phases

The canonical phase list and item-level status live in [docs/ROADMAP.md](docs/ROADMAP.md). Use that file to select work and update progress. Do not silently reorder phases or mark future-phase work complete.
