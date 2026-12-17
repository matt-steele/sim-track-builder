//! Writing a whole track folder: every file AC needs, built in memory,
//! checked by re-reading them, then written to disk.
//!
//! Folder layout follows the Mugello reference: `<id>.kn5`, `models.ini`,
//! `data/surfaces.ini`, `data/map.ini`, `ai/fast_lane.ai`, `ui/ui_track.json`,
//! `ui/outline.png`, `ui/preview.png` and `map.png`.

mod blender_packet;
mod budget;
mod error;
mod files;
mod intermediate;
mod land_layers;
mod paths;
mod prepare;
mod preview;
mod render;
mod textures;
mod verify;
mod write;

pub use blender_packet::{
    DOCUMENT_SUFFIX, PACKET_FOLDER_SUFFIX, README_NAME, SAVE_SUFFIX, SUMS_NAME, ZIP_SUFFIX,
    packet_files, readme_text, schema_name, sha256_hex, sums_text, write_packet, zip_files,
};
pub use budget::{DEFAULT_TEXTURE_BUDGET_BYTES, fit_side, texture_bytes};
pub use error::ExportError;
pub use files::{
    DEFAULT_TEXTURE_SIDE, ExportSpec, MAX_TEXTURE_SIDE, MIN_TEXTURE_SIDE, PitAi, TrackFile,
    TrackFiles, build_track_files, build_track_files_with_ai, build_track_files_with_macro,
    road_textures,
};
pub use intermediate::{
    AERIAL_SUFFIX, HEIGHT_TOLERANCE_M, HEIGHTMAP_FILE, HEIGHTMAP_FORMAT, Intermediate,
    PHYSICS_PATTERN, SCHEMA_NAME, SCHEMA_VERSION, intermediate, is_physics_name,
};
pub use paths::PIT_LANE;
pub use prepare::{StartAt, lap_start, prepare_line};
pub use preview::draw_preview;
pub use render::{Bounds, MapView, draw_track};
pub use textures::{
    MAX_CACHED_SIDE, SurfaceTexture, encoded, encoded_for, kerb_texture, kerb_texture_for,
    land_macro, layer_textures, layer_textures_for, prepare_textures, prepare_textures_for,
    road_macro, surface_texture, surface_texture_for,
};
pub use verify::verify;
pub use write::write_files;
