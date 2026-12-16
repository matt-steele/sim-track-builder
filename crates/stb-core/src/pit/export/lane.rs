//! The pit lane's road surface (T-039, T-144): its centreline in world space, each
//! sample fitted to the ground across its whole width. Where the lane merges with the
//! track it lies partly on the main road, so it takes the road's own shape there
//! (its crown or camber, and its edge) and grows its own cross-section back as it
//! draws clear of the road; the two then meet with no step for a wheel to catch on.

mod fit;

use fit::{Fit, fit};

use super::{Ground, PIT_LIFT_M, frames_through, world};
use crate::math::Vec3;
use crate::pit::build::PIT_STEP_M;
use crate::pit::shape::PitShape;
use crate::surface::CrossProfile;
use crate::track::{Centreline, CentrelineError, Frame};

/// How far clear of the main road a lane must be to carry its whole cross-section,
/// metres; closer in it carries a share in proportion, so the ground between the two
/// edges never has to climb more than the profile over this distance.
pub const PROFILE_CLEARANCE_M: f64 = 3.0;

/// `frame` raised so the lower of its two edges sits on its banking (the ground plus
/// [`PIT_LIFT_M`]): a crowned lane then rises to a crest in the middle and meets the
/// ground at its edges, instead of sinking under the grass and leaving a step.
fn raised_to_edges(mut frame: Frame) -> Frame {
    // How far each edge's profile falls below the banked line through the centre.
    let below_bank =
        |lateral: f64| frame.position.y + frame.cross_slope * lateral - frame.point_at(lateral).y;
    let drop = below_bank(frame.half_width_left).max(below_bank(-frame.half_width_right));
    frame.position.y += drop;
    frame
}

/// How much of the lane's own cross-section a sample on the ground `fit` carries,
/// 0 to 1: none where it touches the main road, all of it [`PROFILE_CLEARANCE_M`] clear.
fn profile_share(fit: &Fit) -> f64 {
    // In proportion to the clearance, up to the whole profile.
    (fit.clearance_m / PROFILE_CLEARANCE_M).min(1.0)
}

/// The lane's cross-section on the ground `fit`: the ground's own shape, plus `share`
/// of the lane's profile `own`.
fn surface_profile(fit: &Fit, own: &CrossProfile, share: f64) -> CrossProfile {
    // Column by column, the ground's shape plus the scaled profile.
    let scaled = CrossProfile::FLAT.lerp(own, share);
    let (ground, lane) = (fit.shape.columns(), scaled.columns());
    CrossProfile::from_columns(std::array::from_fn(|j| ground[j] + lane[j]))
}

/// The lane's centreline in world space, fitted to the ground with cross-section
/// `profile` on top away from the main road.
///
/// # Errors
/// [`CentrelineError`] if the lane's samples do not make a centreline.
pub(super) fn lane_line(
    shape: &PitShape,
    ground: Ground,
    profile: CrossProfile,
) -> Result<Centreline, CentrelineError> {
    // Level frames through the samples give each one its side, to fit the ground across.
    let level: Vec<Vec3> = shape
        .samples
        .iter()
        .map(|p| world((p.pose.x, p.pose.y), ground, PIT_LIFT_M))
        .collect();
    let halves: Vec<f64> = shape.samples.iter().map(|p| p.half_width).collect();
    let fits: Vec<Fit> = frames_through(&level, &halves)
        .iter()
        .map(|f| fit(f, ground))
        .collect();
    // Each centre moves to its fitted height, so the lane climbs with its edges.
    let points: Vec<Vec3> = level
        .iter()
        .zip(&fits)
        .map(|(p, f)| Vec3::new(p.x, f.height + PIT_LIFT_M, p.z))
        .collect();
    // Each frame carries its banking and cross-section, then rests its edges on the ground.
    let frames: Vec<Frame> = frames_through(&points, &halves)
        .into_iter()
        .zip(&fits)
        .map(|(f, fit)| {
            let section = surface_profile(fit, &profile, profile_share(fit));
            raised_to_edges(f.with_cross_slope(fit.slope).with_profile(section))
        })
        .collect();
    // A centreline's distances stay below its length, so the open lane ends a step past its last sample.
    let length = frames.last().map_or(0.0, |f| f.distance) + PIT_STEP_M;
    Centreline::new(frames, length)
}

#[cfg(test)]
mod test_ground;
#[cfg(test)]
mod tests;
