//! Walls drawn by map points in the session (T-278). They join the road walls in
//! [`Session::walls`] (a [`WallView`] with `free` set), so the map, the Walls card and
//! the inspector treat both alike, and every wall edit that names an id is passed here
//! when the id is a map wall's. Map coordinates are metres with x east and y south,
//! which are world `x`, `z`, so a point needs no conversion.
//!
//! A map wall's handles are `f1/start` and `f1/end` for its two ends and `f1/p2` for
//! the point numbered 2, so a drag, a right-click removal and the picking radius work as
//! for a road wall's curve points.

use stb_core::wall::{FreeWall, MapPoint};

use super::point::{parse_point_handle, point_handle};
use super::{WALL_END, WALL_HANDLE_SEPARATOR, WALL_START, WallView, kind_named, segment_distance};
use crate::session::{Session, describe_error};

/// Why a map wall has no side to change.
const NO_SIDE: &str = "a wall drawn on the map is not beside the road, so it has no side";

/// A map point as the session takes it.
fn point_at(at: [f64; 2]) -> MapPoint {
    MapPoint::new(at[0], at[1])
}

/// A wall as the map shows it, numbered `number` among all walls.
fn view(number: usize, wall: &FreeWall) -> WallView {
    let points: Vec<[f32; 2]> = wall
        .points
        .iter()
        .map(|p| [p.x as f32, p.z as f32])
        .collect();
    // The ends have their own handles, so the curve points are the ones between.
    let curve_points = points[1..points.len() - 1].to_vec();
    WallView {
        id: wall.id.clone(),
        number,
        kind: wall.kind.name(),
        label: wall.kind.label(),
        side: "",
        offset_m: 0.0,
        height_m: wall.height_m,
        thickness_m: wall.kind.thickness_m(),
        layers: 0,
        ad: false,
        length_m: wall.length_m(),
        curve_points,
        points,
        error: String::new(),
        free: true,
    }
}

impl Session {
    /// The walls drawn by map points as views, numbered after `road_walls` road ones.
    pub(in crate::session) fn free_wall_views(&self, road_walls: usize) -> Vec<WallView> {
        self.editor
            .free_walls()
            .iter()
            .enumerate()
            .map(|(i, w)| view(road_walls + i + 1, w))
            .collect()
    }

    /// Whether `id` names a wall drawn by map points.
    pub(in crate::session) fn is_free_wall(&self, id: &str) -> bool {
        self.editor.free_walls().iter().any(|w| w.id == id)
    }

    /// The handle (`f1/start`, `f1/p2`) of the map wall point within `radius_m` of `at`,
    /// with its distance, the nearest if several are.
    pub(in crate::session) fn free_wall_handle_at(
        &self,
        at: [f64; 2],
        radius_m: f64,
    ) -> Option<(f64, String)> {
        let mut best: Option<(f64, String)> = None;
        for wall in self.editor.free_walls() {
            let last = wall.points.len() - 1;
            for (i, p) in wall.points.iter().enumerate() {
                let d = segment_distance(at, [p.x as f32, p.z as f32], [p.x as f32, p.z as f32]);
                if d <= radius_m && best.as_ref().is_none_or(|b| d < b.0) {
                    best = Some((d, free_handle(&wall.id, i, last)));
                }
            }
        }
        best
    }

    /// Adds a wall of `kind` along the map `points`; returns its id.
    ///
    /// # Errors
    /// An unknown kind or a line that does not check, as text.
    pub fn add_free_wall(&mut self, kind: &str, points: &[[f64; 2]]) -> Result<String, String> {
        let kind = kind_named(kind)?;
        let line = points.iter().copied().map(point_at).collect();
        let now = self.now();
        self.editor
            .add_free_wall(kind, line, now)
            .map_err(describe_error)
    }

    /// Drags the point `tail` (`start`, `end` or `p2`) of map wall `id` to `at`.
    pub(in crate::session) fn move_free_wall_handle(
        &mut self,
        id: &str,
        tail: &str,
        at: [f64; 2],
    ) -> Result<(), String> {
        let index = self.free_handle_index(id, tail)?;
        let now = self.now();
        self.editor
            .move_free_point(id, index, point_at(at), now)
            .map_err(describe_error)
    }

    /// The point number a handle's tail names on map wall `id`.
    fn free_handle_index(&self, id: &str, tail: &str) -> Result<usize, String> {
        let wall = self.editor.free_walls().iter().find(|w| w.id == id);
        let last = wall.map_or(0, |w| w.points.len().saturating_sub(1));
        match tail {
            WALL_START => Ok(0),
            WALL_END => Ok(last),
            _ => parse_point_handle(&format!("{id}{WALL_HANDLE_SEPARATOR}{tail}"))
                .map(|(_, i)| i)
                .ok_or_else(|| format!("unknown wall handle `{id}{WALL_HANDLE_SEPARATOR}{tail}`")),
        }
    }

    /// Adds a point to map wall `id` at map position `at`, on the line's nearest
    /// segment (between that segment's two points).
    pub(in crate::session) fn add_free_wall_point_at(
        &mut self,
        id: &str,
        at: [f64; 2],
    ) -> Result<(), String> {
        let wall = self.editor.free_walls().iter().find(|w| w.id == id);
        let line: Vec<[f32; 2]> = wall
            .map(|w| w.points.iter().map(|p| [p.x as f32, p.z as f32]).collect())
            .ok_or_else(|| format!("there is no wall {id}"))?;
        // The point goes in after the start of the nearest segment.
        let segment = line
            .windows(2)
            .enumerate()
            .map(|(i, p)| (segment_distance(at, p[0], p[1]), i))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(line.len(), |(_, i)| i + 1);
        let now = self.now();
        self.editor
            .insert_free_point(id, segment, point_at(at), now)
            .map_err(describe_error)
    }

    /// Removes point `index` of map wall `id`; a wall keeps its first two.
    pub(in crate::session) fn remove_free_wall_point(
        &mut self,
        id: &str,
        index: usize,
    ) -> Result<(), String> {
        let now = self.now();
        self.editor
            .remove_free_point(id, index, now)
            .map_err(describe_error)
    }

    /// Changes map wall `id` to the kind saved as `kind`.
    pub(in crate::session) fn set_free_wall_kind(
        &mut self,
        id: &str,
        kind: &str,
    ) -> Result<(), String> {
        let kind = kind_named(kind)?;
        let now = self.now();
        self.editor
            .set_free_wall_kind(id, kind, now)
            .map_err(describe_error)
    }

    /// Sets map wall `id`'s height, metres.
    pub(in crate::session) fn set_free_wall_height(
        &mut self,
        id: &str,
        height_m: f64,
    ) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_free_wall_height(id, height_m, now)
            .map_err(describe_error)
    }

    /// Refuses a side or gap for map wall `id`, which has neither.
    pub(in crate::session) fn refuse_road_setting() -> Result<(), String> {
        Err(NO_SIDE.to_owned())
    }

    /// Removes map wall `id`.
    pub(in crate::session) fn remove_free_wall(&mut self, id: &str) -> Result<(), String> {
        let now = self.now();
        self.editor
            .remove_free_wall(id, now)
            .map_err(describe_error)
    }
}

/// The handle id of point `index` of wall `id`, whose last point is `last`.
fn free_handle(id: &str, index: usize, last: usize) -> String {
    if index == 0 {
        format!("{id}{WALL_HANDLE_SEPARATOR}{WALL_START}")
    } else if index == last {
        format!("{id}{WALL_HANDLE_SEPARATOR}{WALL_END}")
    } else {
        point_handle(id, index)
    }
}

#[cfg(test)]
mod tests;
