//! Default kerb placement: one on the inside of every apex and one on the outside of
//! every corner exit (SURF-1).

use super::look::KerbLook;
use super::model::{DEFAULT_HEIGHT_M, DEFAULT_PROFILE, DEFAULT_WIDTH_M, KERB_ID_PREFIX, Kerb};
use crate::layout::{CornerFeature, Layout, station_at};
use crate::pit::Side;

/// How far past the end of a corner an exit kerb runs, metres.
pub const EXIT_RUN_M: f64 = 12.0;
/// Shortest kerb the defaults place, metres; shorter ones are left out.
pub const MIN_KERB_M: f64 = 4.0;
/// Corners turning less than this, degrees, get no default kerbs: a sliver of kerb on a
/// slight bend is noise, not a corner (U-13).
pub const MIN_CORNER_DEG: f64 = 15.0;
/// Halfway between two distances.
const HALF: f64 = 0.5;

/// A stretch of the lap, from `from` to `to` metres, on one side.
struct Stretch {
    /// Which edge.
    side: Side,
    /// Where it starts, metres (may pass the lap's ends before wrapping).
    from: f64,
    /// Where it ends, metres.
    to: f64,
}

/// The two stretches one corner gets: inside round its apex (or apexes), from halfway
/// into the turn-in to halfway out; and outside from there to [`EXIT_RUN_M`] past its end.
fn corner_stretches(corner: &CornerFeature) -> [Stretch; 2] {
    let inside = if corner.side > 0.0 {
        Side::Left
    } else {
        Side::Right
    };
    let first = corner.apex_s.first().copied().unwrap_or(corner.start_s);
    let last = corner.apex_s.last().copied().unwrap_or(corner.end_s);
    let apex_from = corner.start_s + (first - corner.start_s) * HALF;
    let apex_to = last + (corner.end_s - last) * HALF;
    [
        Stretch {
            side: inside,
            from: apex_from,
            to: apex_to,
        },
        Stretch {
            side: inside.opposite(),
            from: apex_to,
            to: corner.end_s + EXIT_RUN_M,
        },
    ]
}

/// `stretch` as a kerb with id `id` on `layout`, if it is long enough. A circuit wraps
/// distances round the lap; an open layout holds them to its ends.
fn kerb_on(stretch: &Stretch, id: String, ids: &[String], layout: &Layout) -> Option<Kerb> {
    let length = layout.length_m;
    let (from, to) = if layout.closed {
        (
            stretch.from.rem_euclid(length),
            stretch.to.rem_euclid(length),
        )
    } else {
        (
            stretch.from.clamp(0.0, length),
            stretch.to.clamp(0.0, length),
        )
    };
    // The span along the lap, going forward (through the start line on a circuit).
    let span = if layout.closed {
        (to - from).rem_euclid(length)
    } else {
        to - from
    };
    if span < MIN_KERB_M {
        return None;
    }
    Some(Kerb {
        id,
        side: stretch.side,
        start: station_at(from, ids, layout)?,
        end: station_at(to, ids, layout)?,
        width_m: DEFAULT_WIDTH_M,
        height_m: DEFAULT_HEIGHT_M,
        profile: DEFAULT_PROFILE,
        look: KerbLook::default(),
    })
}

/// Default kerbs for every corner of `layout` (whose element ids are `ids`), numbered
/// from `first_id` (`k<first_id>`, ...): an apex kerb on the inside and an exit kerb
/// on the outside of each, in driving order. Corners turning under [`MIN_CORNER_DEG`] and
/// stretches too short are left out.
#[must_use]
pub fn default_kerbs(layout: &Layout, ids: &[String], first_id: u64) -> Vec<Kerb> {
    let mut next = first_id;
    let mut kerbs = Vec::new();
    let corners = layout
        .corners
        .iter()
        .filter(|corner| corner.turn_deg >= MIN_CORNER_DEG);
    for stretch in corners.flat_map(corner_stretches) {
        if let Some(kerb) = kerb_on(&stretch, format!("{KERB_ID_PREFIX}{next}"), ids, layout) {
            kerbs.push(kerb);
            next += 1;
        }
    }
    kerbs
}

#[cfg(test)]
mod tests;
