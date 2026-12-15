//! Placing a layout on the map: where a new first element must start so the rest
//! stays put (PREF-6), turning the layout about a fixed point (TRK-18), the width a
//! following element inherits (TRK-8), and how far a layout's ends are from meeting (TRK-12).

use super::build::{LOOP_DISTANCE_M, LOOP_HEADING_DEG, Layout};
use super::shapes::width_multiplier;
use super::spec::{ElementSpec, Pose};
use super::table::{build_table, clamp_width};

/// `u` at a corner's exit, where its width profile has fully eased in.
const EXIT_U: f64 = 1.0;

/// Rotates a pose about the origin by `angle` radians counter-clockwise; the heading turns too.
#[must_use]
pub fn rotate_pose(pose: Pose, angle: f64) -> Pose {
    let (sin, cos) = angle.sin_cos();
    Pose {
        x: pose.x * cos - pose.y * sin,
        y: pose.x * sin + pose.y * cos,
        heading: pose.heading + angle,
    }
}

/// Width at an element's exit, metres, inside the width limits (TRK-8).
/// A new element added after this one starts at this width.
#[must_use]
pub fn exit_width_m(element: &ElementSpec) -> f64 {
    // Only corners change width along their length.
    let multiplier = match element {
        ElementSpec::Corner(c) => width_multiplier(c.width_change, EXIT_U),
        ElementSpec::Straight(_) => 1.0,
    };
    clamp_width(element.width_m() * multiplier)
}

/// The start pose `element` needs so that it ends exactly at `end` (PREF-6).
#[must_use]
pub fn start_before(element: &ElementSpec, end: Pose) -> Pose {
    // Build the element from the origin to see how far it moves and turns.
    let moved = build_table(element, Pose::default()).end();
    // The start heading is the end heading less the turn; step back along the rotated offset.
    let heading = end.heading - moved.heading;
    let offset = rotate_pose(moved, heading);
    Pose {
        x: end.x - offset.x,
        y: end.y - offset.y,
        heading,
    }
}

/// The unrotated start pose that turns a layout from rotation `from` to `to` about
/// world point `pivot` without moving it (TRK-18). Pair it with rotation `to`.
#[must_use]
pub fn start_for_rotation(start: Pose, from: f64, to: f64, pivot: (f64, f64)) -> Pose {
    // Where the pivot sits in the unrotated layout now, and where it must sit after.
    let at = Pose {
        x: pivot.0,
        y: pivot.1,
        heading: 0.0,
    };
    let (before, after) = (rotate_pose(at, -from), rotate_pose(at, -to));
    // Slide the unrotated layout by the difference.
    Pose {
        x: start.x + after.x - before.x,
        y: start.y + after.y - before.y,
        heading: start.heading,
    }
}

/// How far a layout's end is from its start.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoopGap {
    /// Straight-line distance between the ends, metres.
    pub distance_m: f64,
    /// Start heading minus end heading, wrapped to -π..π, radians.
    pub heading_rad: f64,
}

impl LoopGap {
    /// True when the ends are close enough to close the loop (TRK-12).
    #[must_use]
    pub fn can_close(&self) -> bool {
        self.distance_m <= LOOP_DISTANCE_M
            && self.heading_rad.abs() <= LOOP_HEADING_DEG.to_radians()
    }
}

impl Layout {
    /// The gap between the layout's last sample and its first. Zero for a closed layout.
    #[must_use]
    pub fn loop_gap(&self) -> LoopGap {
        let (first, last) = (
            self.samples[0].pose,
            self.samples[self.samples.len() - 1].pose,
        );
        let turn = first.heading - last.heading;
        LoopGap {
            distance_m: (first.x - last.x).hypot(first.y - last.y),
            heading_rad: turn.sin().atan2(turn.cos()),
        }
    }
}

#[cfg(test)]
mod tests;
