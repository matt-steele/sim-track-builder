//! Writing a whole track folder: every file AC needs, built in memory,
//! checked by re-reading them, then written to disk.
//!
//! Folder layout follows the Mugello reference: `<id>.kn5`, `models.ini`,
//! `data/surfaces.ini`, `data/map.ini`, `data/cameras.ini`, `ai/fast_lane.ai`, `ui/ui_track.json`,
//! `ui/outline.png`, `ui/preview.png` and `map.png`.

mod cameras;
mod error;
mod files;
mod paths;
mod prepare;
mod render;
mod textures;
mod verify;
mod write;

pub use cameras::{CAMERA_SET_NAME, CameraPlan, plan_cameras};
pub use error::ExportError;
pub use files::{
    DEFAULT_TEXTURE_SIDE, ExportSpec, PitAi, TrackFile, TrackFiles, build_track_files,
    build_track_files_with_ai,
};
pub use paths::PIT_LANE;
pub use prepare::{StartAt, prepare_line};
pub use render::{Bounds, MapView, draw_track};
pub use textures::{MAX_CACHED_SIDE, SurfaceTexture, encoded, surface_texture};
pub use verify::verify;
pub use write::write_files;
