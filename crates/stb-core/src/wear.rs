//! Road wear along the racing line (T-175, T-204): rubber laid down where the AI
//! line corners, brakes and accelerates hard, painted into the road's macro image.
//!
//! Matt's rules: the rubber sits over the AI line the export writes (`fast_lane.ai`),
//! as three layers of statistical spread, not a band. A layer wears only where the
//! line's g passes its threshold ([`layers`]): cornering and braking above 0.7 g,
//! on-throttle above 0.4 g. Each is a bell across the road centred on the line, the
//! tighter the faster the point, with braking also trailing off towards the inside of
//! the corner, and braking and throttle zones start and end gradually ([`zones`]). A
//! few rare faint marks, seeded so export and preview match, stand in for lock-ups and
//! a slide ([`marks`]), and pavement seams run across the road, and the
//! pit lane, at even intervals ([`seams`]). [`load`] takes each AI point's g, [`track`] places the points
//! on the road, and [`paint`] sums the layers into the
//! [`RoadAtlas`](crate::mesh::RoadAtlas) columns the road's UVs read.

mod layers;
mod load;
mod marks;
mod paint;
mod seams;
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
pub use marks::{
    HEAVY_BRAKING_G, LOCKUP_ALPHA, LOCKUP_BACK_M, LOCKUP_LENGTH_M, LOCKUP_MARKS, MARK_SEED, Mark,
    MarkSpan, SLIDE_AT, rare_marks,
};
pub use paint::{DARKEST, MACRO_SCALE, MAX_MACRO_SIDE, PitRun, macro_side, paint_wear};
pub use seams::{
    SEAM_DARKNESS, SEAM_HALF_WIDTH_M, SEAM_JITTER_SHARE, SEAM_SEED, SEAM_SPACING_M, SeamPlan,
};
pub use track::{LOOKAHEAD_M, PROFILE_STEP_M, WearProfile, WearSample, wear_samples};
pub use zones::{ZONE_STRETCH, zone_envelope};

use crate::acdata::{AiError, AiParams, fast_lane_points, run_points};
use crate::scene::TextureLayout;
use crate::texture::Image;
use crate::track::Centreline;

/// What the wear includes beyond the layers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WearSettings {
    /// Whether the few rare one-off marks (lock-up streaks and a slide) are drawn.
    pub rare_marks: bool,
}

impl Default for WearSettings {
    /// Rare marks on.
    fn default() -> Self {
        Self { rare_marks: true }
    }
}

/// Road wear for the lap `road`, driven along `ai_line` (both starting at the start
/// line; on a point-to-point road, both open from its start to its end) with the AI
/// settings `params`, painted into the road's macro image laid out by `layout`,
/// `side` pixels square, with the default [`WearSettings`].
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
    road_wear_with(
        road,
        ai_line,
        params,
        &WearSettings::default(),
        layout,
        side,
    )
}

/// [`road_wear`] with its `settings`.
///
/// # Errors
/// [`AiError::BadParams`] if the AI settings cannot sample the line.
pub fn road_wear_with(
    road: &Centreline,
    ai_line: &Centreline,
    params: &AiParams,
    settings: &WearSettings,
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
    let mut profile = if open {
        WearProfile::open(&samples, road.length())
    } else {
        WearProfile::new(&samples, road.length())
    };
    // Step 3: the rare marks, if wanted, over the layers.
    if settings.rare_marks {
        profile.marks = rare_marks(&samples, &loads, road.length(), open);
    }
    // Step 4: seams that wrap at the lap's length (an open road's do not), and the
    // pit lane's run if there is one.
    let seams = if open {
        SeamPlan::open()
    } else {
        SeamPlan::closed(road.length())
    };
    let pit = (layout.pit_m > 0.0).then_some(PitRun {
        offset_m: layout.pit_offset_m,
        length_m: layout.pit_m,
    });
    // Step 5: everything painted into the atlas columns.
    Ok(paint_wear(&profile, &layout.atlas, side, &seams, pit))
}

#[cfg(test)]
mod tests;
