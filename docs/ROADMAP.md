# Roadmap

This roadmap is the source of truth for planned product work and verified progress. Items are checked only when implemented and validated. Read [AGENTS.md](../AGENTS.md) and [DEVELOPMENT.md](../DEVELOPMENT.md) before starting a phase or changing its scope.

## Phase 1 — Floating dock

**Goal:** deliver a useful, stable Windows 11 dock that coexists with the Windows taskbar.

### Completed

- [x] Rust workspace and native Windows application entry point
- [x] Frameless, always-on-top dock window prototype
- [x] Platform-independent dock geometry model and unit tests
- [x] Formatting, linting, and CI checks
- [x] Start Menu shortcut discovery
- [x] Click-to-launch for discovered shortcuts
- [x] Fallback launch entries when no shortcuts are found
- [x] Shell icon extraction for Start Menu shortcuts and icon buttons
- [x] Rounded dock surface and evenly spaced app-icon buttons

### Remaining

- [ ] Further custom control styling and visual polish
- [ ] Running-app indicators and focus existing windows
- [ ] Hover states and spring-based icon magnification
- [ ] Window previews
- [ ] Reordering and persisted preferences
- [ ] Multi-monitor and per-monitor DPI handling
- [ ] Manual Windows 11 validation and performance baseline
- [ ] Accessibility and keyboard interaction review
- [ ] Installer and clean install/uninstall validation

**Acceptance gate:** core dock behavior is covered by tests where practical, Windows CI is green, manual Windows 11 behavior is recorded, and the taskbar remains untouched. Do not close Phase 1 based on compilation alone.

## Phase 2 — Pill and home panel

**Goal:** add a compact companion panel without destabilizing the dock.

- [ ] Define panel interaction and window lifecycle
- [ ] Music and media session controls
- [ ] Clipboard stash
- [ ] Timer and focus mode
- [ ] Notifications
- [ ] Settings and persistence for panel features

**Acceptance gate:** each feature has a clear permission/data boundary, failure state, tests where practical, and documented behavior. Integrate features incrementally rather than shipping unconnected controls.

## Phase 3 — Launcher and search

**Goal:** make launching apps and finding local content fast.

- [ ] App launcher
- [ ] File search
- [ ] Calculator and command shortcuts

**Acceptance gate:** search is responsive, keyboard accessible, cancellable, and does not block the UI thread. Document indexing and privacy behavior before implementation.

## Phase 4 — System integration

**Goal:** provide useful Windows controls through supported system interfaces.

- [ ] Quick settings
- [ ] Audio routing and per-app volume
- [ ] Brightness and tray icons
- [ ] Window switcher

**Acceptance gate:** use supported Windows APIs, handle missing devices and permission failures, and verify behavior on supported Windows 11 configurations. Do not promise controls that the OS or hardware does not expose.

## Phase 5 — Reliability and polish

**Goal:** make Butter dependable to install, run, update, and recover.

- [ ] Multi-monitor hardening
- [ ] Theme adaptation
- [ ] Crash recovery
- [ ] Installer and updater
- [ ] Startup behavior and clean uninstall
- [ ] Resource usage and performance baseline
- [ ] Release checklist and support documentation

**Acceptance gate:** release builds are reproducible, upgrade/uninstall paths are tested, failures are diagnosable, and performance claims are backed by measurements.

## Planning rules

- Work on the earliest incomplete phase unless a dependency or user priority justifies otherwise.
- Split phases into small PRs with explicit acceptance criteria.
- Update this roadmap in the same commit when scope or verified status changes.
- Never check an item based only on a plan, mockup, compile result, or unverified claim.
- Record manual Windows testing separately from automated CI.
- Do not add dates or release promises without an agreed schedule.
