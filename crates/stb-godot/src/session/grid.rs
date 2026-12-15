//! The grid and pit box design in the session (T-023): its settings described for the
//! Grid and pits card, and setting one by its save name. The map draws the result
//! through the start view (see `session::start`).

use serde_json::Value;
use stb_core::editor::{FieldInfo, GridFieldGroup, grid_fields};

use super::{Session, describe_error};

/// Group name of the grid's own settings.
pub const GRID_GROUP: &str = "grid";
/// Group name of the pit box settings.
pub const PITS_GROUP: &str = "pits";

impl Session {
    /// The settings of `group` (`grid` or `pits`) with their values; empty for any other name.
    #[must_use]
    pub fn grid_settings(&self, group: &str) -> Vec<FieldInfo> {
        let group = match group {
            GRID_GROUP => GridFieldGroup::Grid,
            PITS_GROUP => GridFieldGroup::Pits,
            _ => return Vec::new(),
        };
        grid_fields(self.editor.document().grid(), group)
    }

    /// Sets the grid setting `name` (a `name` from [`Session::grid_settings`]).
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn set_grid_setting(&mut self, name: &str, value: Value) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_grid_setting(name, value, now)
            .map_err(describe_error)
    }

    /// True when the track has a pit lane, whose own boxes replace the ones set here.
    #[must_use]
    pub fn grid_pits_on_lane(&self) -> bool {
        self.editor.document().pit_lane().is_some()
    }
}

#[cfg(test)]
mod tests;
