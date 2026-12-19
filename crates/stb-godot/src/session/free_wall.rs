//! Walls drawn by map points in the session (T-278): each as the map draws it (its
//! line, with a handle on every point), picking one under the pointer, and the edits
//! from the map and the inspector. Map coordinates are metres with x east and y south,
//! which are world `x`, `z`, so a point needs no conversion. Each edit is an undo step,
//! with drags merged.

use stb_core::wall::{FreeWall, MapPoint};

use super::wall::{kind_named, segment_distance};
use super::{Session, describe_error};

/// Separates a free wall's id from its point number in a handle id (`f1/2`).
pub const FREE_HANDLE_SEPARATOR: char = '/';

/// One wall drawn by map points as the map and the inspector show it.
#[derive(Debug, Clone, PartialEq)]
pub struct FreeWallView {
    /// Stable id, used for every edit.
    pub id: String,
    /// Its number in the order added, from 1, for labels.
    pub number: usize,
    /// Its kind's save name (`tyreWall`).
    pub kind: &'static str,
    /// Its kind's words (`Tyre wall`).
    pub label: &'static str,
    /// Height, metres.
    pub height_m: f64,
    /// Its thickness, metres, for drawing.
    pub thickness_m: f64,
    /// Length of its line, metres.
    pub length_m: f64,
    /// Its points on the map, in drawing order.
    pub points: Vec<[f32; 2]>,
}

/// A map point as the session takes it.
fn point_at(at: [f64; 2]) -> MapPoint {
    MapPoint::new(at[0], at[1])
}

/// A wall as the map shows it.
fn view(number: usize, wall: &FreeWall) -> FreeWallView {
    FreeWallView {
        id: wall.id.clone(),
        number,
        kind: wall.kind.name(),
        label: wall.kind.label(),
        height_m: wall.height_m,
        thickness_m: wall.kind.thickness_m(),
        length_m: wall.length_m(),
        points: wall
            .points
            .iter()
            .map(|p| [p.x as f32, p.z as f32])
            .collect(),
    }
}

/// Splits a handle id (`f1/2`) into the wall id and the point number.
fn parse_handle(handle: &str) -> Result<(&str, usize), String> {
    handle
        .split_once(FREE_HANDLE_SEPARATOR)
        .and_then(|(id, n)| Some((id, n.parse().ok()?)))
        .ok_or_else(|| format!("unknown map wall handle `{handle}`"))
}

impl Session {
    /// Every wall drawn by map points, in the order added.
    #[must_use]
    pub fn free_walls(&self) -> Vec<FreeWallView> {
        self.editor
            .free_walls()
            .iter()
            .enumerate()
            .map(|(i, w)| view(i + 1, w))
            .collect()
    }

    /// The id of the wall whose line passes within `radius_m` of map position `at`,
    /// the nearest if several do.
    #[must_use]
    pub fn free_wall_at(&self, at: [f64; 2], radius_m: f64) -> Option<String> {
        self.free_walls()
            .into_iter()
            .filter_map(|w| {
                let near = w
                    .points
                    .windows(2)
                    .map(|p| segment_distance(at, p[0], p[1]))
                    .fold(f64::INFINITY, f64::min);
                (near <= radius_m).then_some((near, w.id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id)| id)
    }

    /// The handle id (`f1/2`) of the point within `radius_m` of map position `at`, the
    /// nearest if several are.
    #[must_use]
    pub fn free_wall_handle_at(&self, at: [f64; 2], radius_m: f64) -> Option<String> {
        self.free_walls()
            .into_iter()
            .flat_map(|w| {
                w.points.into_iter().enumerate().map(move |(i, p)| {
                    (
                        segment_distance(at, p, p),
                        format!("{}{FREE_HANDLE_SEPARATOR}{i}", w.id),
                    )
                })
            })
            .filter(|(d, _)| *d <= radius_m)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, handle)| handle)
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

    /// Drags point `handle` (`f1/2`) to map position `at`.
    ///
    /// # Errors
    /// A bad handle id or a refused edit, as text.
    pub fn move_free_wall_handle(&mut self, handle: &str, at: [f64; 2]) -> Result<(), String> {
        let (id, index) = parse_handle(handle)?;
        let now = self.now();
        self.editor
            .move_free_point(id, index, point_at(at), now)
            .map_err(describe_error)
    }

    /// Adds a point to wall `id` at map position `at`, on the line's nearest segment
    /// (between that segment's two points), or past the end it is nearer to.
    ///
    /// # Errors
    /// An unknown wall or a refused edit, as text.
    pub fn add_free_wall_point_at(&mut self, id: &str, at: [f64; 2]) -> Result<(), String> {
        let line = self
            .free_walls()
            .into_iter()
            .find(|w| w.id == id)
            .ok_or_else(|| format!("there is no map wall {id}"))?
            .points;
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

    /// Removes point `index` of wall `id`.
    ///
    /// # Errors
    /// An unknown wall or point, or a wall left too short, as text.
    pub fn remove_free_wall_point(&mut self, id: &str, index: usize) -> Result<(), String> {
        let now = self.now();
        self.editor
            .remove_free_point(id, index, now)
            .map_err(describe_error)
    }

    /// Changes wall `id` to the kind saved as `kind`.
    ///
    /// # Errors
    /// An unknown kind or wall, as text.
    pub fn set_free_wall_kind(&mut self, id: &str, kind: &str) -> Result<(), String> {
        let kind = kind_named(kind)?;
        let now = self.now();
        self.editor
            .set_free_wall_kind(id, kind, now)
            .map_err(describe_error)
    }

    /// Sets wall `id`'s height, metres. One drag is one undo step.
    ///
    /// # Errors
    /// A refused edit, as text.
    pub fn set_free_wall_height(&mut self, id: &str, height_m: f64) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_free_wall_height(id, height_m, now)
            .map_err(describe_error)
    }

    /// Removes wall `id`.
    ///
    /// # Errors
    /// An unknown id, as text.
    pub fn remove_free_wall(&mut self, id: &str) -> Result<(), String> {
        let now = self.now();
        self.editor
            .remove_free_wall(id, now)
            .map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
