//! Pit lanes (tracker T-039): a body made of ordinary elements beside the main
//! track, an entry and an exit that blend it into the track on either side, the
//! pit boxes and the speed limit zone.
//!
//! This module holds the description the user edits, its checks, the built lane
//! ([`build_pit`]), and the lane made ready for export ([`pit_export`]): its `PIT`
//! road, `AC_PIT_n` boxes and `ai/pit_lane.ai` line.

mod assemble;
mod blend;
mod box_layout;
mod bridge;
mod build;
mod check;
mod crossing;
mod defaults;
mod ends;
mod export;
mod fitted;
mod flare;
mod markings;
mod paint;
mod place;
mod reverse;
mod shape;
mod side;
mod spec;
mod structure;
mod taper_limit;
#[cfg(test)]
pub(crate) mod test_support;
mod tunnel;

pub use assemble::build_pit;
pub use blend::{BLEND_STEP_M, blend_curve, locate_on_blend, min_radius_m, pushed};
pub use box_layout::{
    ACTIVE_COLUMNS, COLUMN_SHARES, DEFAULT_COLUMNS, MAX_COLUMNS, MIN_BOX_GAP_M, box_corners,
    boxes_in_rows, column_of, column_pitch_share, column_share, row_of, rows_used,
};
pub use bridge::{
    ABUTMENT_RANGE_M, Bridge, DECK_THICKNESS_RANGE_M, DEFAULT_ABUTMENT_M, DEFAULT_DECK_THICKNESS_M,
    DEFAULT_PARAPET_HEIGHT_M, DEFAULT_PIER_SPACING_M, DEFAULT_PIER_WIDTH_M, PARAPET_HEIGHT_RANGE_M,
    PIER_SPACING_RANGE_M, PIER_WIDTH_RANGE_M,
};
pub use build::{MIN_BLEND_RADIUS_M, MOUTH_TIP_HALF_M, PIT_STEP_M, merge_tip_half_m, wrap_angle};
pub use ends::{BlendEnds, blend_ends};
pub use export::{
    AI_LEAD_M, Ground, KMH_PER_MS, PIT_LIFT_M, PitExport, PitExportError, PitGround, pit_export,
    pit_lane_scene,
};
pub use fitted::{BLEND_RADIUS_M, MAX_KINK_DEG, mirrored, straight_run};
pub use markings::{
    BOX_LENGTH_RANGE_M, BOX_WIDTH_RANGE_M, DEFAULT_BOX_LENGTH_M, DEFAULT_BOX_WIDTH_M,
    DEFAULT_HOT_LANE_M, DEFAULT_LINE_WIDTH_M, DEFAULT_SECONDARY_LANE_M, LINE_WIDTH_RANGE_M,
    MARKING_LANE_RANGE_M, PitMarkings,
};
pub use paint::{PAINT_LIFT_M, Paint, PaintQuad, PitPaint, pit_paint};
pub use place::{beside_track, station_of, track_at_wrapped};
pub use reverse::{PitReverseError, reversed_pit};
pub use shape::{PitBox, PitPart, PitSample, PitShape, PitShapeError, PitWarning};
pub use structure::{
    BEAM_TILE_M, Beam, MIN_HEADROOM_M, Part, PitStructure, Section, StructureLane, beam_meshes,
    bridge_beams, road_beams, span_beams, tunnel_beams, tunnel_spec,
};
pub use tunnel::{
    DEFAULT_ROOF_THICKNESS_M, DEFAULT_SIDE_GAP_M, DEFAULT_WALL_THICKNESS_M, ROOF_THICKNESS_RANGE_M,
    SIDE_GAP_RANGE_M, Tunnel, WALL_THICKNESS_RANGE_M,
};

pub use check::{
    ALONG_RANGE, AREA_OFFSET_RANGE_M, AREA_TAPER_RANGE_M, BLEND_OFFSET_RANGE_M,
    BOX_SPACING_RANGE_M, CLEARANCE_MARGIN_M, CLEARANCE_RANGE_M, CLEARANCE_STEP_M,
    FIRST_BOX_RANGE_M, FLARE_RANGE_M, FRACTION_RANGE, GAP_RANGE_M, HEADING_RANGE_DEG,
    LEAVE_RANGE_DEG, LIMITER_RANGE_M, MAX_MERGE_TAPER_M, MAX_PIT_ELEMENTS, MIN_BOXES,
    MIN_CROSSOVER_CLEARANCE_M, PitError, SPEED_RANGE_KMH, TAPER_RANGE_M,
};
pub use crossing::{
    CROSSING_MARGIN_M, Crossing, MAX_RAMP_GRADE, RAMP_EASE_FACTOR, find_crossings, ramp_length_m,
};
pub use defaults::{
    DEFAULT_AREA_OFFSET_M, DEFAULT_AREA_TAPER_M, DEFAULT_BOX_SPACING_M,
    DEFAULT_CROSSING_CLEARANCE_M, DEFAULT_FIRST_BOX_M, DEFAULT_FLARE_M, DEFAULT_GAP_M,
    DEFAULT_LEAVE_DEG, DEFAULT_LIMITER_END_M, DEFAULT_LIMITER_START_M, DEFAULT_PIT_WIDTH_M,
    DEFAULT_SPEED_KMH, DEFAULT_TAPER_M, FIRST_PIT_ELEMENT_ID, PIT_ELEMENT_ID_PREFIX, inside_side,
};
pub use spec::{
    BlendPoint, BodyAnchor, Limiter, Merge, PitBoxes, PitElement, PitEnd, PitLaneSpec, Side,
    TrackPoint,
};
