//! The small AC data files that sit beside the `.kn5`: `models.ini`,
//! `data/surfaces.ini`, `data/map.ini`, `data/cameras.ini`, `ui/ui_track.json` and `ai/fast_lane.ai`.
//!
//! Text files use Windows line endings (CRLF) like every file in the Mugello reference.

mod ai;
mod cameras;
mod error;
mod ini;
mod map;
mod surfaces;
mod ui;

pub use ai::{
    AiError, AiParams, AiPoint, Ends, SpeedLimit, read_fast_lane, write_fast_lane, write_pit_lane,
};
pub use cameras::{CameraView, cameras_ini};
pub use error::DataError;
pub use ini::{IniWriter, models_ini};
pub use map::{MapPlacement, map_ini};
pub use surfaces::{SurfaceDef, surface_def, surfaces_ini};
pub use ui::{Run, TrackInfo, ui_track_json};
