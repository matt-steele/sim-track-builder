//! The export performance preset: which of the Track Polish presets (Low, Medium or
//! High) the Blender stage builds the track for. The names and the default are the
//! ones in `blender_plus/presets/presets.json`, which stays the only place that holds
//! the preset values (scatter density, LOD distances, budgets); a test keeps the two
//! lists equal. The choice is saved with the track as a track detail, so the Blender
//! Toolkit packet's save carries it to the Blender stage (`stb-plus export --preset`).

/// Save name of the preset in the track details.
pub const PERFORMANCE_PRESET_KEY: &str = "performancePreset";

/// The preset names, lightest first; the same as the preset file's keys.
pub const PRESET_NAMES: [&str; 3] = ["low", "medium", "high"];

/// The preset a track exports with until one is picked; the preset file's `default`.
pub const DEFAULT_PRESET: &str = "high";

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

#[cfg(test)]
mod tests;
