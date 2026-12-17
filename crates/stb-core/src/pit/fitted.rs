//! A new pit lane sized to the straight it is added beside (T-154): the body runs
//! parallel to the road for as long as its boxes need, and the entry and exit sit on
//! the same straight, far enough from the body for a gentle blend.
//!
//! A "straight" here is the run of elements round the chosen one that are straights
//! or kinks gentler than [`MAX_KINK_DEG`], since real front straights (Laguna Seca's,
//! for one) are several elements with small bends between them.

mod mirror;
mod squeeze;

pub use mirror::mirrored;
use squeeze::boxes_that_fit;
pub use squeeze::squeezed;

pub(super) use super::build::MIN_BLEND_RADIUS_M;
use super::defaults::PIT_ELEMENT_ID_PREFIX;
use super::spec::{PitBoxes, PitElement, PitLaneSpec, Side, TrackPoint};
use crate::layout::{ElementSpec, Layout, Station, TrackSpec, effective_length_m, station_at};

/// Corners turning less than this are kinks in a straight a new pit lane may run
/// beside, degrees. The same line under which default kerbs leave a corner bare.
pub const MAX_KINK_DEG: f64 = crate::kerb::MIN_CORNER_DEG;
/// The tightest radius a new lane's default blends aim for, metres: gentle enough to
/// take at entry speed, and well clear of the "bends too tight" warning.
pub const BLEND_RADIUS_M: f64 = 60.0;
/// On a straight too short for that and all the boxes, the blends tighten first, down
/// to this many times the radius that warns ([`MIN_BLEND_RADIUS_M`]); then the body shortens.
pub(super) const MIN_BLEND_RADIUS_SHARE: f64 = 1.5;
/// A Hermite blend `L` long that steps `d` sideways is tightest at its ends, with
/// radius `L² / (BLEND_SHAPE · d)`.
pub(super) const BLEND_SHAPE: f64 = 6.0;
/// The shortest blend a new lane is given, metres.
const MIN_BLEND_M: f64 = 20.0;
/// A body shorter than this would not be worth fitting; the lane falls back to the
/// element-only default, metres.
const MIN_FITTED_BODY_M: f64 = 30.0;

/// True when `element` can be part of a straight: a straight, or a gentle kink.
fn straight_like(element: &ElementSpec) -> bool {
    match element {
        ElementSpec::Straight(_) => true,
        ElementSpec::Corner(c) => c.turn_deg < MAX_KINK_DEG,
    }
}

/// The straight round main element `index`, as `(from_s, to_s)` along the road. On a
/// closed circuit it may run back past the lap's start (`from_s` below 0) or on past
/// its end. A sharp corner is a straight of its own length.
#[must_use]
pub fn straight_run(track: &TrackSpec, layout: &Layout, index: usize) -> (f64, f64) {
    let n = track.elements.len().min(layout.element_starts.len());
    let start = layout.element_starts[index];
    let (mut from, mut to) = (start, start + layout.element_length_m(index));
    if !straight_like(&track.elements[index]) {
        return (from, to);
    }
    // Step 1: grow backwards, wrapping round a closed circuit, never taking an element twice.
    let (mut back, mut ahead, mut taken) = (index, index, 1);
    while taken < n {
        let prev = match back.checked_sub(1) {
            Some(i) => i,
            None if layout.closed => n - 1,
            None => break,
        };
        if !straight_like(&track.elements[prev]) {
            break;
        }
        from -= layout.element_length_m(prev);
        (back, taken) = (prev, taken + 1);
    }
    // Step 2: grow forwards the same way.
    while taken < n {
        let next = match ahead + 1 {
            i if i < n => i,
            _ if layout.closed => 0,
            _ => break,
        };
        if !straight_like(&track.elements[next]) {
            break;
        }
        to += layout.element_length_m(next);
        (ahead, taken) = (next, taken + 1);
    }
    (from, to)
}

/// How far along the road a merge sits from the body's end: its taper along the edge
/// plus a blend long enough to step across to the body with bends no tighter than `radius_m`.
fn merge_room_m(spec: &PitLaneSpec, radius_m: f64) -> f64 {
    let merge = &spec.entry;
    let body_half = spec.elements[0].spec.width_m() / 2.0;
    let step = (spec.anchor.gap_m + body_half - merge.width_m / 2.0).max(0.0);
    merge.taper_m + (BLEND_SHAPE * step * radius_m).sqrt().max(MIN_BLEND_M)
}

/// The body length the boxes need: the first box's distance at each end, and the spacing between.
fn boxes_need_m(boxes: &PitBoxes) -> f64 {
    2.0 * boxes.first_m + boxes.count.saturating_sub(1) as f64 * boxes.spacing_m
}

/// A body window `length_m` long, centred on `centre_s` but kept within `(lo, hi)`;
/// it shrinks to the whole of `(lo, hi)` when that is shorter.
fn body_window((lo, hi): (f64, f64), centre_s: f64, length_m: f64) -> (f64, f64) {
    let length = length_m.min(hi - lo);
    let from = (centre_s - length / 2.0).clamp(lo, hi - length);
    (from, from + length)
}

/// The station at road distance `s`, wrapped onto the lap on a closed circuit.
fn station_on(layout: &Layout, ids: &[String], s: f64) -> Option<Station> {
    let s = if layout.closed && layout.length_m > 0.0 {
        s.rem_euclid(layout.length_m)
    } else {
        s
    };
    station_at(s, ids, layout)
}

/// The total built length of `elements`, metres.
fn length_of(elements: &[ElementSpec]) -> f64 {
    elements.iter().map(effective_length_m).sum()
}

impl PitLaneSpec {
    /// A new pit lane on `side` of main element `index`, sized to the straight round it
    /// (see [`straight_run`]): a body beside the road for as long as the boxes need
    /// (less on a short straight), centred on the element, with the entry and exit
    /// on the same side, each far enough beyond the body for its blend
    /// ([`merge_room_m`]). A straight too short
    /// for that gets [`PitLaneSpec::beside`] on the element alone.
    #[must_use]
    pub fn fitted(
        track: &TrackSpec,
        ids: &[String],
        layout: &Layout,
        index: usize,
        side: Side,
    ) -> Self {
        let mut base = Self::beside(&ids[index], layout.element_length_m(index), side);
        // Step 1: room for the merges: gentle blends, tightened when the boxes need the length.
        let (from, to) = straight_run(track, layout, index);
        let wanted = boxes_need_m(&base.boxes);
        let mut room = ((to - from - wanted) / 2.0).clamp(
            merge_room_m(&base, MIN_BLEND_RADIUS_SHARE * MIN_BLEND_RADIUS_M),
            merge_room_m(&base, BLEND_RADIUS_M),
        );
        // Step 1b: a straight too short for that is squeezed (T-263): tapers, gap and
        // boxes shrink to the room, or the element-only default stays when nothing fits.
        if to - from - 2.0 * room < MIN_FITTED_BODY_M {
            let Some(squeezed) = squeezed(&base, to - from) else {
                return base;
            };
            (base, room) = (squeezed.spec, squeezed.room_m);
        }
        // Step 1c: more boxes than the body holds are dropped, so a fresh lane never warns of them.
        let body_m = to - from - 2.0 * room;
        base.boxes.count = base.boxes.count.min(boxes_that_fit(
            body_m,
            base.boxes.first_m,
            base.boxes.spacing_m,
        ));
        let wanted = boxes_need_m(&base.boxes);
        let room_left = (from + room, to - room);
        // Step 2: the body's centre line, a gap and half its width off the road's edge.
        let width = base.elements[0].spec.width_m();
        let centre = layout.element_starts[index] + layout.element_length_m(index) / 2.0;
        let road_half = layout.track_at(layout.element_starts[index]).half_width;
        let offset = road_half + base.anchor.gap_m + width / 2.0;
        // Step 3: lay it once, then once more lengthened by what the lane lost on the inside of bends.
        let trial = body_window(room_left, centre, wanted);
        let first = mirrored(layout, trial, side, offset, width);
        let window = body_window(room_left, centre, 2.0 * wanted - length_of(&first));
        let elements = mirrored(layout, window, side, offset, width);
        if elements.is_empty() {
            return base;
        }
        // Step 4: the places, on the lane's side; any that cannot be named keeps the default.
        let at = |s: f64, fallback: &TrackPoint| {
            station_on(layout, ids, s)
                .map_or(fallback.clone(), |station| TrackPoint { station, side })
        };
        let mut spec = base.clone();
        spec.anchor.at = at(window.0, &base.anchor.at);
        spec.entry.at = at(window.0 - room, &base.entry.at);
        spec.exit.at = at(window.1 + room, &base.exit.at);
        spec.elements = elements
            .into_iter()
            .enumerate()
            .map(|(i, spec)| PitElement {
                id: format!("{PIT_ELEMENT_ID_PREFIX}{}", i + 1),
                spec,
            })
            .collect();
        spec
    }
}

#[cfg(test)]
mod tests;
