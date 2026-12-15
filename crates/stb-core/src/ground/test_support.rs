//! Shared outlines for the ground tests: axis-aligned rectangles sampled 1 m apart,
//! with heights from any function of the plan position.

use super::area::SurfaceKind;
use super::outline::{AreaOutline, GroundVertex};

/// Vertices from `from` to `to` (both included), one per metre, heights from `height`.
fn line(from: (f64, f64), to: (f64, f64), height: &dyn Fn(f64, f64) -> f64) -> Vec<GroundVertex> {
    let count = (from.0 - to.0).hypot(from.1 - to.1).ceil().max(1.0) as usize;
    (0..=count)
        .map(|k| {
            let along = k as f64 / count as f64;
            let x = from.0 + (to.0 - from.0) * along;
            let y = from.1 + (to.1 - from.1) * along;
            GroundVertex {
                x,
                y,
                height_m: height(x, y),
            }
        })
        .collect()
}

/// A rectangle from `(x0, y0)` to `(x1, y1)` as an outline: the seam along the bottom
/// edge, the boundary up the left side, across the top and down the right side.
pub fn rectangle(
    id: &str,
    (x0, y0, x1, y1): (f64, f64, f64, f64),
    layer: u32,
    surface: SurfaceKind,
    height: &dyn Fn(f64, f64) -> f64,
) -> AreaOutline {
    let mut outer = line((x0, y0), (x0, y1), height);
    outer.extend(line((x0, y1), (x1, y1), height).into_iter().skip(1));
    outer.extend(line((x1, y1), (x1, y0), height).into_iter().skip(1));
    AreaOutline {
        id: id.to_owned(),
        surface,
        layer,
        seam: line((x0, y0), (x1, y0), height),
        outer,
    }
}
