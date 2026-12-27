# Agent instructions

This file is the entry point for every coding agent working in Butter. Read it before inspecting or changing code. Then read the relevant project guide and roadmap before planning work.

## Required reading

1. `README.md` for the product, current capabilities, requirements, and build commands.
2. `DEVELOPMENT.md` for architecture, implementation rules, workflow, and validation.
3. `CONTRIBUTING.md` for pull-request, formatting, and review expectations.
4. `docs/ROADMAP.md` before choosing, starting, or marking any planned work.

Re-read the relevant files whenever the task or repository state changes. Treat the checked-out source and current CI configuration as authoritative. Never rely on remembered code, old diffs, issue descriptions, or previous agent output when the current files can be inspected.

## Non-negotiable rules

### Understand before editing

- Inspect the current branch, working tree, relevant source files, tests, manifests, and callers before proposing a change.
- Trace existing behavior end to end. Search for an existing implementation before adding another one.
- Confirm the current public APIs, dependency versions, Rust toolchain, target platform, and CI commands from the repository.
- Do not assume a planned feature exists. Verify it in code and describe missing behavior as missing.

### Keep the implementation small

- Prefer the smallest correct change that solves the stated problem.
- Do not add helper functions, wrappers, traits, modules, configuration layers, or dependencies without a concrete need. In particular, do not extract a one-use helper just to make code look abstract.
- Reuse existing code and types. Do not copy-paste logic or create a second source of truth.
- Avoid speculative features, unrelated refactors, premature optimization, and drive-by formatting.
- Keep names, types, and control flow clear. Optimize for maintainability, not minimum line count at the expense of clarity.

### Correctness and safety

- Match the repository's Rust edition, MSRV, dependency versions, and established conventions.
- Keep platform-specific code behind the appropriate platform boundary. Keep reusable behavior in `butter-core` when it is genuinely platform-independent.
- Keep `unsafe` blocks as small as possible and document the safety invariant at the point of use.
- Handle errors explicitly. Do not silently discard failures or report success after a failed operation.
- Do not invent Windows API behavior. Verify signatures and feature requirements against the installed dependency/API definitions and compile for the target.
- Do not add a dependency when the standard library or an existing dependency is sufficient.

### Tests and documentation

- Add or update focused tests for changed behavior, including edge cases and regressions.
- Update the relevant documentation in the same change whenever behavior, architecture, setup, requirements, decisions, or roadmap status changes.
- Every implementation commit must include the documentation update relevant to that commit. If no existing documentation is affected, add a concise note to the PR explaining why no documentation change is needed. Never change roadmap checkboxes without evidence.
- Keep README, DEVELOPMENT, CONTRIBUTING, and ROADMAP consistent. Do not duplicate long instructions across files. Link to the canonical section instead.
- Do not claim a feature, test, platform, or validation result that has not been verified.

### Delivery and CI

- Follow the repository's current GitHub Actions workflow. GitHub Actions performs automatic formatting after pushes; do not add local hooks or a second formatter workflow.
- Do not disable, weaken, skip, or bypass a failing check to make CI green. Fix the underlying issue.
- Before requesting review, inspect the complete diff and run the relevant checks. CI must pass on the final commit.
- For Windows-only behavior, require successful Windows CI compilation/tests and clearly distinguish those from manual runtime verification on Windows 11.
- Report exact checks and their outcomes. If a check could not run or CI is still pending, say so plainly. Never say all checks passed while any required check is failing, pending, skipped, or unknown.
- Keep each PR focused. Do not mix unrelated implementation and documentation changes.

## Required completion report

When finishing a task, report:

1. What changed and why.
2. Tests and checks run, with actual results.
3. CI status for the final commit.
4. Any limitations or follow-up work.

If the final CI result is not green, do not present the task as complete.
