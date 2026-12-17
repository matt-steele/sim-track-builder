//! Where each file sits in the track folder, defined once for the builder and the checker.

/// Extension of the track model.
pub(super) const KN5_EXTENSION: &str = "kn5";
/// Model list.
pub(super) const MODELS_INI: &str = "models.ini";
/// Surface definitions.
pub(super) const SURFACES_INI: &str = "data/surfaces.ini";
/// Map placement.
pub(super) const MAP_INI: &str = "data/map.ini";
/// The sun's path (T-SKY).
pub(super) const LIGHTING_INI: &str = "data/lighting.ini";
/// The hotlap challenge's checkpoints (T-193).
pub(super) const OVERLAYS_INI: &str = "data/overlays.ini";
/// The line the hotlap challenge times the run against (T-193).
pub(super) const IDEAL_LINE: &str = "data/ideal_line.ai";
/// The named parts of the lap, written when the track has named corners.
pub(super) const SECTIONS_INI: &str = "data/sections.ini";
/// The AI line.
pub(super) const FAST_LANE: &str = "ai/fast_lane.ai";
/// The AI line through the pits, written when the track has a pit lane.
pub const PIT_LANE: &str = "ai/pit_lane.ai";
/// Track picker details.
pub(super) const UI_JSON: &str = "ui/ui_track.json";
/// Outline image for the track picker.
pub(super) const OUTLINE_PNG: &str = "ui/outline.png";
/// Preview image for the track picker.
pub(super) const PREVIEW_PNG: &str = "ui/preview.png";
/// The in-game map.
pub(super) const MAP_PNG: &str = "map.png";

/// Every file besides the `.kn5`.
pub(super) const REQUIRED_FILES: [&str; 11] = [
    MODELS_INI,
    SURFACES_INI,
    MAP_INI,
    LIGHTING_INI,
    OVERLAYS_INI,
    IDEAL_LINE,
    FAST_LANE,
    UI_JSON,
    OUTLINE_PNG,
    PREVIEW_PNG,
    MAP_PNG,
];
/// The images, which must decode.
pub(super) const IMAGES: [&str; 3] = [OUTLINE_PNG, PREVIEW_PNG, MAP_PNG];
