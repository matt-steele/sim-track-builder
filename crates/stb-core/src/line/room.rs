//! Where a racing line point may be dragged (LINE-3, NFR-5): along the track between its
//! neighbours. A port of the along-track part of the web app's `ui/point-move.ts`; the
//! generator clamps the offset across the track itself.

use super::contract::{HandleKind, LineHandle, RacingLine};

/// Gap an added point keeps from the points either side of it, metres.
pub const NEIGHBOUR_GAP_M: f64 = 0.5;

/// The kinds of point the user can add, by the names the UI uses (LINE-3).
pub const ADDABLE_KINDS: [HandleKind; 3] = [HandleKind::Entry, HandleKind::Apex, HandleKind::Exit];

impl HandleKind {
    /// The addable kind with UI name `name`, if any.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        ADDABLE_KINDS.into_iter().find(|k| k.name() == name)
    }
}

/// The stretch `(from_s, to_s)`, metres, a point may be dragged along on a track `total_m` long.
///
/// The line's own points keep the fixed range the generator gives them; an added point may go
/// up to its neighbours, less a small gap.
#[must_use]
pub fn point_room(line: &RacingLine, handle: &LineHandle, total_m: f64) -> (f64, f64) {
    // Step 1: the line's own points use the generator's range.
    if !handle.added {
        return (handle.min_track_s, handle.max_track_s);
    }
    // Step 2: an added point runs up to the nearest point either side.
    let others = line
        .handles
        .iter()
        .filter(|h| h.id != handle.id)
        .map(|h| h.track_s);
    let from = others
        .clone()
        .filter(|&s| s < handle.track_s)
        .map(|s| s + NEIGHBOUR_GAP_M)
        .fold(0.0, f64::max);
    let to = others
        .filter(|&s| s > handle.track_s)
        .map(|s| s - NEIGHBOUR_GAP_M)
        .fold(total_m, f64::min);
    (from, to)
}

#[cfg(test)]
mod tests;
