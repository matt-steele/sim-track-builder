//! The road surface grid's manifest entry (STBG-18, STBG-FR-25).

use serde::{Deserialize, Serialize};

/// Where the road heightfield and surface map are, and how their cells map to track space:
/// `s` metres along the racing line, `t` metres to its right (docs/stbg/0.3.0/FORMAT.md).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoadSurface {
    /// The `physics/*.bin` file (layout in [`crate::road_surface`]).
    pub file: String,
    /// Cells along the lap.
    pub columns: u32,
    /// Cells across the road.
    pub rows: u32,
    /// Metres between columns.
    pub along_spacing_m: f64,
    /// Lateral offset of row 0 in metres (negative is left of the racing line).
    pub across_min_m: f64,
    /// Metres between rows.
    pub across_spacing_m: f64,
}

impl RoadSurface {
    /// The cell count.
    #[must_use]
    pub fn cells(&self) -> u64 {
        u64::from(self.columns) * u64::from(self.rows)
    }

    /// The lateral offset of the last row.
    #[must_use]
    pub fn across_max_m(&self) -> f64 {
        self.across_min_m + f64::from(self.rows - 1) * self.across_spacing_m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_and_across_max_follow_the_grid() {
        let grid = RoadSurface {
            file: "physics/r.bin".into(),
            columns: 4,
            rows: 3,
            along_spacing_m: 100.0,
            across_min_m: -6.0,
            across_spacing_m: 6.0,
        };
        assert_eq!(grid.cells(), 12);
        assert_eq!(grid.across_max_m(), 6.0);
    }
}
