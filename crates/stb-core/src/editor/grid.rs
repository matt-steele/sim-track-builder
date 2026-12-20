//! The grid and pit box design in the document (T-023, SURF-4): its save field, the
//! one edit the editor offers (set a setting by its save name, as the pit lane's
//! settings are set), and the undo step it makes.
//!
//! The design never moves the layout, so like wall edits it skips the layout and racing
//! line rebuild. It is saved only when it differs from the default, so files from
//! before the designer, and files that keep the default grid, read and write as before.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use super::state::Editor;
use crate::grid::GridDesign;
use crate::scene::MarkerLayout;

/// Save field holding the grid design. The web app keeps it as an unknown field.
pub const GRID_FIELD: &str = "grid";
/// Save name of the stagger distance, absent from saves made before it was a setting.
const STAGGER_FIELD: &str = "staggerM";
/// Every setting [`Document::set_grid_setting`] takes, by save name.
pub const GRID_SETTINGS: [&str; 17] = [
    "slots",
    "columns",
    "rowStyle",
    "poleSide",
    "rowGapM",
    "columnGapM",
    "staggerM",
    "setbackM",
    "slotLengthM",
    "slotWidthM",
    "boxes",
    "boxLengthM",
    "boxWidthM",
    "pitSide",
    "pitSpacingM",
    "pitOffsetM",
    "pitFirstM",
];
/// Merge key prefix for changes to one grid setting, so a slider drag is one undo step.
const SETTING_KEY: &str = "grid-setting";

/// Takes the grid design out of a save's extra fields when it reads and checks.
/// Otherwise the field stays in the extras untouched (so saving writes it back as
/// read) and the track uses the default design.
pub(super) fn take_grid(extras: &mut Map<String, Value>) -> GridDesign {
    // Read the field; any problem leaves it as an extra.
    let read = extras
        .get(GRID_FIELD)
        .and_then(|v| {
            serde_json::from_value::<GridDesign>(v.clone())
                .ok()
                .map(|d| (v, d))
        })
        // A save from before the stagger was a setting (T-282) had each column drop back
        // an equal share of the row spacing: keep that for two columns.
        .map(|(raw, mut design)| {
            if raw.get(STAGGER_FIELD).is_none() {
                design.shape.stagger_m = design.shape.legacy_stagger_m();
            }
            design
        })
        // A save from before box sizes existed may have spacings tighter than the
        // default sizes: shrink the sizes to fit rather than drop the design (T-281).
        .map(|mut design| {
            design.shape = design.shape.fitted_to_spacings();
            design
        })
        .filter(|design| design.check().is_ok());
    match read {
        Some(design) => {
            extras.remove(GRID_FIELD);
            design
        }
        None => GridDesign::default(),
    }
}

/// `value` as a whole number when the setting it replaces is one (a count) and it has
/// no fraction, since sliders send every number as a float.
fn whole_if_counted(current: &Value, value: Value) -> Value {
    match value.as_f64() {
        Some(v) if current.is_u64() && v >= 0.0 && v.fract() == 0.0 => Value::from(v as u64),
        _ => value,
    }
}

/// `design` with the setting `name` changed to `value`, read back through its save
/// form and checked.
///
/// # Errors
/// [`EditError::BadField`] for an unknown setting, a value of the wrong type, or one
/// out of its limits.
fn with_setting(design: &GridDesign, name: &str, value: Value) -> Result<GridDesign, EditError> {
    let bad = |why: String| EditError::BadField(why);
    if !GRID_SETTINGS.contains(&name) {
        return Err(bad(format!("the grid has no setting `{name}`")));
    }
    // The design always writes as a JSON object holding every listed setting.
    let mut form = serde_json::to_value(design).unwrap_or_default();
    if let Some(slot) = form.get_mut(name) {
        *slot = whole_if_counted(slot, value);
    }
    let next: GridDesign =
        serde_json::from_value(form).map_err(|e| bad(format!("bad value for `{name}`: {e}")))?;
    next.check().map_err(|e| bad(e.to_string()))?;
    Ok(next)
}

impl Document {
    /// The grid and pit box design.
    #[must_use]
    pub fn grid(&self) -> &GridDesign {
        &self.grid
    }

    /// Replaces the whole design (opening a file and tests).
    ///
    /// # Errors
    /// [`EditError::BadField`] when the design is out of its limits; nothing changes then.
    pub fn set_grid(&mut self, design: GridDesign) -> Result<(), EditError> {
        design
            .check()
            .map_err(|e| EditError::BadField(e.to_string()))?;
        self.grid = design;
        Ok(())
    }

    /// Sets one setting of the design by its save name (see [`GRID_SETTINGS`]).
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown setting or a bad value; nothing changes then.
    pub fn set_grid_setting(&mut self, name: &str, value: Value) -> Result<(), EditError> {
        self.grid = with_setting(&self.grid, name, value)?;
        Ok(())
    }

    /// The grid slots and pit boxes the design asks for.
    #[must_use]
    pub fn wanted_markers(&self) -> MarkerLayout {
        MarkerLayout {
            grid_slots: self.grid.slots,
            pit_boxes: self.grid.boxes,
        }
    }

    /// Writes the design into a save, when it is not the default.
    pub(super) fn write_grid(&self, save: &mut Map<String, Value>) {
        if self.grid != GridDesign::default() {
            save.insert(GRID_FIELD.to_owned(), json!(self.grid));
        }
    }
}

impl Editor {
    /// Sets one grid setting. Rapid changes to the same setting make one undo step.
    ///
    /// # Errors
    /// See [`Document::set_grid_setting`].
    pub fn set_grid_setting(
        &mut self,
        name: &str,
        value: Value,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{SETTING_KEY}:{name}");
        self.apply_surface(Some(&key), now_ms, |d, _| d.set_grid_setting(name, value))
    }
}

#[cfg(test)]
mod tests;
