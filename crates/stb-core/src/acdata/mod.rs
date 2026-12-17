//! The small AC data files that sit beside the `.kn5`: `models.ini`,
//! `data/surfaces.ini`, `data/map.ini`, `data/lighting.ini`, `data/overlays.ini`,
//! `ui/ui_track.json` and `ai/fast_lane.ai`.
//!
//! Text files use Windows line endings (CRLF) like every file in the Mugello reference.

mod ai;
mod error;
mod ini;
mod lighting;
mod map;
mod overlays;
mod sections;
mod surfaces;
mod ui;

pub use ai::{
    AiError, AiParams, AiPoint, Ends, GRAVITY, IDEAL_VERSION, SpeedLimit, fast_lane_points,
    ideal_stretch, racing_line_points, read_fast_lane, run_out_m, run_points, write_fast_lane,
    write_ideal_line, write_pit_lane, write_racing_line, write_run,
};
pub use error::DataError;
pub use ini::{IniWriter, models_ini};
pub use lighting::lighting_ini;
pub use map::{MapPlacement, map_ini};
pub use overlays::{
    CHECKPOINT_HEIGHT_M, CHECKPOINT_RAISE_M, CHECKPOINT_WIDTH_M, Checkpoint, overlays_ini,
};
pub use sections::{LapSection, sections_ini};
pub use surfaces::{SurfaceDef, surface_def, surfaces_ini};
pub use ui::{Run, TrackInfo, ui_track_json};
