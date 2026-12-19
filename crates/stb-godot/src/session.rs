//! The editing session behind the Godot UI (VIZ-12): the layout editor, a preview
//! of its layout, files and export. Plain Rust with no Godot types, so it is fully
//! unit tested; `lib.rs` only converts types and forwards calls here.
//!
//! Every edit rebuilds the layout at once, so the preview and export are always live.

mod arrange;
mod auto_close;
mod check;
mod corner_names;
mod describe;
mod details;
mod direction;
mod drive;
mod edge_lines;
mod elevation;
mod elevation_drag;
mod elevation_section;
mod files;
mod grid;
mod grid_edit;
mod ground_import;
mod ground_material;
mod kerb;
mod land;
mod land_curve;
mod line;
mod photo;
mod pit;
mod pit_edit;
mod pit_start;
mod preview;
mod preview_roads;
mod problems;
mod profile;
mod profile_apply;
mod profile_shape;
mod road_bridge;
mod runoff;
mod runoff_3d;
mod runoff_band;
mod runoff_draw;
mod runoff_edit;
mod saved;
mod sector;
mod sky;
mod start;
mod structures;
mod terrain_fit;
mod timing_line;
mod trace;
mod tree_edit;
mod trees;
mod user_presets;
mod wall;
mod wall_edit;
mod wall_follow;
mod wall_point;

use std::time::Instant;

use serde_json::Value;
use stb_core::editor::{
    ALL_WIDTHS_FIELD, Editor, ElementKind, FieldInfo, ROTATION_FIELD, fields_of, layout_fields,
    length_is_auto,
};

pub use details::DetailRow;
pub use elevation::{EDGE_BOTH, EDGE_LEFT_NAME, EDGE_RIGHT_NAME, ElevationView, ROAD_GRACE_M};
pub use elevation_drag::PART_SLIDE;
pub use elevation_section::{ElementSpan, SectionSample};
pub use files::{ExportJob, ExportKind, ExportReport};
pub use grid::{GRID_GROUP, PITS_GROUP};
pub use ground_import::{GroundShade, GroundView, ground_rect, ground_shade, ground_view};
pub use kerb::{KerbView, NEW_KERB_HALF_M, OUTLINE_STEP_M, side_name};
pub use land::{LandPointView, NEW_POINT_HEIGHT_M};
pub use land_curve::LandCurveView;
pub use line::HandleView;
pub use photo::{PHOTO_MOVE, PHOTO_SCALE, PHOTO_TURN, PhotoView};
pub use pit::{
    BLEND_ADD_RADIUS_M, BODY_HANDLE, ENTRY_HANDLE, EXIT_HANDLE, PitHandleView, PitView, pit_end,
};
pub use preview::{EDGE_CENTRE, EDGE_LEFT, EDGE_RIGHT, Edge, EndMarker};
pub use problems::{ProblemView, with_places};
pub use profile::{FallSample, SLICE_GRACE_M, SliceView};
pub use profile_shape::PIVOT_NAMES;
pub use runoff::{
    AREA_HANDLE_SEPARATOR, AreaHandleInfo, AreaHandleView, AreaView, END_PART, KIND_ANCHOR,
    KIND_POINT, START_PART,
};
pub use runoff_3d::{AREA_MESH_VERTEX_LIMIT, AREA_PREVIEW_LIFT_M, AreaKnobView, AreaMeshView};
pub use runoff_band::{BAND_DEFAULTS, BandDefaults};
pub use runoff_edit::{NEW_AREA_HALF_SPAN_M, NEW_AREA_MIN_OUT_M, POINT_ADD_RADIUS_M};
pub use sector::SectorView;
pub use start::{LineView, SlotView, StartView};
pub use structures::StructureView;
pub use terrain_fit::FitReport;
pub use timing_line::TimingLineView;
pub use trees::{BAND_OUTLINE_STEP_M, TreeBandView};
pub use wall::{WALL_END, WALL_HANDLE_SEPARATOR, WALL_START, WallView};
pub use wall_follow::WallFollow;

/// An error as the text the UI shows.
pub(crate) fn describe_error(error: impl std::fmt::Display) -> String {
    error.to_string()
}

/// The element kind with a UI name.
pub(crate) fn kind(name: &str) -> Result<ElementKind, String> {
    ElementKind::from_name(name).ok_or_else(|| format!("unknown element type `{name}`"))
}

/// The track being edited.
#[derive(Debug, Clone)]
pub struct Session {
    /// The editor holding the document, layout, undo history and selection.
    editor: Editor,
    /// When the session began; edits are timed from it so drags merge into one undo step.
    started: Instant,
    /// The elevation point being dragged in the 3D preview, if any.
    elevation_drag: Option<elevation_drag::ElevationDrag>,
    /// The area point whose height is being dragged in the 3D preview, if any, and its handle id.
    runoff_drag: Option<runoff_3d::RunoffDrag>,
    /// See `runoff_drag`; empty with no drag.
    runoff_drag_id: String,
    /// The background photo handle being dragged on the map, if any.
    photo_drag: Option<photo::PhotoDrag>,
    /// The cross-section last copied from a profile slice, ready to paste onto another.
    profile_clipboard: Option<stb_core::editor::ProfileShape>,
    /// The user's saved profile and kerb presets and their file; see `session::user_presets`.
    presets: user_presets::PresetStore,
    /// The document as it was last opened or saved, to tell whether there are unsaved
    /// edits (U-28); see `session::saved`.
    saved: stb_core::editor::Document,
    /// The 3D preview's ground under the drivable areas, kept while the areas'
    /// outlines stay the same (T-162); see `session::runoff_3d`.
    area_ground: runoff_3d::AreaGround,
    /// The 3D preview's pit lane, kept while the document is the same (T-163).
    pit_scene: crate::memo::Memo<stb_core::editor::Document, Option<stb_core::scene::PitScene>>,
    /// Every tree band's trees (T-043), kept while the document is the same.
    band_trees: crate::memo::Memo<stb_core::editor::Document, Vec<stb_core::editor::BandTrees>>,
    /// Each terrain curve's smooth line, kept while its points stay the same.
    curve_lines: land_curve::CurveLines,
}

impl Default for Session {
    /// A session holding the starting layout.
    fn default() -> Self {
        Self {
            editor: Editor::default(),
            started: Instant::now(),
            elevation_drag: None,
            runoff_drag: None,
            runoff_drag_id: String::new(),
            photo_drag: None,
            profile_clipboard: None,
            presets: user_presets::PresetStore::default(),
            saved: stb_core::editor::Document::default(),
            area_ground: runoff_3d::AreaGround::default(),
            pit_scene: crate::memo::Memo::default(),
            band_trees: crate::memo::Memo::default(),
            curve_lines: land_curve::CurveLines::default(),
        }
    }
}

impl Session {
    /// The editor, for read-only queries.
    #[must_use]
    pub fn editor(&self) -> &Editor {
        &self.editor
    }

    /// Milliseconds since the session began.
    fn now(&self) -> u64 {
        u64::try_from(self.started.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    /// The element type names, in the order the add menus list them.
    #[must_use]
    pub fn kind_names() -> Vec<&'static str> {
        ElementKind::ALL.iter().map(|k| k.name()).collect()
    }

    /// Adds an element of type `kind` at the open end and selects it.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn append(&mut self, kind_name: &str) -> Result<(), String> {
        let now = self.now();
        self.editor
            .append(kind(kind_name)?, now)
            .map_err(describe_error)
    }

    /// Adds an element before the first and selects it.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn prepend(&mut self, kind_name: &str) -> Result<(), String> {
        let now = self.now();
        self.editor
            .prepend(kind(kind_name)?, now)
            .map_err(describe_error)
    }

    /// Inserts an element at the seam before `index` and selects it.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn insert(&mut self, kind_name: &str, index: usize) -> Result<(), String> {
        let now = self.now();
        self.editor
            .insert(kind(kind_name)?, index, now)
            .map_err(describe_error)
    }

    /// Removes the element at `index`.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn remove(&mut self, index: usize) -> Result<(), String> {
        let now = self.now();
        self.editor.remove(index, now).map_err(describe_error)
    }

    /// Changes the type of the element at `index`.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn change_kind(&mut self, index: usize, kind_name: &str) -> Result<(), String> {
        let now = self.now();
        self.editor
            .change_kind(index, kind(kind_name)?, now)
            .map_err(describe_error)
    }

    /// Sets one field of an element by its save name; `null` makes a length automatic.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn set_field(&mut self, index: usize, name: &str, value: Value) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_field(index, name, value, now)
            .map_err(describe_error)
    }

    /// Sets every element's width, metres.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn set_all_widths(&mut self, width_m: f64) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_all_widths(width_m, now)
            .map_err(describe_error)
    }

    /// Closes the layout into a circuit, or opens it.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn set_closed(&mut self, closed: bool) -> Result<(), String> {
        let now = self.now();
        self.editor.set_closed(closed, now).map_err(describe_error)
    }

    /// Marks the layout point-to-point (an A-to-B track, T-071) or back to a lap layout.
    /// Turning it on opens a closed circuit first, in the same undo step.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn set_point_to_point(&mut self, on: bool) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_point_to_point(on, now)
            .map_err(describe_error)
    }

    /// Turns the layout to `degrees` counter-clockwise about its centre.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn rotate_to_deg(&mut self, degrees: f64) -> Result<(), String> {
        let now = self.now();
        self.editor
            .rotate_to(degrees.to_radians(), now)
            .map_err(describe_error)
    }

    /// The whole-layout settings (all widths, rotation), described like element fields.
    #[must_use]
    pub fn layout_fields(&self) -> Vec<FieldInfo> {
        layout_fields(self.editor.document().track())
    }

    /// Sets a whole-layout setting by the name [`Session::layout_fields`] gives it.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn set_layout_field(&mut self, name: &str, value: &Value) -> Result<(), String> {
        let number = value
            .as_f64()
            .ok_or_else(|| format!("`{name}` must be a number"))?;
        match name {
            ALL_WIDTHS_FIELD => self.set_all_widths(number),
            ROTATION_FIELD => self.rotate_to_deg(number),
            other => Err(format!("the track has no setting `{other}`")),
        }
    }

    /// Steps back one edit; false when there is none.
    pub fn undo(&mut self) -> bool {
        self.editor.undo()
    }

    /// Steps forward one undone edit; false when there is none.
    pub fn redo(&mut self) -> bool {
        self.editor.redo()
    }

    /// Selects an element, or clears the selection with `None`.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn select(&mut self, index: Option<usize>) -> Result<(), String> {
        self.editor.select(index).map_err(describe_error)
    }

    /// Number of elements.
    #[must_use]
    pub fn element_count(&self) -> usize {
        self.editor.document().track().elements.len()
    }

    /// The type name of the element at `index`, or `None` past the end.
    #[must_use]
    pub fn kind_name(&self, index: usize) -> Option<&'static str> {
        let element = self.editor.document().element(index).ok()?;
        Some(stb_core::editor::kind_of(element).name())
    }

    /// The editable fields of the element at `index`, empty past the end.
    #[must_use]
    pub fn fields(&self, index: usize) -> Vec<FieldInfo> {
        self.editor
            .document()
            .element(index)
            .map(fields_of)
            .unwrap_or_default()
    }

    /// True when the element's length is automatic (and for a missing element).
    #[must_use]
    pub fn length_is_auto(&self, index: usize) -> bool {
        self.editor
            .document()
            .element(index)
            .map_or(true, length_is_auto)
    }
}

#[cfg(test)]
pub(crate) mod tests;
