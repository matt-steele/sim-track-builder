//! The racing line in the session (LINE-1 to LINE-5): the line and its points in map
//! coordinates for drawing, picking a point, and the edits the line tools make. Map
//! coordinates are metres with x east and y south, as the rest of the preview.

use stb_core::line::{ADDABLE_KINDS, HandleKind, point_room};

use super::{Session, describe_error};

/// One racing line point as the view draws it.
#[derive(Debug, Clone, PartialEq)]
pub struct HandleView {
    /// Stable id, used for every edit.
    pub id: String,
    /// What it marks: `entry`, `apex`, `exit` or `point`.
    pub kind: &'static str,
    /// Map position, metres.
    pub at: [f32; 2],
    /// True when the user moved or added it.
    pub edited: bool,
    /// True for a point the user added.
    pub added: bool,
}

/// A plan position in map coordinates.
pub(super) fn to_map(x: f64, y: f64) -> [f32; 2] {
    [x as f32, -y as f32]
}

/// A map position as plan coordinates `(x east, y north)`.
pub(super) fn to_plan(at: [f64; 2]) -> (f64, f64) {
    (at[0], -at[1])
}

impl Session {
    /// The kinds of point the user can add, by UI name, in chooser order.
    #[must_use]
    pub fn line_kind_names() -> Vec<&'static str> {
        ADDABLE_KINDS.iter().map(|k| k.name()).collect()
    }

    /// The racing line's points in map coordinates, start to finish.
    #[must_use]
    pub fn line_points(&self) -> Vec<[f32; 2]> {
        self.editor
            .racing_line()
            .points
            .iter()
            .map(|p| to_map(p.x, p.y))
            .collect()
    }

    /// The racing line's points that lie on the track, in driving order. An entry or exit
    /// that falls past an open track's end is not drawn, as in the web app.
    #[must_use]
    pub fn line_handles(&self) -> Vec<HandleView> {
        let layout = self.editor.layout();
        self.editor
            .racing_line()
            .handles
            .iter()
            .filter(|h| (0.0..=layout.length_m).contains(&h.track_s))
            .map(|h| {
                let (x, y) =
                    stb_core::layout::offset_point(&layout.track_at(h.track_s).pose, h.offset_m);
                HandleView {
                    id: h.id.clone(),
                    kind: h.kind.name(),
                    at: to_map(x, y),
                    edited: h.edited,
                    added: h.added,
                }
            })
            .collect()
    }

    /// The id of the drawn point nearest map position `at`, if one is within `radius_m`.
    #[must_use]
    pub fn line_handle_at(&self, at: [f64; 2], radius_m: f64) -> Option<String> {
        let distance =
            |h: &HandleView| (f64::from(h.at[0]) - at[0]).hypot(f64::from(h.at[1]) - at[1]);
        self.line_handles()
            .into_iter()
            .map(|h| (distance(&h), h))
            .filter(|(d, _)| *d <= radius_m)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, h)| h.id)
    }

    /// Where a tap at map position `at` lands on the track, as `(track distance, offset)`: on the
    /// line when the tap is within `snap_m` of it, otherwise right under the tap, held inside the
    /// usable width. `None` when the tap is off the track.
    #[must_use]
    pub fn line_spot_at(&self, at: [f64; 2], snap_m: f64) -> Option<(f64, f64)> {
        // Step 1: a tap near the line keeps the point on it.
        let (x, y) = to_plan(at);
        let line = self.editor.racing_line();
        let nearest = line.points.iter().min_by(|a, b| {
            (a.x - x)
                .hypot(a.y - y)
                .total_cmp(&(b.x - x).hypot(b.y - y))
        });
        if let Some(p) = nearest.filter(|p| (p.x - x).hypot(p.y - y) <= snap_m) {
            return Some((p.track_s, p.offset_m));
        }
        // Step 2: otherwise the track position under the tap, if it is on the track.
        let layout = self.editor.layout();
        let (s, offset) = layout.position_of(x, y, None);
        let half = layout.track_at(s).half_width;
        if offset.abs() > half {
            return None;
        }
        let usable = (half - stb_core::line::DEFAULT_EDGE_MARGIN_M).max(0.0);
        Some((s, offset.clamp(-usable, usable)))
    }

    /// Adds a point of kind `kind_name` (`entry`, `apex` or `exit`) where a tap at `at` lands
    /// (see [`Session::line_spot_at`]). Returns the new point's id.
    ///
    /// # Errors
    /// An unknown kind, or a tap off the track, as text for the UI.
    pub fn add_line_point(
        &mut self,
        at: [f64; 2],
        snap_m: f64,
        kind_name: &str,
    ) -> Result<String, String> {
        let kind = HandleKind::from_name(kind_name)
            .ok_or_else(|| format!("unknown point type `{kind_name}`"))?;
        let (s, offset) = self
            .line_spot_at(at, snap_m)
            .ok_or_else(|| "tap on the track to add a point".to_owned())?;
        let now = self.now();
        self.editor
            .add_line_point(s, offset, Some(kind), now)
            .map_err(describe_error)
    }

    /// Drags point `id` to map position `at`, kept to its own stretch of track. One drag is one undo step.
    ///
    /// # Errors
    /// An unknown id, as text for the UI.
    pub fn move_line_point(&mut self, id: &str, at: [f64; 2]) -> Result<(), String> {
        // Step 1: the point's room along the track, so the drag stays on its own leg of a hairpin.
        let line = self.editor.racing_line();
        let handle = line
            .handles
            .iter()
            .find(|h| h.id == id)
            .ok_or_else(|| format!("there is no racing line point {id}"))?;
        let layout = self.editor.layout();
        let (from, to) = point_room(line, handle, layout.length_m);
        // Step 2: the track position under the pointer, inside that room.
        let (x, y) = to_plan(at);
        let (s, offset) = layout.position_of(x, y, Some((from, to)));
        let now = self.now();
        self.editor
            .move_line_point(id, s.clamp(from, to.max(from)), offset, now)
            .map_err(describe_error)
    }

    /// Removes point `id`: an added point goes; one of the line's own is hidden until reset or undo.
    ///
    /// # Errors
    /// An unknown id, as text for the UI.
    pub fn remove_line_point(&mut self, id: &str) -> Result<(), String> {
        let now = self.now();
        self.editor
            .remove_line_point(id, now)
            .map_err(describe_error)
    }

    /// Puts the racing line back to the default line (LINE-5).
    ///
    /// # Errors
    /// Never in practice; kept for a uniform API.
    pub fn reset_line(&mut self) -> Result<(), String> {
        let now = self.now();
        self.editor.reset_line(now).map_err(describe_error)
    }

    /// True when the racing line has been edited, so reset has something to do.
    #[must_use]
    pub fn line_edited(&self) -> bool {
        self.editor.document().line_edits().is_edited()
    }
}

#[cfg(test)]
mod tests;
