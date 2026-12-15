//! Moving the racing line edits onto a reversed layout. The default line is rebuilt
//! for the new direction (entry, apex and exit points belong to the way a corner is
//! driven), and the user's edits are carried over where they still mean something:
//!
//! - An added point keeps its place on the road: its distance is measured from the
//!   other end, its offset changes side, and an entry point becomes an exit (and back).
//! - A moved or removed default point is matched to the reversed line's default point
//!   of the mirrored kind nearest the same place, and moved to the same spot on the
//!   road. A point with no match within [`HANDLE_MATCH_M`] is dropped, since the new
//!   direction has no such point to move.

use super::line_edits::LineEdits;
use crate::layout::Layout;
use crate::line::{
    DEFAULT_EDGE_MARGIN_M, HandleEdit, HandleEdits, HandleKind, LineGenerator, LineHandle,
    LineInput, RacingLine, WidestArcLine,
};

/// Farthest a reversed line's default point may be from where an edited point's default
/// place lands on the reversed road and still take over its edit, metres.
pub const HANDLE_MATCH_M: f64 = 15.0;

/// The default racing line (no edits) on `layout`.
pub(super) fn default_line(layout: &Layout) -> RacingLine {
    WidestArcLine.compute(&LineInput {
        layout,
        edge_margin_m: DEFAULT_EDGE_MARGIN_M,
        edits: &HandleEdits::new(),
        added: &[],
    })
}

/// The kind of point `kind` is when the corner is driven the other way.
#[must_use]
pub fn mirrored_kind(kind: HandleKind) -> HandleKind {
    match kind {
        HandleKind::Entry => HandleKind::Exit,
        HandleKind::Exit => HandleKind::Entry,
        other => other,
    }
}

/// Centreline distance `s` measured from the other end of `layout` (the reversed
/// layout, which is as long as the old one). A circuit's start stays put, so
/// distances wrap round the lap.
fn mirrored_s(s: f64, layout: &Layout) -> f64 {
    let back = layout.length_m - s;
    if layout.closed {
        back.rem_euclid(layout.length_m)
    } else {
        back
    }
}

/// How far `to` lies after `from`, metres; on a circuit the shorter way round the lap.
fn signed_gap(from: f64, to: f64, layout: &Layout) -> f64 {
    let gap = to - from;
    if layout.closed {
        let lap = layout.length_m;
        (gap + lap / 2.0).rem_euclid(lap) - lap / 2.0
    } else {
        gap
    }
}

/// The reversed line's default point that takes over old point `old`'s edit, if any.
fn matching_handle<'a>(
    old: &LineHandle,
    reversed: &'a RacingLine,
    layout: &Layout,
) -> Option<&'a LineHandle> {
    let (kind, at) = (
        mirrored_kind(old.kind),
        mirrored_s(old.default_track_s, layout),
    );
    reversed
        .handles
        .iter()
        .filter(|h| !h.added && h.kind == kind)
        .map(|h| (h, signed_gap(h.default_track_s, at, layout).abs()))
        .filter(|&(_, gap)| gap <= HANDLE_MATCH_M)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(h, _)| h)
}

/// `edits` (made on `old`, the line before reversal) carried onto the reversed
/// `layout`, whose default line is `reversed`.
pub(super) fn reversed_line_edits(
    old: &RacingLine,
    edits: &LineEdits,
    reversed: &RacingLine,
    layout: &Layout,
) -> LineEdits {
    let mut moved = HandleEdits::new();
    for handle in old.handles.iter().filter(|h| !h.added) {
        let (Some(edit), Some(target)) = (
            edits.edits.get(&handle.id),
            matching_handle(handle, reversed, layout),
        ) else {
            continue;
        };
        // The edited spot, measured from the other end, relative to the new default point.
        let spot = mirrored_s(handle.default_track_s + edit.along_m, layout);
        let along_m = signed_gap(target.default_track_s, spot, layout);
        moved.insert(
            target.id.clone(),
            HandleEdit {
                along_m,
                offset_m: -edit.offset_m,
                removed: edit.removed,
            },
        );
    }
    let added = edits
        .added
        .iter()
        .map(|p| {
            let mut point = p.clone();
            point.track_s = mirrored_s(p.track_s, layout);
            point.offset_m = -p.offset_m;
            point.kind = p.kind.map(mirrored_kind);
            point
        })
        .collect();
    LineEdits {
        edits: moved,
        added,
    }
}

#[cfg(test)]
mod tests;
