//! Platform-independent models and layout calculations for Butter.

pub mod layout;
pub mod preferences;

pub use layout::{DockLayout, DockMetrics, DockPosition, Rect};
pub use preferences::DockPreferences;
