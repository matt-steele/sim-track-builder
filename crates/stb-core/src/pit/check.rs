//! Checks that a pit lane can be built: ids unique and known, every number finite
//! and in range. Shape problems (a blend too tight, a crossing) need the geometry
//! and are found when the pit lane is built.

use std::collections::BTreeSet;
use std::fmt;
use std::ops::RangeInclusive;

use super::box_layout::{ACTIVE_COLUMNS, MIN_BOX_GAP_M};
use super::bridge::{
    ABUTMENT_RANGE_M, Bridge, DECK_THICKNESS_RANGE_M, PARAPET_HEIGHT_RANGE_M, PIER_SPACING_RANGE_M,
    PIER_WIDTH_RANGE_M,
};
use super::markings::{
    BOX_LENGTH_RANGE_M, BOX_WIDTH_RANGE_M, LINE_WIDTH_RANGE_M, MARKING_LANE_RANGE_M, PitMarkings,
};
use super::spec::{Merge, PitLaneSpec, TrackPoint};
use crate::layout::{MAX_WIDTH_M, MIN_WIDTH_M};
use crate::scene::MAX_SLOTS;

/// Most elements a pit lane body may have.
pub const MAX_PIT_ELEMENTS: usize = 50;
/// Allowed fraction along a main-track element.
pub const FRACTION_RANGE: RangeInclusive<f64> = 0.0..=1.0;
/// Allowed gap between the main track and the body, metres.
pub const GAP_RANGE_M: RangeInclusive<f64> = 0.0..=500.0;
/// Allowed turn of the body's first element from the track heading, degrees. A full
/// half turn either way, so a body that doubles back (a U-shaped lane) can be driven
/// in reverse, when its far end becomes the start (slice I).
pub const HEADING_RANGE_DEG: RangeInclusive<f64> = -180.0..=180.0;
/// Longest taper or flare a merge may have, metres: a long, gentle entry or exit can
/// run for a kilometre or two of straight (T-224).
pub const MAX_MERGE_TAPER_M: f64 = 2000.0;
/// Allowed merge taper, metres.
pub const TAPER_RANGE_M: RangeInclusive<f64> = 0.0..=MAX_MERGE_TAPER_M;
/// Allowed taper into the pit area, metres. Zero would be a step in the road's width.
pub const AREA_TAPER_RANGE_M: RangeInclusive<f64> = 1.0..=MAX_MERGE_TAPER_M;
/// Allowed angle at which the road leaves the track edge, degrees.
pub const LEAVE_RANGE_DEG: RangeInclusive<f64> = 0.0..=30.0;
/// Allowed offset of the road's join with the pit area from the area's centre, metres.
pub const AREA_OFFSET_RANGE_M: RangeInclusive<f64> = -50.0..=50.0;
/// Least room between a pit lane and a road above or below it, metres: what the
/// validator's crossover check (`stb-validate` road-shape) asks for.
pub const MIN_CROSSOVER_CLEARANCE_M: f64 = 4.5;
/// Margin a crossing's clearance keeps over [`MIN_CROSSOVER_CLEARANCE_M`], metres, for
/// road surface between the lane's sampled columns that stands a little higher.
pub const CLEARANCE_MARGIN_M: f64 = 0.5;
/// Allowed clearance of a crossing over the track, metres (T-086): from the validator's
/// minimum plus a margin, to a tall bridge.
pub const CLEARANCE_RANGE_M: RangeInclusive<f64> =
    MIN_CROSSOVER_CLEARANCE_M + CLEARANCE_MARGIN_M..=20.0;
/// Step of the editor's crossing-height slider, metres: a height offered to the user
/// is a multiple of it so the slider can be set to exactly that value (T-195).
pub const CLEARANCE_STEP_M: f64 = 0.5;
/// Allowed merge flare, metres.
pub const FLARE_RANGE_M: RangeInclusive<f64> = 0.0..=MAX_MERGE_TAPER_M;
/// Allowed place of a blend point along its blend; the ends belong to the merge and the body.
pub const ALONG_RANGE: RangeInclusive<f64> = 0.01..=0.99;
/// Allowed sideways shift of a blend point, metres.
pub const BLEND_OFFSET_RANGE_M: RangeInclusive<f64> = -200.0..=200.0;
/// Allowed pit speed limit, km/h.
pub const SPEED_RANGE_KMH: RangeInclusive<f64> = 10.0..=200.0;
/// Allowed limiter start and end shifts, metres.
pub const LIMITER_RANGE_M: RangeInclusive<f64> = -1000.0..=1000.0;
/// Allowed distance to the first box, metres.
pub const FIRST_BOX_RANGE_M: RangeInclusive<f64> = 0.0..=5000.0;
/// Allowed spacing between boxes, metres.
pub const BOX_SPACING_RANGE_M: RangeInclusive<f64> = 4.0..=50.0;
/// Fewest pit boxes; AC needs at least `AC_PIT_0`.
pub const MIN_BOXES: usize = 1;

/// Why a pit lane cannot be built.
#[derive(Debug, Clone, PartialEq)]
pub enum PitError {
    /// The row spacing leaves no gap between a box and the next row's.
    BoxesOverlap {
        /// Front-to-front spacing of rows, metres.
        spacing_m: f64,
        /// Length of a box, metres.
        length_m: f64,
    },
    /// The body has no elements.
    NoBody,
    /// The body has more than [`MAX_PIT_ELEMENTS`].
    TooManyElements,
    /// Two body elements or two points of one blend share this id.
    DuplicateId(String),
    /// No main-track element has this id.
    UnknownElement(String),
    /// A value is not a number in its allowed range.
    OutOfRange {
        /// What the value is, in the UI's words.
        what: &'static str,
        /// The value given.
        value: f64,
        /// Smallest allowed.
        min: f64,
        /// Largest allowed.
        max: f64,
    },
}

impl fmt::Display for PitError {
    /// A one-line description for the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BoxesOverlap {
                spacing_m,
                length_m,
            } => write!(
                f,
                "the pit boxes would overlap: a {length_m} m box needs at least {} m between fronts (row spacing), not {spacing_m} m",
                length_m + MIN_BOX_GAP_M
            ),
            Self::NoBody => write!(f, "a pit lane needs at least one element"),
            Self::TooManyElements => {
                write!(f, "a pit lane can have at most {MAX_PIT_ELEMENTS} elements")
            }
            Self::DuplicateId(id) => write!(f, "the id {id} is used twice in the pit lane"),
            Self::UnknownElement(id) => write!(f, "the pit lane refers to a missing element {id}"),
            Self::OutOfRange {
                what,
                value,
                min,
                max,
            } => write!(f, "{what} must be {min} to {max}, not {value}"),
        }
    }
}

impl std::error::Error for PitError {}

/// Checks that `value` is in `range`; NaN never is.
fn in_range(what: &'static str, value: f64, range: &RangeInclusive<f64>) -> Result<(), PitError> {
    if range.contains(&value) {
        Ok(())
    } else {
        Err(PitError::OutOfRange {
            what,
            value,
            min: *range.start(),
            max: *range.end(),
        })
    }
}

/// Checks that every id is used once.
fn unique<'a>(ids: impl IntoIterator<Item = &'a String>) -> Result<(), PitError> {
    let mut seen = BTreeSet::new();
    for id in ids {
        if !seen.insert(id) {
            return Err(PitError::DuplicateId(id.clone()));
        }
    }
    Ok(())
}

/// Checks a place on the main track: a known element and a fraction along it.
fn check_point(point: &TrackPoint, main_ids: &[String]) -> Result<(), PitError> {
    if !main_ids.contains(&point.station.element) {
        return Err(PitError::UnknownElement(point.station.element.clone()));
    }
    in_range(
        "the place along the element",
        point.station.fraction,
        &FRACTION_RANGE,
    )
}

/// Checks the sizes of a crossing's bridge.
fn check_bridge(b: &Bridge) -> Result<(), PitError> {
    in_range(
        "the deck thickness",
        b.deck_thickness_m,
        &DECK_THICKNESS_RANGE_M,
    )?;
    in_range(
        "the parapet height",
        b.parapet_height_m,
        &PARAPET_HEIGHT_RANGE_M,
    )?;
    in_range("the abutment thickness", b.abutment_m, &ABUTMENT_RANGE_M)?;
    in_range("the pier spacing", b.pier_spacing_m, &PIER_SPACING_RANGE_M)?;
    in_range("the pier width", b.pier_width_m, &PIER_WIDTH_RANGE_M)
}

/// Checks one merge and its blend points.
fn check_merge(merge: &Merge, main_ids: &[String]) -> Result<(), PitError> {
    check_point(&merge.at, main_ids)?;
    in_range("the merge taper", merge.taper_m, &TAPER_RANGE_M)?;
    in_range("the merge flare", merge.flare_m, &FLARE_RANGE_M)?;
    in_range(
        "the merge width",
        merge.width_m,
        &(MIN_WIDTH_M..=MAX_WIDTH_M),
    )?;
    in_range(
        "the taper into the pit area",
        merge.area_taper_m,
        &AREA_TAPER_RANGE_M,
    )?;
    in_range("the leave angle", merge.leave_deg, &LEAVE_RANGE_DEG)?;
    in_range(
        "the road's offset in the pit area",
        merge.area_offset_m,
        &AREA_OFFSET_RANGE_M,
    )?;
    in_range(
        "the clearance over the track",
        merge.clearance_m,
        &CLEARANCE_RANGE_M,
    )?;
    check_bridge(&merge.bridge)?;
    unique(merge.points.iter().map(|p| &p.id))?;
    for point in &merge.points {
        in_range("a blend point's place", point.along, &ALONG_RANGE)?;
        in_range(
            "a blend point's offset",
            point.offset_m,
            &BLEND_OFFSET_RANGE_M,
        )?;
    }
    Ok(())
}

/// Checks the painted markings' sizes.
fn check_markings(m: &PitMarkings) -> Result<(), PitError> {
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

impl PitLaneSpec {
    /// Checks the pit lane against the main track's element ids.
    ///
    /// # Errors
    /// The first [`PitError`] found.
    pub fn check(&self, main_ids: &[String]) -> Result<(), PitError> {
        // The body: present, not too long, unique ids, widths the layout accepts.
        if self.elements.is_empty() {
            return Err(PitError::NoBody);
        }
        if self.elements.len() > MAX_PIT_ELEMENTS {
            return Err(PitError::TooManyElements);
        }
        unique(self.elements.iter().map(|e| &e.id))?;
        let widths = MIN_WIDTH_M..=MAX_WIDTH_M;
        for element in &self.elements {
            in_range("the pit lane width", element.spec.width_m(), &widths)?;
        }
        // Where the body starts, then both merges.
        check_point(&self.anchor.at, main_ids)?;
        in_range("the gap to the track", self.anchor.gap_m, &GAP_RANGE_M)?;
        in_range(
            "the body's turn",
            self.anchor.heading_deg,
            &HEADING_RANGE_DEG,
        )?;
        check_merge(&self.entry, main_ids)?;
        check_merge(&self.exit, main_ids)?;
        check_markings(&self.markings)?;
        self.check_boxes_and_limiter()
    }

    /// Checks the pit boxes and the speed limit zone.
    fn check_boxes_and_limiter(&self) -> Result<(), PitError> {
        let count = self.boxes.count as f64;
        in_range(
            "the number of pit box columns",
            self.boxes.columns as f64,
            &(1.0..=ACTIVE_COLUMNS as f64),
        )?;
        in_range(
            "the number of pit boxes",
            count,
            &(MIN_BOXES as f64..=MAX_SLOTS as f64),
        )?;
        in_range(
            "the first box's place",
            self.boxes.first_m,
            &FIRST_BOX_RANGE_M,
        )?;
        in_range(
            "the row spacing",
            self.boxes.spacing_m,
            &BOX_SPACING_RANGE_M,
        )?;
        // A box and the next row's must not touch (the box length is checked in range).
        let length_m = self.markings.box_length_m;
        if self.boxes.spacing_m < length_m + MIN_BOX_GAP_M {
            return Err(PitError::BoxesOverlap {
                spacing_m: self.boxes.spacing_m,
                length_m,
            });
        }
        in_range(
            "the pit speed limit",
            self.limiter.speed_kmh,
            &SPEED_RANGE_KMH,
        )?;
        in_range("the limiter start", self.limiter.start_m, &LIMITER_RANGE_M)?;
        in_range("the limiter end", self.limiter.end_m, &LIMITER_RANGE_M)
    }
}

#[cfg(test)]
mod column_tests;
#[cfg(test)]
mod tests;
