//! The export performance preset: which of the Track Polish presets (Low, Medium or
//! High) the Blender stage builds the track for. The names and the default are the
//! ones in `blender_plus/presets/presets.json`, which stays the only place that holds
//! the preset values (scatter density, LOD distances, budgets); a test keeps the two
//! lists equal. The choice is saved with the track as a track detail, so the Blender
//! Toolkit packet's save carries it to the Blender stage, which reads it from the
//! document's `meta.details` when no `--preset` is given.
//!
//! A track may also override five of the preset's numbers (custom overrides): the
//! most triangles, draw calls and materials, the scatter density and the LOD scale.
//! They are whole numbers saved by name; the Blender stage checks them again.
//! The car reserve that each preset holds back from the track's budget lives in the
//! preset file with the other values.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Save name of the preset in the track details.
pub const PERFORMANCE_PRESET_KEY: &str = "performancePreset";

/// The preset names, lightest first; the same as the preset file's keys.
pub const PRESET_NAMES: [&str; 3] = ["low", "medium", "high"];

/// The preset a track exports with until one is picked; the preset file's `default`.
pub const DEFAULT_PRESET: &str = "high";

/// Save name of the override table in the export's `meta.details`.
pub const OVERRIDES_KEY: &str = "performanceOverrides";

/// One custom override: its save name, label, hint and the whole numbers it may take.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverrideField {
    /// Save name, also the key in [`PerformanceOverrides`].
    pub name: &'static str,
    /// Label for the UI.
    pub label: &'static str,
    /// What the field means while it is empty.
    pub hint: &'static str,
    /// Smallest value.
    pub min: u32,
    /// Largest value.
    pub max: u32,
}

/// The five overrides, in the order the UI lists them. Scatter density and LOD scale
/// are whole percentages (100 is the preset's own value).
pub const OVERRIDE_FIELDS: [OverrideField; 5] = [
    OverrideField {
        name: "maxTriangles",
        label: "Max triangles",
        hint: "The preset's cap",
        min: 10_000,
        max: 20_000_000,
    },
    OverrideField {
        name: "maxDrawCalls",
        label: "Max draw calls",
        hint: "The preset's cap",
        min: 50,
        max: 20_000,
    },
    OverrideField {
        name: "maxMaterials",
        label: "Max materials",
        hint: "The preset's cap",
        min: 5,
        max: 1_000,
    },
    OverrideField {
        name: "scatterDensityPct",
        label: "Scatter density (%)",
        hint: "The preset's density",
        min: 1,
        max: 100,
    },
    OverrideField {
        name: "lodScalePct",
        label: "LOD scale (%)",
        hint: "100",
        min: 25,
        max: 400,
    },
];

/// Why an override could not be set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverrideError {
    /// There is no override with this name.
    Unknown(String),
    /// The text is not a whole number within the field's range.
    OutOfRange(&'static str, u32, u32),
}

impl std::fmt::Display for OverrideError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unknown(name) => write!(f, "there is no override `{name}`"),
            Self::OutOfRange(label, min, max) => {
                write!(f, "{label} is a whole number from {min} to {max}")
            }
        }
    }
}

impl std::error::Error for OverrideError {}

/// The overrides a track sets; a name that is absent keeps the preset's own value.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PerformanceOverrides(BTreeMap<String, u32>);

/// The field called `name`, if it is one of [`OVERRIDE_FIELDS`].
#[must_use]
pub fn override_field(name: &str) -> Option<&'static OverrideField> {
    OVERRIDE_FIELDS.iter().find(|f| f.name == name)
}

impl PerformanceOverrides {
    /// The override `name` as the UI shows it: its number, or empty when not set.
    ///
    /// # Errors
    /// [`OverrideError::Unknown`] for a name that is not in [`OVERRIDE_FIELDS`].
    pub fn get(&self, name: &str) -> Result<String, OverrideError> {
        override_field(name).ok_or_else(|| OverrideError::Unknown(name.to_owned()))?;
        Ok(self.0.get(name).map_or_else(String::new, u32::to_string))
    }

    /// Sets the override `name` to the whole number in `text`; empty clears it. Nothing
    /// changes on an error.
    ///
    /// # Errors
    /// [`OverrideError`] for an unknown name or a number outside the field's range.
    pub fn set(&mut self, name: &str, text: &str) -> Result<(), OverrideError> {
        let field = override_field(name).ok_or_else(|| OverrideError::Unknown(name.to_owned()))?;
        let text = text.trim();
        if text.is_empty() {
            self.0.remove(name);
            return Ok(());
        }
        let bad = || OverrideError::OutOfRange(field.label, field.min, field.max);
        let value: u32 = text.parse().map_err(|_| bad())?;
        if !(field.min..=field.max).contains(&value) {
            return Err(bad());
        }
        self.0.insert(name.to_owned(), value);
        Ok(())
    }

    /// True when no override is set.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// The name of the preset that `text` spells (any letter case, spaces trimmed), or
/// `None` when it is not one of [`PRESET_NAMES`].
#[must_use]
pub fn parse_preset(text: &str) -> Option<&'static str> {
    // Step 1: compare without case or edge spaces.
    let wanted = text.trim();
    // Step 2: hand back the listed name, which lives for the whole program.
    PRESET_NAMES
        .into_iter()
        .find(|name| name.eq_ignore_ascii_case(wanted))
}

pub mod reserve;

#[cfg(test)]
mod tests;
