//! What a performance preset holds back for the cars, and what the track may use.
//!
//! The numbers stay in `blender_plus/presets/presets.json` (the one place that holds
//! them); this module reads that file at build time, so the editor can show the same
//! track budget the Blender stage enforces: the preset's budget, or the track's own
//! override of it, less the car reserve for a full grid. An export over that budget is
//! reduced automatically (Track Polish `build/reduce.py`).

use serde_json::Value;

use super::{PRESET_NAMES, PerformanceOverrides};

/// The preset file Track Polish reads, as text.
const PRESET_FILE: &str = include_str!("../../../../blender_plus/presets/presets.json");

/// Digits between thousands separators.
const DIGIT_GROUP: usize = 3;

/// The counts a car reserve and a track budget are made of, in display order: the
/// file's key, the label, and the override that replaces the preset's cap (if any).
const COUNTS: [(&str, &str, &str); 3] = [
    ("drawnTriangles", "triangles", "maxTriangles"),
    ("drawCalls", "draw calls", "maxDrawCalls"),
    ("materials", "materials", "maxMaterials"),
];

/// One count of a preset: the cap, what the cars hold back and what is left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CountBudget {
    /// The label shown ("draw calls").
    pub label: &'static str,
    /// The whole cap: the preset's, or the track's override of it.
    pub cap: u64,
    /// What the cars of a full grid take from the cap.
    pub reserve: u64,
}

impl CountBudget {
    /// What the track itself may use: the cap less the reserve, never below zero.
    #[must_use]
    pub fn track(&self) -> u64 {
        self.cap.saturating_sub(self.reserve)
    }

    /// True when the reserve takes the whole cap, so no track could fit.
    #[must_use]
    pub fn swallowed(&self) -> bool {
        self.cap <= self.reserve
    }
}

/// The track budget of the preset `name` with the track's `overrides` applied, one
/// entry per count (triangles, draw calls, materials), or `None` for an unknown preset.
#[must_use]
pub fn track_budget(name: &str, overrides: &PerformanceOverrides) -> Option<Vec<CountBudget>> {
    // Step 1: the preset's entry in the file.
    let file: Value = serde_json::from_str(PRESET_FILE).ok()?;
    let preset = PRESET_NAMES
        .contains(&name)
        .then(|| &file["presets"][name])?;
    // Step 2: each count's cap (an override wins) and reserve.
    COUNTS
        .iter()
        .map(|&(key, label, override_name)| {
            let preset_cap = preset["budgets"][key].as_u64()?;
            let held = overrides.get(override_name).ok()?.parse().ok();
            Some(CountBudget {
                label,
                cap: held.unwrap_or(preset_cap),
                reserve: preset["carReserve"][key].as_u64()?,
            })
        })
        .collect()
}

/// `value` with a comma between each group of three digits (`1,234,567`).
#[must_use]
pub fn grouped(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / DIGIT_GROUP);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(DIGIT_GROUP) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// The line the editor shows under the overrides: what the track may use of each count
/// after the cars' reserve, and a warning for a cap the reserve swallows. `None` for an
/// unknown preset.
#[must_use]
pub fn budget_summary(name: &str, overrides: &PerformanceOverrides) -> Option<String> {
    let counts = track_budget(name, overrides)?;
    let parts: Vec<String> = counts
        .iter()
        .map(|c| format!("{} {}", grouped(c.track()), c.label))
        .collect();
    let mut text = format!(
        "The track may use {} (the cap less what the cars of a full grid take). \
         An export over this is reduced to fit: draw calls, materials and far detail first.",
        parts.join(", ")
    );
    // Step 3: say so when a cap leaves nothing for the track.
    for count in counts.iter().filter(|c| c.swallowed()) {
        text.extend([
            " The ",
            count.label,
            " cap of ",
            &grouped(count.cap),
            " is all taken by the cars (",
            &grouped(count.reserve),
            ").",
        ]);
    }
    Some(text)
}

#[cfg(test)]
mod tests;
