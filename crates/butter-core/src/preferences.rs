//! Validated, platform-independent dock preferences.

use crate::layout::DockPosition;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DockPreferences {
    pub app_order: Vec<String>,
    pub position: DockPosition,
    pub edge_inset: f32,
}

impl Default for DockPreferences {
    fn default() -> Self {
        Self {
            app_order: Vec::new(),
            position: DockPosition::Bottom,
            edge_inset: 18.0,
        }
    }
}

impl DockPreferences {
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.edge_inset.is_finite()
            && (0.0..=256.0).contains(&self.edge_inset)
            && self.app_order.iter().all(|name| !name.trim().is_empty())
            && self.app_order.iter().enumerate().all(|(index, name)| {
                !self.app_order[..index]
                    .iter()
                    .any(|previous| previous.eq_ignore_ascii_case(name))
            })
    }

    pub fn move_app(&mut self, from: usize, to: usize) -> bool {
        if from >= self.app_order.len() || to >= self.app_order.len() {
            return false;
        }
        let app = self.app_order.remove(from);
        self.app_order.insert(to, app);
        true
    }

    #[must_use]
    pub fn ordered_apps<'a>(&self, discovered: &'a [String]) -> Vec<&'a str> {
        let mut ordered: Vec<&str> = Vec::with_capacity(discovered.len());
        for saved in &self.app_order {
            if let Some(app) = discovered
                .iter()
                .find(|app| app.eq_ignore_ascii_case(saved))
            {
                if !ordered
                    .iter()
                    .any(|existing| existing.eq_ignore_ascii_case(app))
                {
                    ordered.push(app.as_str());
                }
            }
        }
        for app in discovered {
            if !ordered
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(app))
            {
                ordered.push(app.as_str());
            }
        }
        ordered
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        assert!(DockPreferences::default().is_valid());
    }

    #[test]
    fn rejects_invalid_insets_and_duplicate_names() {
        for edge_inset in [f32::NAN, f32::INFINITY, -1.0, 257.0] {
            assert!(
                !DockPreferences {
                    edge_inset,
                    ..DockPreferences::default()
                }
                .is_valid()
            );
        }
        assert!(
            !DockPreferences {
                app_order: vec!["Editor".into(), "editor".into()],
                ..DockPreferences::default()
            }
            .is_valid()
        );
    }

    #[test]
    fn move_app_validates_indices() {
        let mut preferences = DockPreferences {
            app_order: vec!["Browser".into(), "Editor".into(), "Terminal".into()],
            ..DockPreferences::default()
        };
        assert!(preferences.move_app(2, 0));
        assert_eq!(preferences.app_order, ["Terminal", "Browser", "Editor"]);
        assert!(!preferences.move_app(3, 0));
    }

    #[test]
    fn saved_order_preserves_new_discoveries() {
        let preferences = DockPreferences {
            app_order: vec!["terminal".into(), "BROWSER".into()],
            ..DockPreferences::default()
        };
        let apps = vec!["Browser".into(), "Editor".into(), "Terminal".into()];
        assert_eq!(
            preferences.ordered_apps(&apps),
            ["Terminal", "Browser", "Editor"]
        );
    }
}
