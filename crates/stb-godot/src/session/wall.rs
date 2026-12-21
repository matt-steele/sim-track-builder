//! Walls in the session (T-022): each wall as the map draws it (its road-facing face
//! as a line, with a handle at each end), and picking a wall or an end under the
//! pointer. The edits are in `wall_edit.rs`. Map coordinates are metres with x east
//! and y south, as the rest of the preview, which is world `x`, `z`.

use stb_core::pit::Side;
use stb_core::wall::{WallKind, WallSection, wall_sections};

use super::Session;

pub(super) mod free;
pub(super) mod point;

/// Separates a wall's id from the end in a handle id (`w1/start`).
pub const WALL_HANDLE_SEPARATOR: char = '/';
/// The name of a wall's start in handle ids.
pub const WALL_START: &str = "start";
/// The name of a wall's end in handle ids.
pub const WALL_END: &str = "end";

/// One wall as the map and the inspector show it.
#[derive(Debug, Clone, PartialEq)]
pub struct WallView {
    /// Stable id, used for every edit.
    pub id: String,
    /// Its number in the order added, from 1, for labels.
    pub number: usize,
    /// Its kind's save name (`tyreWall`).
    pub kind: &'static str,
    /// Its kind's words (`Tyre wall`).
    pub label: &'static str,
    /// `left` or `right`.
    pub side: &'static str,
    /// Gap from the road edge, metres.
    pub offset_m: f64,
    /// Height, metres.
    pub height_m: f64,
    /// Its thickness, metres, for drawing.
    pub thickness_m: f64,
    /// Energy diffusion layers (0 for none).
    pub layers: u8,
    /// Whether the outermost layer carries the advertising surface.
    pub ad: bool,
    /// Length along its road-facing face, metres (0 when it does not fit).
    pub length_m: f64,
    /// Where its curve points stand on the map, in the order saved.
    pub curve_points: Vec<[f32; 2]>,
    /// Its road-facing face along the map, metres; empty when it does not fit.
    pub points: Vec<[f32; 2]>,
    /// Why it does not fit the layout, or empty.
    pub error: String,
    /// Whether it is drawn by map points (T-278) rather than beside the road; such a
    /// wall has no side or gap, and its curve points are the ones between its ends.
    pub free: bool,
}

/// The save name of `side`.
pub(super) fn side_name(side: Side) -> &'static str {
    match side {
        Side::Left => "left",
        Side::Right => "right",
    }
}

/// A side by its save name.
pub(super) fn side_named(name: &str) -> Result<Side, String> {
    [Side::Left, Side::Right]
        .into_iter()
        .find(|s| side_name(*s) == name)
        .ok_or_else(|| format!("unknown side `{name}`"))
}

/// A wall kind by its save name.
pub(super) fn kind_named(name: &str) -> Result<WallKind, String> {
    WallKind::from_name(name).ok_or_else(|| format!("unknown wall kind `{name}`"))
}

/// A world point as a map position.
fn map_point(section: &WallSection) -> [f32; 2] {
    [section.near.x as f32, section.near.z as f32]
}

/// The distance from `p` to the segment `a`-`b`, metres.
pub(super) fn segment_distance(p: [f64; 2], a: [f32; 2], b: [f32; 2]) -> f64 {
    let (a, b) = (a.map(f64::from), b.map(f64::from));
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length2 = dx * dx + dy * dy;
    // The nearest point's place along the segment, held to its ends.
    let t = if length2 > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / length2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy)
}

impl Session {
    /// The wall kinds' save names, in chooser order.
    #[must_use]
    pub fn wall_kind_names() -> Vec<&'static str> {
        WallKind::ALL.iter().map(|k| k.name()).collect()
    }

    /// The wall kinds' words, in chooser order.
    #[must_use]
    pub fn wall_kind_labels() -> Vec<&'static str> {
        WallKind::ALL.iter().map(|k| k.label()).collect()
    }

    /// Every wall beside the road, in the order added, as the map draws it.
    fn road_walls(&self) -> Vec<WallView> {
        let layout = self.editor.layout();
        // Kerbs lie outside the road edge; a wall is drawn past them (T-176).
        let kerbs = self.editor.fitting_kerb_bands();
        self.editor
            .wall_fits()
            .into_iter()
            .enumerate()
            .map(|(i, (wall, fit))| {
                // A wall that fits is traced along its face; one that does not says why.
                let (points, error) = match fit {
                    Ok(fit) => {
                        let clear = |s| kerbs.width_at(wall.side, s);
                        let sections = wall_sections(wall, &fit, layout, &|_| 0.0, &clear);
                        (sections.iter().map(map_point).collect(), String::new())
                    }
                    Err(e) => (Vec::new(), e.to_string()),
                };
                let length_m = polyline_length(&points);
                WallView {
                    id: wall.id.clone(),
                    number: i + 1,
                    kind: wall.kind.name(),
                    label: wall.kind.label(),
                    side: side_name(wall.side),
                    offset_m: wall.offset_m,
                    height_m: wall.height_m,
                    thickness_m: wall.thickness_m(),
                    layers: wall.layers,
                    ad: wall.ad,
                    length_m,
                    curve_points: self.wall_point_positions(&wall.id),
                    points,
                    error,
                    free: false,
                }
            })
            .collect::<Vec<_>>()
    }

    /// Every wall, road walls first, then those drawn by map points (T-278).
    #[must_use]
    pub fn walls(&self) -> Vec<WallView> {
        let mut all = self.road_walls();
        let free = self.free_wall_views(all.len());
        all.extend(free);
        all
    }

    /// The id of the wall whose face passes within `radius_m` of map position `at`,
    /// the nearest if several do.
    #[must_use]
    pub fn wall_at(&self, at: [f64; 2], radius_m: f64) -> Option<String> {
        self.walls()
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

    /// The handle id (`w1/start`) of the wall end within `radius_m` of map position
    /// `at`, the nearest if several are.
    #[must_use]
    pub fn wall_handle_at(&self, at: [f64; 2], radius_m: f64) -> Option<String> {
        let mut ends = Vec::new();
        for w in self.walls() {
            if let (Some(first), Some(last)) = (w.points.first(), w.points.last()) {
                ends.push((
                    *first,
                    format!("{}{WALL_HANDLE_SEPARATOR}{WALL_START}", w.id),
                ));
                ends.push((*last, format!("{}{WALL_HANDLE_SEPARATOR}{WALL_END}", w.id)));
            }
        }
        let nearest_end = ends
            .into_iter()
            .map(|(p, id)| (segment_distance(at, p, p), id))
            .filter(|(d, _)| *d <= radius_m)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        // A curve point beats an end only when it is nearer to the pointer.
        let point = self.wall_point_handle_at(at, radius_m);
        // Walls drawn by map points have handles of their own, which compete the same way.
        let point = [point, self.free_wall_handle_at(at, radius_m)]
            .into_iter()
            .flatten()
            .min_by(|a, b| a.0.total_cmp(&b.0));
        match (nearest_end, point) {
            (Some(e), Some(p)) => Some(if p.0 < e.0 { p.1 } else { e.1 }),
            (Some(e), None) => Some(e.1),
            (None, p) => p.map(|p| p.1),
        }
    }
}

/// The length of the line through `points`, metres.
fn polyline_length(points: &[[f32; 2]]) -> f64 {
    points
        .windows(2)
        .map(|p| segment_distance(p[0].map(f64::from), p[1], p[1]))
        .sum()
}

#[cfg(test)]
mod tests;
