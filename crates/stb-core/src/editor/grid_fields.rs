//! The grid and pit box settings described like element fields (T-023), so the Godot
//! UI builds the Grid and pits card from them and hard-codes no label or limit
//! (NFR-18). Field names are the save names [`Document::set_grid_setting`] takes.
//!
//! [`Document::set_grid_setting`]: super::Document::set_grid_setting

use serde_json::Value;

use super::fields::{Control, FieldInfo};
use crate::grid::{
    GridDesign, MAX_BOX_LENGTH_M, MAX_BOX_WIDTH_M, MAX_COLUMN_GAP_M, MAX_COLUMNS, MAX_PIT_FIRST_M,
    MAX_PIT_OFFSET_M, MAX_PIT_SPACING_M, MAX_ROW_GAP_M, MAX_SETBACK_M, MAX_SLOT_LENGTH_M,
    MAX_SLOT_WIDTH_M, MAX_SLOTS, MAX_STAGGER_SHARE, MIN_BOX_LENGTH_M, MIN_BOX_WIDTH_M,
    MIN_COLUMN_GAP_M, MIN_COLUMNS, MIN_PIT_FIRST_M, MIN_PIT_OFFSET_M, MIN_PIT_SPACING_M,
    MIN_ROW_GAP_M, MIN_SETBACK_M, MIN_SLOT_LENGTH_M, MIN_SLOT_WIDTH_M, MIN_SLOTS, MIN_STAGGER_M,
};

/// Which group of settings: the grid's, or the pit boxes beside the road.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridFieldGroup {
    /// Slot count, rows and columns, pole side and setback.
    Grid,
    /// Box count, side, spacing, gap from the road and first box.
    Pits,
}

/// Sides of the road, as save value and label.
const SIDES: &[(&str, &str)] = &[("left", "Left"), ("right", "Right")];
/// Row styles, as save value and label.
const ROW_STYLES: &[(&str, &str)] = &[("staggered", "Staggered"), ("sideBySide", "Side by side")];
/// Slider step for counts.
const ONE: f64 = 1.0;
/// Slider step for distances, metres.
const HALF_METRE: f64 = 0.5;
/// Unit shown after metres.
const METRES: &str = "m";
/// No unit (a count).
const NO_UNIT: &str = "";

/// A slider from `min` to `max` in `step`s, with `unit` and unlabelled ends.
const fn slider(min: f64, max: f64, step: f64, unit: &'static str) -> Control {
    Control::Slider {
        min,
        max,
        step,
        unit,
        ends: ("", ""),
    }
}

/// A row of the settings table: `(save name, label, control)`.
type Row = (&'static str, &'static str, Control);

/// The grid's settings, in card order.
fn grid_rows() -> Vec<Row> {
    vec![
        (
            "slots",
            "Grid slots",
            slider(MIN_SLOTS as f64, MAX_SLOTS as f64, ONE, NO_UNIT),
        ),
        (
            "columns",
            "Columns",
            slider(MIN_COLUMNS as f64, MAX_COLUMNS as f64, ONE, NO_UNIT),
        ),
        ("rowStyle", "Rows", Control::Choice(ROW_STYLES)),
        ("poleSide", "P1 column", Control::Choice(SIDES)),
        (
            "rowGapM",
            "Row spacing (front to front)",
            slider(MIN_ROW_GAP_M, MAX_ROW_GAP_M, HALF_METRE, METRES),
        ),
        (
            "staggerM",
            "Stagger (second column back)",
            slider(
                MIN_STAGGER_M,
                MAX_ROW_GAP_M * MAX_STAGGER_SHARE,
                HALF_METRE,
                METRES,
            ),
        ),
        (
            "columnGapM",
            "Gap between columns",
            slider(MIN_COLUMN_GAP_M, MAX_COLUMN_GAP_M, HALF_METRE, METRES),
        ),
        (
            "setbackM",
            "Pole behind the line",
            slider(MIN_SETBACK_M, MAX_SETBACK_M, HALF_METRE, METRES),
        ),
        (
            "slotLengthM",
            "Slot length",
            slider(MIN_SLOT_LENGTH_M, MAX_SLOT_LENGTH_M, HALF_METRE, METRES),
        ),
        (
            "slotWidthM",
            "Slot width",
            slider(MIN_SLOT_WIDTH_M, MAX_SLOT_WIDTH_M, HALF_METRE, METRES),
        ),
    ]
}

/// The pit boxes' settings, in card order.
fn pit_rows() -> Vec<Row> {
    vec![
        (
            "boxes",
            "Pit boxes",
            slider(MIN_SLOTS as f64, MAX_SLOTS as f64, ONE, NO_UNIT),
        ),
        (
            "boxLengthM",
            "Box length",
            slider(MIN_BOX_LENGTH_M, MAX_BOX_LENGTH_M, HALF_METRE, METRES),
        ),
        (
            "boxWidthM",
            "Box width",
            slider(MIN_BOX_WIDTH_M, MAX_BOX_WIDTH_M, HALF_METRE, METRES),
        ),
        ("pitSide", "Side of the road", Control::Choice(SIDES)),
        (
            "pitSpacingM",
            "Box spacing",
            slider(MIN_PIT_SPACING_M, MAX_PIT_SPACING_M, HALF_METRE, METRES),
        ),
        (
            "pitOffsetM",
            "Gap from the road edge",
            slider(MIN_PIT_OFFSET_M, MAX_PIT_OFFSET_M, HALF_METRE, METRES),
        ),
        (
            "pitFirstM",
            "First box past the line (negative: beside the grid)",
            slider(MIN_PIT_FIRST_M, MAX_PIT_FIRST_M, ONE, METRES),
        ),
    ]
}

/// The settings of `group` with their values from `design`.
#[must_use]
pub fn grid_fields(design: &GridDesign, group: GridFieldGroup) -> Vec<FieldInfo> {
    let table = match group {
        GridFieldGroup::Grid => grid_rows(),
        GridFieldGroup::Pits => pit_rows(),
    };
    // Values come from the save form, so names and values always match what
    // set_grid_setting takes.
    let form = serde_json::to_value(design).unwrap_or(Value::Null);
    table
        .into_iter()
        .map(|(name, label, control)| FieldInfo {
            name,
            label,
            control,
            value: form.get(name).cloned().unwrap_or(Value::Null),
        })
        .collect()
}

#[cfg(test)]
mod tests;
