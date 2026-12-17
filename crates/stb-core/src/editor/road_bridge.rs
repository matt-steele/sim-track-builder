//! The bridge where the track passes over itself (T-220): the deck slab, parapets,
//! abutments and optional piers built wherever one stretch of the road stands clear
//! over another. It is a per-track choice with the same settings as a pit road's
//! bridge, saved as `roadBridge` when it is not the default, and described like
//! element fields so the Track card builds its rows from them (NFR-18).

use serde_json::{Map, Value};

use super::document::{Document, EditError};
use super::fields::{Control, FieldInfo};
use super::road_tunnel::is_tunnel_field;
use super::state::Editor;
use crate::pit::{
    ABUTMENT_RANGE_M, Bridge, DECK_THICKNESS_RANGE_M, PARAPET_HEIGHT_RANGE_M, PIER_SPACING_RANGE_M,
    PIER_WIDTH_RANGE_M,
};

/// Save field holding the settings. The web app keeps it as an unknown field.
pub const ROAD_BRIDGE_FIELD: &str = "roadBridge";
/// Merge key prefix for changes to one setting, so a slider drag is one undo step.
const ROAD_BRIDGE_KEY: &str = "road_bridge";
/// Slider step for the thin parts, metres.
const FINE_STEP_M: f64 = 0.1;
/// Slider step for the thick parts, metres.
const HALF_METRE: f64 = 0.5;
/// Slider step for the pier spacing, metres.
const WHOLE_METRE: f64 = 1.0;
/// Unit shown after metres.
const METRES: &str = "m";

/// A setting of the table: save name, label, allowed range and slider step.
type Row = (
    &'static str,
    &'static str,
    &'static std::ops::RangeInclusive<f64>,
    f64,
);

/// The settings in card order.
const ROWS: [Row; 5] = [
    (
        "deckThicknessM",
        "Deck thickness (0 = none)",
        &DECK_THICKNESS_RANGE_M,
        FINE_STEP_M,
    ),
    (
        "parapetHeightM",
        "Parapet height (0 = none)",
        &PARAPET_HEIGHT_RANGE_M,
        FINE_STEP_M,
    ),
    (
        "abutmentM",
        "Abutment thickness (0 = none)",
        &ABUTMENT_RANGE_M,
        HALF_METRE,
    ),
    (
        "pierSpacingM",
        "Pier spacing (0 = none)",
        &PIER_SPACING_RANGE_M,
        WHOLE_METRE,
    ),
    ("pierWidthM", "Pier width", &PIER_WIDTH_RANGE_M, HALF_METRE),
];

/// The settings with their values from `bridge`, in card order.
#[must_use]
pub fn road_bridge_fields(bridge: &Bridge) -> Vec<FieldInfo> {
    // Values come from the save form, so names and values always match what
    // `set_road_bridge_field` takes.
    let form = serde_json::to_value(bridge).unwrap_or(Value::Null);
    ROWS.iter()
        .map(|&(name, label, range, step)| FieldInfo {
            name,
            label,
            control: Control::Slider {
                min: *range.start(),
                max: *range.end(),
                step,
                unit: METRES,
                ends: ("", ""),
            },
            value: form.get(name).cloned().unwrap_or(Value::Null),
        })
        .collect()
}

/// Takes the settings out of a save's extra fields when they read and every size is
/// in range; otherwise the default, with the field left in the extras so saving
/// writes it back as read.
pub(super) fn take_road_bridge(extras: &mut Map<String, Value>) -> Bridge {
    // Step 1: read the field, then check each size against its range.
    let read = extras
        .get(ROAD_BRIDGE_FIELD)
        .and_then(|v| serde_json::from_value::<Bridge>(v.clone()).ok())
        .filter(in_range);
    // Step 2: the field is ours now, so it leaves the extras.
    match read {
        Some(bridge) => {
            extras.remove(ROAD_BRIDGE_FIELD);
            bridge
        }
        None => Bridge::default(),
    }
}

/// Whether every size of `bridge` is within its range.
fn in_range(bridge: &Bridge) -> bool {
    let sizes = [
        bridge.deck_thickness_m,
        bridge.parapet_height_m,
        bridge.abutment_m,
        bridge.pier_spacing_m,
        bridge.pier_width_m,
    ];
    ROWS.iter()
        .zip(sizes)
        .all(|(row, size)| row.2.contains(&size))
}

impl Document {
    /// The bridge built where the road passes over itself.
    #[must_use]
    pub fn road_bridge(&self) -> Bridge {
        self.road_bridge
    }

    /// Sets the road bridge setting `name` (a name from [`road_bridge_fields`]) to `value`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown name or a value out of range.
    pub fn set_road_bridge_field(&mut self, name: &str, value: f64) -> Result<(), EditError> {
        // Step 1: the setting's range, and the size it sets.
        let row = ROWS.iter().position(|r| r.0 == name).ok_or_else(|| {
            EditError::BadField(format!("the road bridge has no setting `{name}`"))
        })?;
        if !ROWS[row].2.contains(&value) {
            let range = ROWS[row].2;
            return Err(EditError::BadField(format!(
                "{} must be from {} to {} m",
                ROWS[row].1,
                range.start(),
                range.end()
            )));
        }
        // Step 2: set it.
        let bridge = &mut self.road_bridge;
        *[
            &mut bridge.deck_thickness_m,
            &mut bridge.parapet_height_m,
            &mut bridge.abutment_m,
            &mut bridge.pier_spacing_m,
            &mut bridge.pier_width_m,
        ][row] = value;
        Ok(())
    }

    /// Writes the settings into a save when they are not the default, so older saves
    /// and untouched tracks stay as they were.
    pub(super) fn write_road_bridge(&self, save: &mut Map<String, Value>) {
        if self.road_bridge != Bridge::default()
            && let Ok(form) = serde_json::to_value(self.road_bridge)
        {
            save.insert(ROAD_BRIDGE_FIELD.to_owned(), form);
        }
    }
}

impl Editor {
    /// Sets one road bridge setting. Rapid changes to the same setting make one undo step.
    ///
    /// # Errors
    /// See [`Document::set_road_bridge_field`].
    pub fn set_road_bridge_field(
        &mut self,
        name: &str,
        value: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{ROAD_BRIDGE_KEY}-{name}");
        // The tunnel's settings share the card (and this call) with the bridge's (T-192).
        self.apply_surface(Some(&key), now_ms, |d, _| {
            if is_tunnel_field(name) {
                d.set_road_tunnel_field(name, value)
            } else {
                d.set_road_bridge_field(name, value)
            }
        })
    }
}

#[cfg(test)]
mod tests;
