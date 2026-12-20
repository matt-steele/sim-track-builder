//! The top-down layout editor's model (VIZ-12): the element list with stable ids,
//! every edit the editor offers (add, insert, remove, change type, set a field,
//! widths, close the loop (or auto-close it), rotate, racing line points, elevation points, profile
//! slices, off-track areas, land terrain points, kerbs, walls, tree bands, sector lines, the grid and pit boxes), undo and redo, `.stbtrack` files and the
//! built-in presets. Engine-free, so the Godot app is a thin view over it.
//!
//! Every successful edit rebuilds the layout at once, so the preview and the
//! export always show the current document (live editing).

mod anchor;
mod arrange;
mod auto_close;
mod auto_place;
mod blender;
mod camera_markers;
mod camera_paths;
mod corner_names;
mod custom_assets;
mod decor_images;
mod details;
mod document;
mod document_ids;
mod drive;
mod edge_lines;
mod edit_error;
mod element;
mod elevation;
mod elevation_edit;
mod elevation_fit;
mod elevation_state;
mod export;
mod fields;
mod file;
mod free_wall;
mod free_wall_state;
mod generated;
mod grid;
mod grid_edit;
mod grid_fields;
mod ground_material;
mod history;
mod kerb_preset;
mod kerb_state;
mod kerbs;
mod land_blend;
mod land_export;
mod land_shape;
mod line_edits;
mod line_state;
mod patch;
mod photo;
mod photo_state;
mod pit_fields;
mod pit_lane;
mod pit_points;
mod pit_state;
mod pivot;
mod point_to_point;
mod presets;
mod problems;
mod profile;
mod profile_apply;
mod profile_edit;
mod profile_state;
mod reverse;
mod reverse_line;
mod road3d;
mod road_bridge;
mod road_tunnel;
mod runoff;
mod runoff_band;
mod runoff_defaults;
mod runoff_draw;
mod runoff_edit;
mod runoff_fields;
mod runoff_simplify;
mod runoff_state;
mod runs;
mod sector_follow;
mod sector_state;
mod sectors;
mod sky;
mod start;
mod start_auto;
mod start_marks;
mod start_pit;
mod start_run;
mod state;
mod structure_model;
mod structure_state;
mod structures;
mod terrain;
mod terrain_curve_state;
mod terrain_curves;
mod terrain_field_maps;
mod terrain_import;
mod terrain_import_state;
mod terrain_relief;
mod terrain_state;
mod timing_line;
mod trace;
mod trace_pit;
mod tree_scatter;
mod tree_state;
mod trees;
mod trim;
mod trim_state;
mod wall;
mod wall_export;
mod wall_point;
mod wall_state;
mod wear;

pub use anchor::{ANCHOR_POINTS_PER_ELEMENT, Anchor};
pub use auto_close::{AUTO_CLOSE_REFUSAL, AutoCloseReport};
pub use blender::BlenderPacket;
pub use corner_names::{CORNER_NAMES_FIELD, MAX_CORNER_NAME_CHARS, clean_corner_name};
pub use custom_assets::ASSETS_FIELD;
pub use decor_images::IMAGES_FIELD;
pub use details::DETAILS_FIELD;
pub use document::{Document, EditError, FileMeta, MIN_ELEMENTS};
pub use edge_lines::{EDGE_LINES_DEFAULT, EDGE_LINES_FIELD};
pub use element::{DEFAULT_WIDTH_M, ElementKind, kind_of, new_element};
pub use elevation::{ELEVATION_FIELD, ElevationPoint, ends_for, lap_s, resolve};
pub use elevation_edit::{Edge, MAX_ELEVATION_M, MIN_POINT_GAP_M};
pub use elevation_fit::FitOutcome;
pub use export::{BuiltTrack, ExportDetail, SOURCE_EXTENSION};
pub use fields::{
    ALL_WIDTHS_FIELD, Control, FieldInfo, LENGTH_FIELD, ROTATION_FIELD, fields_of, layout_fields,
    length_is_auto,
};
pub use file::{OpenError, open_file};
pub use free_wall::FREE_WALL_FIELD;
pub use grid::{GRID_FIELD, GRID_SETTINGS};
pub use grid_fields::{GridFieldGroup, grid_fields};
pub use ground_material::{GROUND_COLOUR_FIELD, GROUND_MATERIAL_FIELD};
pub use history::{HISTORY_LIMIT, History, MERGE_WINDOW_MS};
pub use kerbs::{KERBS_FIELD, KerbEnd};
pub use land_blend::LAND_BLEND_FIELD;
pub use land_shape::{LAND_SHAPE_FIELD, LandShapes};
pub use line_edits::LineEdits;
pub use photo::{BackgroundPhoto, PHOTO_FIELD};
pub use pit_fields::{PitFieldGroup, pit_fields};
pub use pit_lane::PIT_LANE_FIELD;
pub use pit_points::{PIT_SETTINGS, PitPlace};
pub use point_to_point::POINT_TO_POINT_FIELD;
pub use presets::{PRESET_COUNT, open_preset};
pub use problems::{Problem, ProblemKind};
pub use profile::{
    DEFAULT_PROFILE_FIELD, PROFILE_FIELD, ProfileShape, ProfileSlice, resolve_slices,
};
pub use profile_apply::MAX_RAMP_M;
pub use profile_edit::MIN_SLICE_GAP_M;
pub use reverse::reversed_element;
pub use reverse_line::{HANDLE_MATCH_M, mirrored_kind};
pub use road_bridge::{ROAD_BRIDGE_FIELD, road_bridge_fields};
pub use road_tunnel::{ROAD_TUNNEL_FIELD, is_tunnel_field, road_tunnel_fields};
pub use road3d::{LapSpan, PREVIEW_STEP_M};
pub use runoff::RUNOFF_FIELD;
pub use runoff_edit::{AREA_ID_PREFIX, AreaEnd, MAX_AREA_NAME_CHARS};
pub use runoff_fields::{
    HEIGHT_OFFSET_FIELD, OFFSET_FIELD, OFFSET_STEP_M, SURFACE_FIELD, WIDTH_FIELD, area_fields,
    point_fields,
};
pub use runs::{KINK_MAX_DEG, Run, kink_deg, run_holding, runs};
pub use sectors::SECTOR_LINES_FIELD;
pub use sky::SKY_FIELD;
pub use start::{START_FIELD, START_LINE_FIELD};
pub use start_marks::StartMarks;
pub use start_pit::PIT_FAR_M;
pub use state::Editor;
pub use structures::{DECOR_FIELD, LEGACY_STRUCTURES_FIELD, StructureField};
pub use terrain::TERRAIN_FIELD;
pub use terrain_curves::TERRAIN_CURVES_FIELD;
pub use terrain_field_maps::{FIELD_MARGIN_M, FIELD_SPACING_M};
pub use terrain_import::IMPORT_FIELD;
pub use terrain_import_state::GroundImport;
pub use terrain_relief::RELIEF_FIELD;
pub use timing_line::TIMING_LINE_FIELD;
pub use trace::{PitOutcome, TRACE_TOO_SIMPLE, TraceReport};
pub use tree_scatter::BandTrees;
pub use trees::{BandEnd, TREE_BANDS_FIELD, TreeRule};
pub use trim::EDGE_TRIM_FIELD;
pub use wall::{WALL_FIELD, WallEnd};
pub use wear::LandMacro;
