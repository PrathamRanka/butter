# Dock visual direction

This document records the visual constraints for the native dock. It is a design reference, not a claim that the planned styling is implemented.

## Product character

Butter should feel like a small, deliberate part of the Windows desktop. It should be quiet when idle and clear when interacted with. The Windows taskbar remains the primary system surface. Butter must not imitate a web dashboard or compete with desktop windows for attention.

## Visual rules

- Use a deep neutral charcoal surface with a restrained border and soft separation from the desktop.
- Keep the dock compact. App icons are the primary content, not large cards or text labels.
- Use consistent icon sizing, optical alignment, and even spacing.
- Use one restrained accent for focus and running-app state. Do not use a rainbow of per-app decoration.
- Hover feedback should be subtle and immediate. Magnification must not cause neighboring icons to jump or the dock to resize abruptly.
- Prefer native Windows typography and familiar interaction behavior.
- Keep contrast high enough for labels, focus indication, and active states.
- Respect reduced-motion and keyboard interaction where the platform supports it.

## Avoid

- Neon gradients, glowing borders, excessive blur, and decorative glass effects.
- Oversized rounded cards around individual apps.
- Dashboard-style headings, stats, empty-state illustrations, or marketing copy inside the dock.
- Random animation, bouncing icons, or movement that makes the dock feel noisy.
- Decorative controls that do not perform a real action.

## Interaction states

Every app item should have a distinct, testable state for idle, hover, keyboard focus, pressed, and running. State changes should preserve layout stability. Running state must be based on actual process/window information, not inferred from whether the user clicked the icon.

## Validation

Review the dock at common Windows 11 scaling settings and on more than one monitor size. Check that the taskbar remains visible, labels remain legible, keyboard focus is visible, and motion does not cause layout shifts. Automated tests should cover platform-independent layout and state calculations; Windows CI compilation is not a substitute for manual Windows 11 visual verification.
