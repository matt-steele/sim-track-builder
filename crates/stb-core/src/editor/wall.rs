//! Walls, barriers and fences in the document (T-022, SURF-3): their save field,
//! what happens to them when elements are removed or the track is reversed, and the
//! edits the editor offers (add, change kind, side, height and gap, move either end,
//! remove).
//!
//! Every edit checks its arguments first, so a refused edit changes nothing. An edit
//! that would stop a placeable wall from fitting the layout (folded inside a turn,
//! say) is refused with the reason, so a drag stops at the last good place. A wall
//! that already does not fit (after a layout edit) takes any edit, so it can be mended.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use crate::layout::{Layout, Station};
use crate::pit::Side;
use crate::wall::{MAX_WALLS, WALL_ID_PREFIX, Wall, WallKind, wall_span};

/// Save field holding the walls. The web app keeps it as an unknown field.
pub const WALL_FIELD: &str = "walls";

/// One of a wall's two ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WallEnd {
    /// Where it starts.
    Start,
    /// Where it ends.
    End,
}

/// Takes the walls out of a save's extra fields when they read and fit `ids` (see
/// [`fits`]). Otherwise the field stays in the extras untouched, so saving writes it
/// back as read.
pub(super) fn take_walls(extras: &mut Map<String, Value>, ids: &[String]) -> Vec<Wall> {
    // Read the field; any problem leaves it as an extra.
    let Some(value) = extras.get(WALL_FIELD) else {
        return Vec::new();
    };
    let Ok(walls) = serde_json::from_value::<Vec<Wall>>(value.clone()) else {
        return Vec::new();
    };
    if !fits(&walls, ids) {
        return Vec::new();
    }
    extras.remove(WALL_FIELD);
    walls
}

/// Whether `walls` can belong to a document whose element ids are `ids`: at most
/// [`MAX_WALLS`], each id once, good values, and every station on one of `ids`.
fn fits(walls: &[Wall], ids: &[String]) -> bool {
    let mut seen: Vec<&str> = walls.iter().map(|w| w.id.as_str()).collect();
    seen.sort_unstable();
    seen.dedup();
    walls.len() <= MAX_WALLS
        && seen.len() == walls.len()
        && walls.iter().all(|w| w.check().is_ok())
        && walls
            .iter()
            .flat_map(Wall::stations)
            .all(|s| ids.contains(&s.element))
}

/// The error for an id that names no wall.
pub(super) fn no_wall(id: &str) -> EditError {
    EditError::BadField(format!("there is no wall {id}"))
}

impl Document {
    /// The walls, in the order they were added.
    #[must_use]
    pub fn walls(&self) -> &[Wall] {
        &self.walls
    }

    /// Replaces every wall at once (opening a file and tests).
    ///
    /// # Errors
    /// [`EditError::BadField`] when the list does not fit this track; nothing changes then.
    pub fn set_walls(&mut self, walls: Vec<Wall>) -> Result<(), EditError> {
        if !fits(&walls, &self.ids) {
            return Err(EditError::BadField(format!(
                "walls need unique ids, good values, at most {MAX_WALLS} of them, on this track's elements"
            )));
        }
        self.walls = walls;
        Ok(())
    }

    /// Writes the walls into a save, when there are any.
    pub(super) fn write_walls(&self, save: &mut Map<String, Value>) {
        // Leave the field out entirely when there are none, as for the areas.
        if !self.walls.is_empty() {
            save.insert(WALL_FIELD.to_owned(), json!(self.walls));
        }
    }

    /// Drops every wall with an end on the element at `index`, which is being
    /// removed. Undo brings them back with the element.
    pub(super) fn drop_walls_on(&mut self, index: usize) {
        let gone = &self.ids[index];
        // A curve point on the element goes; the wall stays unless an end was on it.
        for wall in &mut self.walls {
            wall.points.retain(|p| &p.station.element != gone);
        }
        self.walls
            .retain(|w| w.stations().all(|s| &s.element != gone));
    }

    /// After the elements were reversed: each wall stays where it is on the ground.
    pub(super) fn reverse_walls(&mut self) {
        for wall in &mut self.walls {
            *wall = wall.reversed();
        }
    }

    /// A fresh wall id: one past the largest `w<number>` in use.
    fn next_wall_id(&self) -> String {
        let used = self
            .walls
            .iter()
            .filter_map(|w| w.id.strip_prefix(WALL_ID_PREFIX)?.parse::<u64>().ok());
        format!("{WALL_ID_PREFIX}{}", used.max().unwrap_or(0) + 1)
    }

    /// Adds a wall of `kind` on `side` from `start` to `end`, `offset_m` from the road
    /// edge, with the kind's default height; returns its id.
    ///
    /// # Errors
    /// [`EditError::BadField`] at the wall limit, or when the wall does not fit `layout`.
    pub fn add_wall(
        &mut self,
        (kind, side): (WallKind, Side),
        (start, end): (Station, Station),
        offset_m: f64,
        layout: &Layout,
    ) -> Result<String, EditError> {
        if self.walls.len() >= MAX_WALLS {
            return Err(EditError::BadField(format!(
                "a track can have at most {MAX_WALLS} walls"
            )));
        }
        let mut wall = Wall::new(&self.next_wall_id(), kind, side, start, end);
        wall.offset_m = offset_m;
        wall_span(&wall, &self.ids, layout).map_err(|e| EditError::BadField(e.to_string()))?;
        let id = wall.id.clone();
        self.walls.push(wall);
        Ok(id)
    }

    /// Runs `change` on a copy of wall `id` and keeps it if it still checks, and still
    /// fits `layout` when it fitted before.
    pub(super) fn edit_wall(
        &mut self,
        id: &str,
        layout: &Layout,
        change: impl FnOnce(&mut Wall),
    ) -> Result<(), EditError> {
        let index = self
            .walls
            .iter()
            .position(|w| w.id == id)
            .ok_or_else(|| no_wall(id))?;
        let fitted = wall_span(&self.walls[index], &self.ids, layout).is_ok();
        let mut wall = self.walls[index].clone();
        change(&mut wall);
        // A wall that fitted must still fit; one that did not only needs good values.
        let result = if fitted {
            wall_span(&wall, &self.ids, layout).map(|_| ())
        } else {
            wall.check()
        };
        result.map_err(|e| EditError::BadField(e.to_string()))?;
        self.walls[index] = wall;
        Ok(())
    }

    /// Changes wall `id` to `kind`, at that kind's default height.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a wall the change would not fit.
    pub fn set_wall_kind(
        &mut self,
        id: &str,
        kind: WallKind,
        layout: &Layout,
    ) -> Result<(), EditError> {
        self.edit_wall(id, layout, |w| {
            (w.kind, w.height_m) = (kind, kind.default_height_m());
            // Diffusion layers belong to the metal barrier only.
            if kind != WallKind::Armco {
                (w.layers, w.ad) = (0, false);
            }
        })
    }

    /// Sets wall `id`'s energy diffusion layers: how many (0 for none) and whether the
    /// outermost carries the advertising surface.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id, layers on a wall that is not a metal
    /// barrier or too many, or a wall the extra thickness would not fit.
    pub fn set_wall_layers(
        &mut self,
        id: &str,
        (layers, ad): (u8, bool),
        layout: &Layout,
    ) -> Result<(), EditError> {
        self.edit_wall(id, layout, |w| (w.layers, w.ad) = (layers, ad))
    }

    /// Moves wall `id` to `side` of the road.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a wall that would not fit there.
    pub fn set_wall_side(
        &mut self,
        id: &str,
        side: Side,
        layout: &Layout,
    ) -> Result<(), EditError> {
        self.edit_wall(id, layout, |w| w.side = side)
    }

    /// Sets wall `id`'s height, metres.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a height out of range.
    pub fn set_wall_height(
        &mut self,
        id: &str,
        height_m: f64,
        layout: &Layout,
    ) -> Result<(), EditError> {
        self.edit_wall(id, layout, |w| w.height_m = height_m)
    }

    /// Sets wall `id`'s gap from the road edge, metres.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id, a gap out of range, or a wall that
    /// would fold inside a turn.
    pub fn set_wall_offset(
        &mut self,
        id: &str,
        offset_m: f64,
        layout: &Layout,
    ) -> Result<(), EditError> {
        self.edit_wall(id, layout, |w| w.offset_m = offset_m)
    }

    /// Moves `end` of wall `id` to `at`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id, a station off this track, or a wall
    /// that would be too short, backwards or folded.
    pub fn move_wall_end(
        &mut self,
        id: &str,
        end: WallEnd,
        at: Station,
        layout: &Layout,
    ) -> Result<(), EditError> {
        if !self.ids.contains(&at.element) {
            return Err(EditError::BadField(format!(
                "there is no element {}",
                at.element
            )));
        }
        self.edit_wall(id, layout, |w| match end {
            WallEnd::Start => w.start = at,
            WallEnd::End => w.end = at,
        })
    }

    /// Removes wall `id`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn remove_wall(&mut self, id: &str) -> Result<(), EditError> {
        let before = self.walls.len();
        self.walls.retain(|w| w.id != id);
        if self.walls.len() == before {
            return Err(no_wall(id));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
