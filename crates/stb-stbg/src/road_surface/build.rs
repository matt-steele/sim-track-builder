//! Building the road surface grid from the finished road (STBG-18). The road itself is
//! behind [`RoadSource`], so the Godot plus tool can answer it from the built road meshes, a
//! test from a formula, and this crate stays engine-free.

use super::{NO_SURFACE, RoadGrid};
use crate::manifest::RoadSurface;

/// Tolerance when dividing a length by a spacing, so 400 / 100 is 4 columns, not 5.
const RATIO_EPSILON: f64 = 1e-9;

/// The finished road, asked one track-space point at a time.
pub trait RoadSource {
    /// The road at `s` metres along the lap and `t` metres to the right of the racing line:
    /// its height minus the racing line's height at `s`, and its surface id (an index into the
    /// manifest's `surfaces`, never [`NO_SURFACE`]); `None` off the road.
    fn road_at(&self, s: f64, t: f64) -> Option<(f32, u8)>;
}

/// Columns a lap of `length_m` needs at `spacing_m`: a closed lap does not repeat its first
/// column, an open one reaches its end.
#[must_use]
pub fn expected_columns(length_m: f64, spacing_m: f64, closed: bool) -> u32 {
    let steps = (length_m / spacing_m - RATIO_EPSILON).ceil().max(1.0) as u32;
    if closed { steps } else { steps + 1 }
}

/// Rows from `across_min_m` to at least `across_max_m` at `spacing_m`.
#[must_use]
pub fn expected_rows(across_min_m: f64, across_max_m: f64, spacing_m: f64) -> u32 {
    let steps = ((across_max_m - across_min_m) / spacing_m - RATIO_EPSILON)
        .ceil()
        .max(1.0) as u32;
    steps + 1
}

/// Samples `source` at every cell of `spec`; cells it has no road for become none, height 0.
#[must_use]
pub fn build_grid(spec: &RoadSurface, source: &dyn RoadSource) -> RoadGrid {
    // Column-major, matching the file: each cross-section is filled before the next.
    let cells = spec.cells() as usize;
    let mut grid = RoadGrid {
        columns: spec.columns,
        rows: spec.rows,
        heights: Vec::with_capacity(cells),
        surfaces: Vec::with_capacity(cells),
    };
    for column in 0..spec.columns {
        let s = f64::from(column) * spec.along_spacing_m;
        for row in 0..spec.rows {
            let t = spec.across_min_m + f64::from(row) * spec.across_spacing_m;
            let (height, surface) = source.road_at(s, t).unwrap_or((0.0, NO_SURFACE));
            grid.heights.push(height);
            grid.surfaces.push(surface);
        }
    }
    grid
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::road_surface::sample::RoadSampler;

    /// A flat road 10 m wide (|t| <= 5) whose height rises 1 mm per metre along the lap.
    struct Ramp;

    impl RoadSource for Ramp {
        fn road_at(&self, s: f64, t: f64) -> Option<(f32, u8)> {
            (t.abs() <= 5.0).then_some(((s * 0.001) as f32, 0))
        }
    }

    fn spec() -> RoadSurface {
        RoadSurface {
            file: "physics/road_surface.bin".into(),
            columns: expected_columns(400.0, 100.0, true),
            rows: expected_rows(-8.0, 8.0, 4.0),
            along_spacing_m: 100.0,
            across_min_m: -8.0,
            across_spacing_m: 4.0,
        }
    }

    #[test]
    fn expected_columns_and_rows_follow_the_spacing() {
        assert_eq!(expected_columns(400.0, 100.0, true), 4);
        assert_eq!(expected_columns(400.0, 100.0, false), 5);
        assert_eq!(expected_columns(410.0, 100.0, true), 5);
        assert_eq!(expected_columns(0.0, 100.0, true), 1);
        assert_eq!(expected_rows(-8.0, 8.0, 4.0), 5);
        assert_eq!(expected_rows(-8.0, 9.0, 4.0), 6);
    }

    #[test]
    fn build_grid_fills_road_cells_and_marks_the_rest_none() {
        let grid = build_grid(&spec(), &Ramp);
        assert_eq!((grid.columns, grid.rows), (4, 5));
        // Row 0 is t = -8 (off the road), row 2 is t = 0.
        assert_eq!(grid.surfaces[grid.index(1, 0)], NO_SURFACE);
        assert_eq!(grid.heights[grid.index(1, 0)], 0.0);
        assert_eq!(grid.surfaces[grid.index(1, 2)], 0);
        assert!((grid.heights[grid.index(3, 2)] - 0.3).abs() < 1e-6);
    }

    #[test]
    fn a_built_grid_reads_back_through_the_sampler() {
        let spec = spec();
        let grid = build_grid(&spec, &Ramp);
        let sampler = RoadSampler {
            grid: &grid,
            spec: &spec,
            closed: true,
            length_m: 400.0,
        };
        let point = sampler.sample(250.0, 1.0).expect("on the road");
        assert!((point.height_offset - 0.25).abs() < 1e-5, "{point:?}");
        assert!(sampler.sample(250.0, -7.0).is_none());
    }
}
