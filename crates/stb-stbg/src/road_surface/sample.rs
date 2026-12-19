//! Reading the road surface grid at a track-space point (STBG-FR-25): bilinear height from
//! the four nearest cells that are on the road, surface id of the nearest cell.

use super::{NO_SURFACE, RoadGrid};
use crate::manifest::RoadSurface;

/// What the road is at one point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoadPoint {
    /// Road height minus the racing line's height at the same `s`, metres.
    pub height_offset: f32,
    /// Index into the manifest's `surfaces`.
    pub surface: u8,
}

/// A grid with the manifest values and lap facts needed to read it.
///
/// Build it only from a package that passed `check::road` (columns, rows and the file size
/// agree, spacings and `length_m` are positive); on unchecked input it can panic.
#[derive(Debug, Clone, Copy)]
pub struct RoadSampler<'a> {
    /// The cells.
    pub grid: &'a RoadGrid,
    /// How cells map to track space.
    pub spec: &'a RoadSurface,
    /// Whether `s` wraps at `length_m`.
    pub closed: bool,
    /// The racing line's length, `track.length_m`.
    pub length_m: f64,
}

/// One axis position: the two cells around it and the weight of the second.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Axis {
    low: u32,
    high: u32,
    weight: f64,
}

impl RoadSampler<'_> {
    /// The road at distance `s` along the lap and `t` metres to the right of the racing line,
    /// or `None` outside the grid or where the nearest cell is off the road.
    #[must_use]
    pub fn sample(&self, s: f64, t: f64) -> Option<RoadPoint> {
        // Locate the cell square on each axis, then weigh its corners.
        let along = self.along_axis(s)?;
        let across = self.across_axis(t)?;
        let nearest = self.grid.index(
            if along.weight < 0.5 {
                along.low
            } else {
                along.high
            },
            if across.weight < 0.5 {
                across.low
            } else {
                across.high
            },
        );
        let surface = self.grid.surfaces[nearest];
        (surface != NO_SURFACE).then_some(())?;
        Some(RoadPoint {
            height_offset: self.blend_height(along, across)?,
            surface,
        })
    }

    /// The columns around `s`; a closed lap wraps, an open one stops at its ends.
    fn along_axis(&self, s: f64) -> Option<Axis> {
        // The last interval of a closed lap is shorter: it runs to the length, not a full step.
        let step = self.spec.along_spacing_m;
        let last = self.spec.columns - 1;
        let s = if self.closed {
            s.rem_euclid(self.length_m)
        } else {
            s
        };
        if s < 0.0 || (!self.closed && s > f64::from(last) * step) {
            return None;
        }
        let low = ((s / step).floor() as u32).min(last);
        let start = f64::from(low) * step;
        if low == last && self.closed {
            return Some(Axis {
                low,
                high: 0,
                weight: (s - start) / (self.length_m - start),
            });
        }
        let high = (low + 1).min(last);
        Some(Axis {
            low,
            high,
            weight: if high == low { 0.0 } else { (s - start) / step },
        })
    }

    /// The rows around `t`, or `None` outside the grid.
    fn across_axis(&self, t: f64) -> Option<Axis> {
        let last = self.spec.rows - 1;
        let position = (t - self.spec.across_min_m) / self.spec.across_spacing_m;
        if position < 0.0 || position > f64::from(last) {
            return None;
        }
        let low = (position.floor() as u32).min(last);
        let high = (low + 1).min(last);
        Some(Axis {
            low,
            high,
            weight: if high == low {
                0.0
            } else {
                position - f64::from(low)
            },
        })
    }

    /// Bilinear height over the corners that are on the road, renormalised.
    fn blend_height(&self, along: Axis, across: Axis) -> Option<f32> {
        // Off-road corners carry no height, so their weight is dropped, not read as 0 m.
        let (mut sum, mut total) = (0.0_f64, 0.0_f64);
        for (column, wc) in [(along.low, 1.0 - along.weight), (along.high, along.weight)] {
            for (row, wr) in [
                (across.low, 1.0 - across.weight),
                (across.high, across.weight),
            ] {
                let index = self.grid.index(column, row);
                let weight = wc * wr;
                if self.grid.surfaces[index] != NO_SURFACE && weight > 0.0 {
                    sum += weight * f64::from(self.grid.heights[index]);
                    total += weight;
                }
            }
        }
        (total > 0.0).then(|| (sum / total) as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 4 columns 100 m apart on a 400 m lap, 3 rows at -6, 0, 6 m; height is `column + row / 10`.
    fn fixture() -> (RoadGrid, RoadSurface, f64) {
        let spec = RoadSurface {
            file: "physics/r.bin".into(),
            columns: 4,
            rows: 3,
            along_spacing_m: 100.0,
            across_min_m: -6.0,
            across_spacing_m: 6.0,
        };
        let mut grid = RoadGrid {
            columns: 4,
            rows: 3,
            heights: vec![0.0; 12],
            surfaces: vec![0; 12],
        };
        for c in 0..4_u32 {
            for r in 0..3_u32 {
                let at = grid.index(c, r);
                grid.heights[at] = c as f32 + r as f32 / 10.0;
            }
        }
        (grid, spec, 400.0)
    }

    #[test]
    fn sample_interpolates_between_cells() {
        let (grid, spec, length_m) = fixture();
        let sampler = RoadSampler {
            grid: &grid,
            spec: &spec,
            closed: true,
            length_m,
        };
        let point = sampler.sample(150.0, 3.0).expect("on the road");
        assert!((point.height_offset - 1.65).abs() < 1e-5, "{point:?}");
        assert_eq!(point.surface, 0);
        assert_eq!(
            sampler.sample(100.0, 0.0).expect("on a cell").height_offset,
            1.1
        );
    }

    #[test]
    fn a_closed_lap_wraps_and_its_last_interval_is_short() {
        let (grid, mut spec, _) = fixture();
        // 350 m lap: the last interval runs 300 m to 350 m, then wraps to column 0.
        spec.columns = 4;
        let sampler = RoadSampler {
            grid: &grid,
            spec: &spec,
            closed: true,
            length_m: 350.0,
        };
        let mid = sampler.sample(325.0, -6.0).expect("in the short interval");
        assert!((mid.height_offset - 1.5).abs() < 1e-5, "{mid:?}");
        let wrapped = sampler.sample(350.0 + 100.0, 0.0).expect("wraps");
        assert_eq!(
            wrapped.height_offset,
            sampler.sample(100.0, 0.0).expect("same").height_offset
        );
        assert!(sampler.sample(-50.0, 0.0).is_some());
    }

    #[test]
    fn an_open_track_stops_at_its_ends() {
        let (grid, spec, _) = fixture();
        let sampler = RoadSampler {
            grid: &grid,
            spec: &spec,
            closed: false,
            length_m: 300.0,
        };
        assert!(sampler.sample(300.0, 0.0).is_some());
        assert!(sampler.sample(300.1, 0.0).is_none());
        assert!(sampler.sample(-0.1, 0.0).is_none());
    }

    #[test]
    fn outside_the_grid_across_has_no_road() {
        let (grid, spec, length_m) = fixture();
        let sampler = RoadSampler {
            grid: &grid,
            spec: &spec,
            closed: true,
            length_m,
        };
        assert!(sampler.sample(10.0, -6.1).is_none());
        assert!(sampler.sample(10.0, 6.1).is_none());
        assert!(sampler.sample(10.0, 6.0).is_some());
    }

    #[test]
    fn off_road_cells_carry_no_height_and_the_nearest_decides_the_surface() {
        let (mut grid, spec, length_m) = fixture();
        let none = grid.index(1, 2);
        grid.surfaces[none] = NO_SURFACE;
        let sampler = RoadSampler {
            grid: &grid,
            spec: &spec,
            closed: true,
            length_m,
        };
        // Nearest cell is the none cell: no road.
        assert!(sampler.sample(100.0, 6.0).is_none());
        // Nearest is on the road; the none corner's weight is dropped.
        let point = sampler.sample(100.0, 2.0).expect("nearest is on the road");
        assert!((point.height_offset - 1.1).abs() < 1e-5, "{point:?}");
        // Every corner none: no road.
        for c in 0..4 {
            let at = grid.index(c, 1);
            grid.surfaces[at] = NO_SURFACE;
        }
        let sampler = RoadSampler {
            grid: &grid,
            spec: &spec,
            closed: true,
            length_m,
        };
        assert!(sampler.sample(100.0, 0.0).is_none());
    }
}
