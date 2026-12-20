//! The pit lane's painted markings (T-136): a line between the hot pit lane (the fast
//! lane next to the track) and the secondary lane (the working lane beside it), and an
//! outline for each pit box. Every size is adjustable; a size of zero leaves that
//! marking out, and a line width of zero leaves all of them out (the default for files
//! saved before markings existed, so they export exactly as before).

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

/// Width of a new lane's painted lines, metres.
pub const DEFAULT_LINE_WIDTH_M: f64 = 0.15;
/// Width of a new lane's hot pit lane, metres, measured from the lane's edge on the track side.
pub const DEFAULT_HOT_LANE_M: f64 = 4.0;
/// Width of a new lane's secondary lane, metres, next to the hot pit lane.
pub const DEFAULT_SECONDARY_LANE_M: f64 = 3.0;
/// Length of a new pit box's painted outline along the lane, metres.
pub const DEFAULT_BOX_LENGTH_M: f64 = 6.0;
/// Width of a new pit box's painted outline across the lane, metres.
pub const DEFAULT_BOX_WIDTH_M: f64 = 3.5;

/// Allowed painted line width, metres; zero turns every marking off.
pub const LINE_WIDTH_RANGE_M: RangeInclusive<f64> = 0.0..=0.5;
/// Allowed width of the hot pit and secondary lanes, metres; zero leaves that line out.
pub const MARKING_LANE_RANGE_M: RangeInclusive<f64> = 0.0..=30.0;
/// Allowed length of a pit box along the lane, metres. The box is drawn at this size and
/// the layout checks keep boxes from overlapping (T-280).
pub const BOX_LENGTH_RANGE_M: RangeInclusive<f64> = 3.0..=15.0;
/// Allowed width of a pit box across the lane, metres.
pub const BOX_WIDTH_RANGE_M: RangeInclusive<f64> = 2.0..=8.0;

/// The painted markings of a pit lane.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PitMarkings {
    /// Width of every painted line, metres. Zero: no markings.
    pub line_width_m: f64,
    /// Width of the hot pit lane, from the lane's edge on the track side, metres. The
    /// yellow line goes where it ends. Zero: no line.
    pub hot_lane_m: f64,
    /// Width of the secondary lane next to the hot pit lane, metres. The white line goes
    /// where it ends. Zero: no line.
    pub secondary_lane_m: f64,
    /// Length of each pit box along the lane, metres: its outline, and the size the
    /// overlap check uses.
    pub box_length_m: f64,
    /// Width of each pit box across the lane, metres.
    pub box_width_m: f64,
}

impl Default for PitMarkings {
    /// No markings: what a file saved before markings existed holds.
    fn default() -> Self {
        Self {
            line_width_m: 0.0,
            hot_lane_m: DEFAULT_HOT_LANE_M,
            secondary_lane_m: DEFAULT_SECONDARY_LANE_M,
            box_length_m: DEFAULT_BOX_LENGTH_M,
            box_width_m: DEFAULT_BOX_WIDTH_M,
        }
    }
}

impl PitMarkings {
    /// The markings a new pit lane starts with: both lane lines and a box outline.
    #[must_use]
    pub fn standard() -> Self {
        Self {
            line_width_m: DEFAULT_LINE_WIDTH_M,
            ..Self::default()
        }
    }

    /// True when anything is painted at all.
    #[must_use]
    pub fn is_painted(&self) -> bool {
        self.line_width_m > 0.0
    }

    /// True when each pit box gets an outline.
    #[must_use]
    pub fn has_box_outlines(&self) -> bool {
        self.is_painted() && self.box_length_m > 0.0 && self.box_width_m > 0.0
    }
}

#[cfg(test)]
mod tests;

use super::check::{PitError, in_range};

impl PitMarkings {
    /// Checks the painted markings' sizes.
    pub(super) fn check(&self) -> Result<(), PitError> {
        let m = self;
        in_range(
            "the marking line width",
            m.line_width_m,
            &LINE_WIDTH_RANGE_M,
        )?;
        in_range(
            "the hot pit lane width",
            m.hot_lane_m,
            &MARKING_LANE_RANGE_M,
        )?;
        in_range(
            "the secondary lane width",
            m.secondary_lane_m,
            &MARKING_LANE_RANGE_M,
        )?;
        in_range("the pit box length", m.box_length_m, &BOX_LENGTH_RANGE_M)?;
        in_range("the pit box width", m.box_width_m, &BOX_WIDTH_RANGE_M)
    }
}
