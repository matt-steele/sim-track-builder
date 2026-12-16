//! Road wear along the racing line (T-175, T-204): rubber laid down where the AI
//! line corners, brakes and accelerates hard, painted into the road's macro image.
//!
//! Matt's rules: the rubber sits over the AI line the export writes (`fast_lane.ai`),
//! as three layers of statistical spread, not a band. A layer wears only where the
//! line's g passes its threshold ([`layers`]): cornering and braking above 0.7 g,
//! on-throttle above 0.4 g. Each is a bell across the road centred on the line, the
//! tighter the faster the point, with braking also trailing off towards the inside of
//! the corner. [`load`] takes each AI point's g, [`track`] places the points on the
//! road, and [`paint`] sums the layers into the
//! [`RoadAtlas`](crate::mesh::RoadAtlas) columns the road's UVs read.

mod layers;
mod load;
mod paint;
mod track;
mod zones;

pub use layers::{
    BRAKING_SPREAD_FAST, BRAKING_SPREAD_SLOW, BRAKING_THRESHOLD_G, CORNER_SPREAD_FAST_M,
    CORNER_SPREAD_SLOW_M, CORNERING_THRESHOLD_G, FAST_SPEED_MPS, Layers, MIN_TAIL_M,
    SLOW_SPEED_MPS, TAIL_FRACTION, THROTTLE_SPREAD, THROTTLE_THRESHOLD_G, THROTTLE_WEIGHT,
    point_layers,
};
pub use load::{
    CORNER_LOOKAHEAD_M, CORNER_SIDE_G, PointLoad, SMOOTH_WINDOW_M, point_loads, smoothed,
    smoothed_open,
};
pub use paint::{DARKEST, MACRO_SCALE, MAX_MACRO_SIDE, macro_side, paint_wear};
pub use track::{LOOKAHEAD_M, PROFILE_STEP_M, WearProfile, WearSample, wear_samples};
pub use zones::{ZONE_STRETCH, zone_envelope};

use crate::acdata::{AiError, AiParams, fast_lane_points, run_points};
use crate::scene::TextureLayout;
use crate::texture::Image;
use crate::track::Centreline;

/// Road wear for the lap `road`, driven along `ai_line` (both starting at the start
/// line; on a point-to-point road, both open from its start to its end) with the AI settings `params`, painted into the road's macro image laid out
/// by `layout`, `side` pixels square.
///
/// # Errors
/// [`AiError::BadParams`] if the AI settings cannot sample the line.
pub fn road_wear(
    road: &Centreline,
    ai_line: &Centreline,
    params: &AiParams,
    layout: &TextureLayout,
    side: u32,
) -> Result<Image, AiError> {
    // Step 1: the AI points the export writes, and how hard each one loads the tyres.
    let points = if ai_line.is_open() {
        run_points(ai_line.frames(), params)?
    } else {
        fast_lane_points(ai_line, params)?
    };
    let open = road.is_open();
    let loads = point_loads(&points, params, open);
    // Step 2: the layers each point leaves, placed on the road and resampled along it.
    let layers = point_layers(&loads, params, open);
    let samples = wear_samples(road, &points, &layers);
    let profile = if open {
        WearProfile::open(&samples, road.length())
    } else {
        WearProfile::new(&samples, road.length())
    };
    // Step 3: the band painted into the lap's atlas columns.
    Ok(paint_wear(&profile, &layout.atlas, side))
}

#[cfg(test)]
mod tests;
