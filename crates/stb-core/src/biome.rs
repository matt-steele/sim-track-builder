//! The track's biome (T-289): which look and scatter pack the export dresses the land
//! with. `Auto` keeps the old behaviour (the pack is inferred from the track's tags,
//! then its land cover, then the Temperate default); a named biome overrides all three
//! in every export path. The names are the region names of the scatter packs in
//! `blender_plus/assets/packs`; a test keeps the two lists equal.
//!
//! The choice is saved with the track as a track detail. Auto is saved as nothing, so
//! tracks made before the choice existed are unchanged. A save that names a biome this
//! build has no pack for (for example Arctic) still opens: the name is kept as it is, the
//! export treats it as Auto, and the UI shows a notice.

/// Save name of the biome in the track details.
pub const BIOME_KEY: &str = "biome";

/// The biomes a track can pick, in the order the picker lists them.
pub const BIOME_NAMES: [&str; 4] = ["arid", "temperate", "forest", "tropical"];

/// The text that stands for "pick it from the tags and land cover"; also what is saved.
pub const AUTO_BIOME: &str = "";

/// Label of the Auto entry in the picker.
pub const AUTO_LABEL: &str = "Auto";

/// Hint under the picker saying what Auto does.
pub const AUTO_HINT: &str =
    "Auto picks the look from the track's tags, then the land around the road.";

/// The biome `text` names, in its canonical lower-case form; `None` when it is not one.
/// Empty text is not a biome (it is [`AUTO_BIOME`]).
#[must_use]
pub fn parse_biome(text: &str) -> Option<&'static str> {
    let wanted = text.trim();
    BIOME_NAMES
        .iter()
        .copied()
        .find(|name| name.eq_ignore_ascii_case(wanted))
}

/// True when `saved` names a biome that this build has no pack for, so the picker has
/// to say so. Auto and the listed biomes are supported.
#[must_use]
pub fn is_unsupported(saved: &str) -> bool {
    !saved.is_empty() && parse_biome(saved).is_none()
}

/// The sentence the UI shows when a save carries the unsupported biome `saved`.
#[must_use]
pub fn unsupported_notice(saved: &str) -> String {
    format!(
        "This track was saved with the \"{saved}\" biome, which has no pack yet. Exports use Auto until you pick one."
    )
}

#[cfg(test)]
mod tests;
