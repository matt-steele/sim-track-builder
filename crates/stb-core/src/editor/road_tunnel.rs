//! The tunnel built where the track passes under itself (T-192): the lower road is
//! roofed and walled in under the bridge deck above it. It is a per-track choice, saved
//! as `roadTunnel` when it is not the default, and its settings are listed with the road
//! bridge's on the Track card (same row builder, same `set_road_bridge_field` call), so
//! the card needs no new control. A wall thickness of zero builds no tunnel.

use serde_json::{Map, Value};

use super::document::{Document, EditError};
use super::fields::{Control, FieldInfo};
use crate::pit::{
    Bridge, ROOF_THICKNESS_RANGE_M, SIDE_GAP_RANGE_M, Tunnel, WALL_THICKNESS_RANGE_M,
};

/// Save field holding the settings. The web app keeps it as an unknown field.
pub const ROAD_TUNNEL_FIELD: &str = "roadTunnel";
/// Slider step for every tunnel size, metres.
const STEP_M: f64 = 0.1;
/// Unit shown after metres.
const METRES: &str = "m";

/// A setting of the table: save name, label, allowed range.
type Row = (
    &'static str,
    &'static str,
    &'static std::ops::RangeInclusive<f64>,
);

/// The settings in card order.
const ROWS: [Row; 3] = [
    (
        "tunnelWallM",
        "Tunnel wall thickness (0 = open bridge)",
        &WALL_THICKNESS_RANGE_M,
    ),
    (
        "tunnelRoofM",
        "Tunnel roof thickness",
        &ROOF_THICKNESS_RANGE_M,
    ),
    ("tunnelSideGapM", "Tunnel side room", &SIDE_GAP_RANGE_M),
];

/// The saved name of each row's size in a [`Tunnel`]'s save form, by row.
const FORM_NAMES: [&str; 3] = ["wallThicknessM", "roofThicknessM", "sideGapM"];

/// The tunnel settings with their values from `tunnel`, in card order.
#[must_use]
pub fn road_tunnel_fields(tunnel: &Tunnel) -> Vec<FieldInfo> {
    // Values come from the save form, under the names the rows use.
    let form = serde_json::to_value(tunnel).unwrap_or(Value::Null);
    ROWS.iter()
        .zip(FORM_NAMES)
        .map(|(&(name, label, range), key)| FieldInfo {
            name,
            label,
            control: Control::Slider {
                min: *range.start(),
                max: *range.end(),
                step: STEP_M,
                unit: METRES,
                ends: ("", ""),
            },
            value: form.get(key).cloned().unwrap_or(Value::Null),
        })
        .collect()
}

/// Whether `name` is a tunnel setting (a name from [`road_tunnel_fields`]).
#[must_use]
pub fn is_tunnel_field(name: &str) -> bool {
    ROWS.iter().any(|r| r.0 == name)
}

/// Takes the settings out of a save's extra fields when they read and every size is in
/// range; otherwise the default, with the field left in the extras so saving writes it
/// back as read.
pub(super) fn take_road_tunnel(extras: &mut Map<String, Value>) -> Tunnel {
    // Step 1: read the field, then check each size against its range.
    let read = extras
        .get(ROAD_TUNNEL_FIELD)
        .and_then(|v| serde_json::from_value::<Tunnel>(v.clone()).ok())
        .filter(in_range);
    // Step 2: the field is ours now, so it leaves the extras.
    match read {
        Some(tunnel) => {
            extras.remove(ROAD_TUNNEL_FIELD);
            tunnel
        }
        None => Tunnel::default(),
    }
}

/// Whether every size of `tunnel` is within its range.
fn in_range(tunnel: &Tunnel) -> bool {
    let sizes = [
        tunnel.wall_thickness_m,
        tunnel.roof_thickness_m,
        tunnel.side_gap_m,
    ];
    ROWS.iter()
        .zip(sizes)
        .all(|(row, size)| row.2.contains(&size))
}

impl Document {
    /// The tunnel built where the road passes under itself.
    #[must_use]
    pub fn road_tunnel(&self) -> Tunnel {
        self.road_tunnel
    }

    /// The bridge and the tunnel under it, as the preview draws them together.
    #[must_use]
    pub fn road_structure(&self) -> (Bridge, Tunnel) {
        (self.road_bridge, self.road_tunnel)
    }

    /// Sets the tunnel setting `name` (a name from [`road_tunnel_fields`]) to `value`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown name or a value out of range.
    pub fn set_road_tunnel_field(&mut self, name: &str, value: f64) -> Result<(), EditError> {
        // Step 1: the setting's row and range.
        let row = ROWS
            .iter()
            .position(|r| r.0 == name)
            .ok_or_else(|| EditError::BadField(format!("the tunnel has no setting `{name}`")))?;
        let range = ROWS[row].2;
        if !range.contains(&value) {
            return Err(EditError::BadField(format!(
                "{} must be from {} to {} m",
                ROWS[row].1,
                range.start(),
                range.end()
            )));
        }
        // Step 2: set it.
        let tunnel = &mut self.road_tunnel;
        *[
            &mut tunnel.wall_thickness_m,
            &mut tunnel.roof_thickness_m,
            &mut tunnel.side_gap_m,
        ][row] = value;
        Ok(())
    }

    /// Writes the settings into a save when they are not the default, so older saves
    /// and untouched tracks stay as they were.
    pub(super) fn write_road_tunnel(&self, save: &mut Map<String, Value>) {
        if self.road_tunnel != Tunnel::default()
            && let Ok(form) = serde_json::to_value(self.road_tunnel)
        {
            save.insert(ROAD_TUNNEL_FIELD.to_owned(), form);
        }
    }
}

#[cfg(test)]
mod tests;
