//! Road wear along the racing line (T-175): rubber laid down where the AI drives,
//! darker where it brakes and corners hardest, painted into the road's macro image.
//!
//! Matt's rules: the band sits over the AI line the export writes (`fast_lane.ai`),
//! not the road's centre, and it is not uniform. Each AI point's load is its combined
//! g (lateral and braking, see [`load`]) against the most the line allows, smoothed
//! over a few tens of metres; the band darkens with it and widens a little under
//! braking. [`track`] places the points on the road, and [`paint`] draws the band
//! into the [`RoadAtlas`](crate::mesh::RoadAtlas) columns the road's UVs read.

mod load;
mod paint;
mod track;

pub use load::{PointLoad, point_loads, smoothed, smoothed_open};
pub use paint::{DARKEST, MACRO_SCALE, MAX_MACRO_SIDE, macro_side, paint_wear};
pub use track::{
    BAND_HALF_WIDTH_M, BASE_STRENGTH, BRAKING_WIDEN_M, LOOKAHEAD_M, PROFILE_STEP_M,
    SMOOTH_WINDOW_M, WearProfile, WearSample, wear_samples,
};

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
    let loads = point_loads(&points, params);
    // Step 2: the points placed on the road, then smoothed and resampled along it.
    let samples = wear_samples(road, &points, &loads, params.spacing_m);
    let profile = if road.is_open() {
        WearProfile::open(&samples, road.length())
    } else {
        WearProfile::new(&samples, road.length())
    };
    // Step 3: the band painted into the lap's atlas columns.
    Ok(paint_wear(&profile, &layout.atlas, side))
}

#[cfg(test)]
mod tests;
