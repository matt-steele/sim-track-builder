//! Places the line's points where the user has dragged them (LINE-3, LINE-4, LINE-5).
//!
//! Each point keeps its default place unless the user moved it, so no edits gives the
//! default line exactly (LINE-5). Points are clamped: along the track to halfway between
//! their neighbours (so they never cross), across it to the usable width (NFR-5).
//! A port of the web app's `core/line/handle-edits.ts`.

use super::contract::HandleEdits;

/// Closest two handles may come along the track, metres.
pub const MIN_HANDLE_GAP_M: f64 = 1.0;

/// A handle's place: as the generator first lays it out, then after edits.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct PlacedHandle {
    /// Handle id.
    pub id: String,
    /// Centreline distance, metres.
    pub track_s: f64,
    /// Offset from the centreline, metres.
    pub offset_m: f64,
    /// Default centreline distance, metres.
    pub default_track_s: f64,
    /// Earliest allowed distance, metres.
    pub min_track_s: f64,
    /// Latest allowed distance, metres.
    pub max_track_s: f64,
    /// True when an edit moved it.
    pub edited: bool,
}

/// Along-track range of each handle: halfway to each neighbour (less half the minimum gap), within the track.
fn along_ranges(track_s: &[f64], total_m: f64) -> Vec<(f64, f64)> {
    // Halfway points between neighbours never overlap, so handles can never swap order.
    (0..track_s.len())
        .map(|i| {
            let s = track_s[i];
            let lo = i.checked_sub(1).map_or(0.0, |p| {
                f64::midpoint(track_s[p], s) + MIN_HANDLE_GAP_M / 2.0
            });
            let hi = track_s
                .get(i + 1)
                .map_or(total_m, |&n| f64::midpoint(s, n) - MIN_HANDLE_GAP_M / 2.0);
            (lo.min(s).max(0.0), hi.max(s).min(total_m))
        })
        .collect()
}

/// Places every handle given as `(id, default distance, default offset)` in driving order:
/// unedited ones stay put, edited ones move within their clamps. `usable_at` gives the
/// usable half width at a distance; `total_m` is the track length.
pub(super) fn place_handles(
    defaults: &[(String, f64, f64)],
    edits: &HandleEdits,
    usable_at: impl Fn(f64) -> f64,
    total_m: f64,
) -> Vec<PlacedHandle> {
    // Step 1: the clamp ranges come from the default layout, so they do not shift while dragging.
    let distances: Vec<f64> = defaults.iter().map(|d| d.1).collect();
    let ranges = along_ranges(&distances, total_m);
    defaults
        .iter()
        .zip(ranges)
        .map(|((id, s, offset), (lo, hi))| {
            let base = PlacedHandle {
                id: id.clone(),
                track_s: *s,
                offset_m: *offset,
                default_track_s: *s,
                min_track_s: lo,
                max_track_s: hi,
                edited: false,
            };
            // Step 2: handles off the track's ends, and handles without an edit, keep their default place.
            let Some(edit) = edits.get(id).filter(|_| (0.0..=total_m).contains(s)) else {
                return base;
            };
            // Step 3: clamp along the track, then across it at the new distance.
            let track_s = (s + edit.along_m).max(lo).min(hi);
            let usable = usable_at(track_s);
            let offset_m = edit.offset_m.max(-usable).min(usable);
            PlacedHandle {
                track_s,
                offset_m,
                edited: true,
                ..base
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
