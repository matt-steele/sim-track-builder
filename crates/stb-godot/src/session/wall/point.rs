//! Curve points on walls in the session (T-022): where each point is on the map, picking
//! one under the pointer, adding one by clicking a wall's face, dragging one (along the
//! road and in or out from it) and removing one. A point's handle id is the wall's id,
//! the separator and `p` with the point's index (`w1/p0`). Map coordinates are metres,
//! x east and y south.

use stb_core::layout::{offset_point, station_s};
use stb_core::wall::MAX_OFFSET_M;

use super::{WALL_HANDLE_SEPARATOR, segment_distance};
use crate::session::wall_edit::DRAG_REACH_M;
use crate::session::{Session, describe_error};

/// What a curve point's handle id has after the separator, before its index.
pub const WALL_POINT_PREFIX: char = 'p';

/// Why a click that is not on the wall adds no point.
const NOT_ON_WALL: &str = "click on the wall to add a curve point";

/// The handle id of curve point `index` of wall `id`.
#[must_use]
pub fn point_handle(id: &str, index: usize) -> String {
    format!("{id}{WALL_HANDLE_SEPARATOR}{WALL_POINT_PREFIX}{index}")
}

/// The wall id and point index a handle id names, or `None` for an end handle or junk.
#[must_use]
pub fn parse_point_handle(handle: &str) -> Option<(&str, usize)> {
    let (id, tail) = handle.split_once(WALL_HANDLE_SEPARATOR)?;
    let index = tail.strip_prefix(WALL_POINT_PREFIX)?.parse().ok()?;
    Some((id, index))
}

impl Session {
    /// Where wall `id`'s curve points stand on the map (on the face the map draws), in
    /// the order saved; empty for an unknown or misfitting wall.
    #[must_use]
    pub fn wall_point_positions(&self, id: &str) -> Vec<[f32; 2]> {
        let doc = self.editor.document();
        let layout = self.editor.layout();
        let kerbs = self.editor.fitting_kerb_bands();
        let Some(wall) = doc.walls().iter().find(|w| w.id == id) else {
            return Vec::new();
        };
        wall.points
            .iter()
            .filter_map(|p| {
                // The point's place on the road, then out from its edge by its gap.
                let s = station_s(&p.station, doc.ids(), layout)?;
                let sample = layout.track_at(s);
                let out = sample.edge_m(wall.side) + p.offset_m.max(kerbs.width_at(wall.side, s));
                let (x, y) = offset_point(&sample.pose, wall.side.sign() * out);
                Some([x as f32, -y as f32])
            })
            .collect()
    }

    /// The handle id (`w1/p0`) of the curve point within `radius_m` of map position `at`.
    #[must_use]
    pub fn wall_point_handle_at(&self, at: [f64; 2], radius_m: f64) -> Option<(f64, String)> {
        let mut best: Option<(f64, String)> = None;
        for wall in self.editor.document().walls() {
            for (i, p) in self.wall_point_positions(&wall.id).into_iter().enumerate() {
                let d = segment_distance(at, p, p);
                if d <= radius_m && best.as_ref().is_none_or(|b| d < b.0) {
                    best = Some((d, point_handle(&wall.id, i)));
                }
            }
        }
        best
    }

    /// Adds a curve point to wall `id` where map position `at` lies on its face, at the
    /// gap the wall has there, so the wall does not move until the point is dragged.
    ///
    /// # Errors
    /// An unknown wall, a click off the wall, or a refused edit, as text.
    pub fn add_wall_point_at(&mut self, id: &str, at: [f64; 2]) -> Result<(), String> {
        // A wall drawn by map points takes the point wherever it is clicked.
        if self.is_free_wall(id) {
            return self.add_free_wall_point_at(id, at);
        }
        // Step 1: the wall's stretch, and the road under the click within it.
        let fit = self
            .editor
            .wall_fits()
            .into_iter()
            .find(|(w, _)| w.id == id)
            .ok_or_else(|| format!("there is no wall {id}"))?
            .1
            .map_err(describe_error)?;
        let middle = f64::midpoint(fit.span.from_s, fit.span.to_s);
        let reach = fit.span.length_m() / 2.0;
        let s = self.wall_spot(at, Some((middle, reach))).s;
        // Step 2: a click beyond the wall's ends is not on it.
        let s = if s < fit.span.from_s && self.editor.layout().closed {
            s + self.editor.layout().length_m
        } else {
            s
        };
        if s <= fit.span.from_s || s >= fit.span.to_s {
            return Err(NOT_ON_WALL.to_owned());
        }
        // Step 3: the point starts at the gap the wall already has there.
        let gap = fit.gap_at(s);
        let now = self.now();
        self.editor
            .add_wall_point(id, (s, gap), now)
            .map(|_| ())
            .map_err(describe_error)
    }

    /// Drags curve point `index` of wall `id` to map position `at`: along the road to
    /// the spot beside it, and out from the road edge as far as `at` is (held to the
    /// wall's side, and to the gap limit).
    ///
    /// # Errors
    /// An unknown wall or point, or a refused edit, as text.
    pub fn move_wall_point(&mut self, id: &str, index: usize, at: [f64; 2]) -> Result<(), String> {
        // Step 1: where the point is now, so the drag stays on its own stretch of road.
        let doc = self.editor.document();
        let station = doc
            .walls()
            .iter()
            .find(|w| w.id == id)
            .and_then(|w| w.points.get(index))
            .map(|p| p.station.clone())
            .ok_or_else(|| format!("wall {id} has no curve point {index}"))?;
        let here = station_s(&station, doc.ids(), self.editor.layout());
        // Step 2: the spot beside the road; a pointer on the road gives a zero gap.
        let spot = self.wall_spot(at, here.map(|s| (s, DRAG_REACH_M)));
        let gap = spot.gap_m.min(MAX_OFFSET_M);
        let now = self.now();
        self.editor
            .place_wall_point(id, index, (spot.s, gap), now)
            .map_err(describe_error)
    }

    /// Removes curve point `index` of wall `id` (a wall drawn by map points: point `index`).
    ///
    /// # Errors
    /// An unknown wall or point, as text.
    pub fn remove_wall_point(&mut self, id: &str, index: usize) -> Result<(), String> {
        if self.is_free_wall(id) {
            return self.remove_free_wall_point(id, index);
        }
        let now = self.now();
        self.editor
            .remove_wall_point(id, index, now)
            .map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
