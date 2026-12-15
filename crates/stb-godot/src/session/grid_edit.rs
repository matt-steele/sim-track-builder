//! Moving, adding and removing single grid slots and pit boxes from the map (T-090):
//! the map reports a position and which marker; the editor turns it into a nudge on
//! the grid design. Kinds are named `slot` and `box`, as the map's start view lists them.

use stb_core::grid::MarkerKind;

use super::line::to_plan;
use super::{Session, describe_error};

/// UI name of a grid slot.
pub const SLOT_KIND: &str = "slot";
/// UI name of a pit box beside the road.
pub const BOX_KIND: &str = "box";

/// The marker kind named `name`, or the reason there is none.
fn kind_of(name: &str) -> Result<MarkerKind, String> {
    match name {
        SLOT_KIND => Ok(MarkerKind::Slot),
        BOX_KIND => Ok(MarkerKind::Box),
        other => Err(format!("`{other}` is not a grid slot or pit box")),
    }
}

impl Session {
    /// Lap distance and offset left of the centreline of map position `at`.
    fn lap_place(&self, at: [f64; 2]) -> (f64, f64) {
        let (x, y) = to_plan(at);
        self.editor().layout().position_of(x, y, None)
    }

    /// Moves slot or box `index` of `kind` to map position `at`.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn move_grid_marker(
        &mut self,
        kind: &str,
        index: usize,
        at: [f64; 2],
    ) -> Result<(), String> {
        let (kind, place, now) = (kind_of(kind)?, self.lap_place(at), self.now());
        self.editor
            .move_marker(kind, index, place, now)
            .map_err(describe_error)
    }

    /// Adds a slot or box of `kind` at map position `at`.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn add_grid_marker(&mut self, kind: &str, at: [f64; 2]) -> Result<(), String> {
        let (kind, place, now) = (kind_of(kind)?, self.lap_place(at), self.now());
        self.editor
            .add_marker_at(kind, place, now)
            .map_err(describe_error)
    }

    /// Removes slot or box `index` of `kind`; the later ones move up a number.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn remove_grid_marker(&mut self, kind: &str, index: usize) -> Result<(), String> {
        let (kind, now) = (kind_of(kind)?, self.now());
        self.editor
            .remove_marker(kind, index, now)
            .map_err(describe_error)
    }

    /// Puts slot or box `index` of `kind` back where the design's rules place it.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn reset_grid_marker(&mut self, kind: &str, index: usize) -> Result<(), String> {
        let (kind, now) = (kind_of(kind)?, self.now());
        self.editor
            .reset_marker(kind, index, now)
            .map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
