//! Deterministic dock geometry independent of the windowing backend.

use serde::{Deserialize, Serialize};

/// Logical position of the dock relative to the monitor work area.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DockPosition {
    Bottom,
    Top,
}

/// An axis-aligned rectangle measured in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// User-tunable dimensions for the dock surface.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DockMetrics {
    pub width: f32,
    pub height: f32,
    pub edge_inset: f32,
}

impl Default for DockMetrics {
    fn default() -> Self {
        Self {
            width: 560.0,
            height: 76.0,
            edge_inset: 18.0,
        }
    }
}

/// Calculates a dock rectangle inside a monitor work area.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DockLayout {
    pub position: DockPosition,
    pub metrics: DockMetrics,
}

impl Default for DockLayout {
    fn default() -> Self {
        Self {
            position: DockPosition::Bottom,
            metrics: DockMetrics::default(),
        }
    }
}

impl DockLayout {
    /// Places the dock horizontally centered and inset from the selected work-area edge.
    ///
    /// Returns `None` when the work area or requested dimensions are invalid.
    #[must_use]
    pub fn calculate(self, work_area: Rect) -> Option<Rect> {
        let values = [
            work_area.x,
            work_area.y,
            work_area.width,
            work_area.height,
            self.metrics.width,
            self.metrics.height,
            self.metrics.edge_inset,
        ];
        if values.iter().any(|value| !value.is_finite())
            || work_area.width <= 0.0
            || work_area.height <= 0.0
            || self.metrics.width <= 0.0
            || self.metrics.height <= 0.0
            || self.metrics.edge_inset < 0.0
            || self.metrics.width > work_area.width
            || self.metrics.height + self.metrics.edge_inset > work_area.height
        {
            return None;
        }

        let x = work_area.x + (work_area.width - self.metrics.width) / 2.0;
        let y = match self.position {
            DockPosition::Bottom => {
                work_area.y + work_area.height - self.metrics.height - self.metrics.edge_inset
            },
            DockPosition::Top => work_area.y + self.metrics.edge_inset,
        };
        Some(Rect {
            x,
            y,
            width: self.metrics.width,
            height: self.metrics.height,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORK_AREA: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 1920.0,
        height: 1080.0,
    };

    #[test]
    fn default_layout_centers_dock_at_bottom() {
        let rect = DockLayout::default().calculate(WORK_AREA).unwrap();
        assert_eq!(rect.x, 680.0);
        assert_eq!(rect.y, 986.0);
        assert_eq!(rect.width, 560.0);
        assert_eq!(rect.height, 76.0);
    }

    #[test]
    fn top_layout_respects_edge_inset() {
        let layout = DockLayout {
            position: DockPosition::Top,
            ..DockLayout::default()
        };
        let rect = layout.calculate(WORK_AREA).unwrap();
        assert_eq!(rect.y, 18.0);
        assert_eq!(rect.x + rect.width / 2.0, 960.0);
    }

    #[test]
    fn layout_centers_inside_nonzero_work_area() {
        let area = Rect {
            x: 100.0,
            y: 40.0,
            width: 1600.0,
            height: 900.0,
        };
        let rect = DockLayout::default().calculate(area).unwrap();
        assert_eq!(rect.x + rect.width / 2.0, 900.0);
    }

    #[test]
    fn rejects_non_finite_geometry() {
        let invalid = Rect {
            width: f32::NAN,
            ..WORK_AREA
        };
        assert!(DockLayout::default().calculate(invalid).is_none());
    }

    #[test]
    fn rejects_dock_larger_than_work_area() {
        let layout = DockLayout {
            metrics: DockMetrics {
                width: 2_000.0,
                ..DockMetrics::default()
            },
            ..DockLayout::default()
        };
        assert!(layout.calculate(WORK_AREA).is_none());
    }

    #[test]
    fn rejects_negative_edge_inset() {
        let layout = DockLayout {
            metrics: DockMetrics {
                edge_inset: -1.0,
                ..DockMetrics::default()
            },
            ..DockLayout::default()
        };
        assert!(layout.calculate(WORK_AREA).is_none());
    }
}
