//! The built pit lane: an evenly sampled path from the entry merge, through the
//! body, to the exit merge, with its boxes, limiter zone and any warnings (T-039).
//! The editor draws it, and export turns it into the pit surface, `AC_PIT_n`
//! dummies and `ai/pit_lane.ai`.

use std::fmt;

use super::crossing::Crossing;
use super::spec::PitEnd;
use crate::layout::{LayoutError, Pose};

/// Which part of the pit lane a sample lies in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PitPart {
    /// From the entry merge to the body: the taper, then the blend.
    Entry,
    /// The body built from the pit elements.
    Body,
    /// From the body to the exit merge: the blend, then the taper.
    Exit,
}

/// One evenly spaced sample of the pit lane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PitSample {
    /// Distance from the entry merge along the pit lane, metres.
    pub s: f64,
    /// Position and heading in the plan.
    pub pose: Pose,
    /// Half the lane's width, metres.
    pub half_width: f64,
    /// Which part it lies in.
    pub part: PitPart,
}

/// Something the user should fix or know about; the pit lane still builds.
#[derive(Debug, Clone, PartialEq)]
pub enum PitWarning {
    /// A blend crosses the track (T-086) without room for the ramps up to its bridge
    /// and back down between it and the stretches beside the road at the lane's ends.
    NoRoomToCross {
        /// Which blend.
        end: PitEnd,
        /// The shorter of the two stretches the ramps have, metres.
        room_m: f64,
        /// How long each ramp needs to be on level ground, metres.
        needed_m: f64,
        /// Distance round the lap to the crossing, metres.
        track_s: f64,
        /// The bridge height the room would fit, when the allowed heights reach it.
        fitting_clearance_m: Option<f64>,
    },
    /// A blend crosses the track at a very shallow angle (T-214): the bridge is long
    /// and the ramps hard to fit.
    ShallowCrossing {
        /// Which blend.
        end: PitEnd,
        /// The acute angle between the lane and the track, degrees.
        angle_deg: f64,
        /// Distance round the lap to the crossing, metres.
        track_s: f64,
    },
    /// A blend bends tighter than [`super::MIN_BLEND_RADIUS_M`].
    TightBlend {
        /// Which blend.
        end: PitEnd,
        /// Its tightest radius, metres.
        radius_m: f64,
    },
    /// A merge's edge taper was longer than the run from the merge to the pit body, so it
    /// was shortened to the run less a blend's minimum (T-243).
    TaperShortened {
        /// Which merge.
        end: PitEnd,
        /// The taper that was asked for, metres.
        asked_m: f64,
        /// The taper that was built, metres.
        used_m: f64,
    },
    /// The lane is much longer than the straight it sits beside (T-261), so it is drawn
    /// far larger than the straight and its blends run past it.
    ShortStraight {
        /// Length of the straight round the lane's element, metres.
        straight_m: f64,
        /// Length of the whole lane, metres.
        lane_m: f64,
    },
    /// Not every box fits on the body.
    BoxesDontFit {
        /// Boxes that fit.
        fit: usize,
        /// Boxes asked for.
        wanted: usize,
    },
}

/// The name of a pit end in messages.
fn end_word(end: PitEnd) -> &'static str {
    match end {
        PitEnd::Entry => "entry",
        PitEnd::Exit => "exit",
    }
}

impl PitWarning {
    /// The message for [`PitWarning::NoRoomToCross`]: where, the room against the need,
    /// and the two ways out (T-195).
    fn fmt_no_room(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::NoRoomToCross {
            end,
            room_m,
            needed_m,
            track_s,
            fitting_clearance_m,
        } = self
        else {
            return Ok(());
        };
        // Step 1: what is wrong, and where on the lap.
        write!(
            f,
            "the pit {} crosses the track about {track_s:.0} m round the lap with {room_m:.0} m \
             for a ramp that needs {needed_m:.0} m; ",
            end_word(*end)
        )?;
        // Step 2: a lower bridge where one fits, or more room.
        if let Some(height) = fitting_clearance_m {
            write!(f, "lower its Height over the track to {height:.1} m, or ")?;
        }
        write!(
            f,
            "move its merge or blend points so the lane is further from the track before it crosses"
        )
    }
}

impl fmt::Display for PitWarning {
    /// A one-line description for the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoRoomToCross { .. } => self.fmt_no_room(f),
            Self::ShallowCrossing {
                end,
                angle_deg,
                track_s,
            } => write!(
                f,
                "the pit {} crosses the track at only {angle_deg:.0} degrees about {track_s:.0} m \
                 round the lap; steer it to at least {:.0} degrees by moving its blend points to meet \
                 the track more squarely, or by raising the merge's Leave angle",
                end_word(*end),
                super::crossing::MIN_CROSSING_ANGLE_DEG
            ),
            Self::TightBlend { end, radius_m } => write!(
                f,
                "the pit {} bends as tight as {radius_m:.0} m; move its merge or blend points",
                end_word(*end)
            ),
            Self::TaperShortened {
                end,
                asked_m,
                used_m,
            } => write!(
                f,
                "the pit {} taper was shortened from {asked_m:.0} m to {used_m:.0} m: it cannot run \
                 past the pit body, so the run to the body limits it",
                end_word(*end)
            ),
            Self::ShortStraight { straight_m, lane_m } => write!(
                f,
                "the pit lane is {lane_m:.0} m long on a straight of only {straight_m:.0} m; \
                 move it to a longer straight, or shorten its body, entry and exit"
            ),
            Self::BoxesDontFit { fit, wanted } => {
                write!(
                    f,
                    "{fit} of {wanted} pit boxes fit; lengthen the pit lane or space them closer"
                )
            }
        }
    }
}

/// Why a pit lane could not be built.
#[derive(Debug, Clone, PartialEq)]
pub enum PitShapeError {
    /// A place names an element the main track does not have.
    UnknownElement(String),
    /// The body's elements could not be built.
    Body(LayoutError),
}

impl fmt::Display for PitShapeError {
    /// A one-line description for the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownElement(id) => write!(f, "the pit lane refers to a missing element {id}"),
            Self::Body(e) => write!(f, "the pit lane body: {e}"),
        }
    }
}

impl std::error::Error for PitShapeError {}

/// A pit box: where a car parks, facing along the lane (`AC_PIT_n`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PitBox {
    /// Distance along the pit lane, metres.
    pub s: f64,
    /// Where the car parks.
    pub pose: Pose,
}

/// A built pit lane.
#[derive(Debug, Clone, PartialEq)]
pub struct PitShape {
    /// Samples from the entry merge to the exit merge, about [`super::PIT_STEP_M`] apart.
    pub samples: Vec<PitSample>,
    /// Length from merge to merge, metres.
    pub length_m: f64,
    /// Where the body starts along the pit lane, metres.
    pub body_start_s: f64,
    /// Where each body element starts along the pit lane, metres.
    pub element_starts: Vec<f64>,
    /// Where the body ends along the pit lane, metres.
    pub body_end_s: f64,
    /// The entry merge's distance along the main track, metres.
    pub entry_track_s: f64,
    /// The exit merge's distance along the main track, metres.
    pub exit_track_s: f64,
    /// The boxes that fit, in order.
    pub boxes: Vec<PitBox>,
    /// Where the lane passes over the main road (T-086), in lane order.
    pub crossings: Vec<Crossing>,
    /// The speed-limited stretch along the pit lane, `(from, to)` metres.
    pub limiter: (f64, f64),
    /// Things to fix or know about.
    pub warnings: Vec<PitWarning>,
}

impl PitShape {
    /// The pit lane at distance `s` along it (clamped to its ends), blended between
    /// the two samples either side.
    #[must_use]
    pub fn sample_at(&self, s: f64) -> PitSample {
        // Samples are about even, so find the pair by search rather than by ratio.
        let s = s.clamp(0.0, self.length_m);
        let upper = self
            .samples
            .partition_point(|p| p.s < s)
            .clamp(1, self.samples.len() - 1);
        let (a, b) = (self.samples[upper - 1], self.samples[upper]);
        let span = b.s - a.s;
        let t = if span > 0.0 { (s - a.s) / span } else { 0.0 };
        let mix = |p: f64, q: f64| p + (q - p) * t;
        PitSample {
            s,
            pose: Pose {
                x: mix(a.pose.x, b.pose.x),
                y: mix(a.pose.y, b.pose.y),
                heading: a.pose.heading
                    + super::build::wrap_angle(b.pose.heading - a.pose.heading) * t,
            },
            half_width: mix(a.half_width, b.half_width),
            part: if t < 1.0 { a.part } else { b.part },
        }
    }

    /// True when export can use this pit lane: it holds at least one box, and where it
    /// crosses the track its ramps have room (T-086).
    #[must_use]
    pub fn can_export(&self) -> bool {
        !self.boxes.is_empty() && self.cramped_crossing().is_none()
    }

    /// The first crossing without room for its ramps, if any (T-086).
    #[must_use]
    pub fn cramped_crossing(&self) -> Option<PitEnd> {
        self.warnings.iter().find_map(|w| match w {
            PitWarning::NoRoomToCross { end, .. } => Some(*end),
            _ => None,
        })
    }
}

#[cfg(test)]
mod tests;
