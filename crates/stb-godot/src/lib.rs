//! Godot 4 extension: the track builder core exposed to the editor UI.
//!
//! The logic lives in [`session`], which has no Godot types and is unit tested.
//! This file and `glue.rs` only convert between Godot's types and the session's,
//! and are exercised by the `GDScript` unit tests and smoke test in `godot/tests/`.

// Tests are exempt from the function length and float comparison lints.
#![cfg_attr(test, allow(clippy::too_many_lines, clippy::float_cmp))]
// Godot passes strings and values by value, so #[func] signatures cannot take references.
#![allow(clippy::needless_pass_by_value)]

mod arrange_api;
pub mod background_export;
mod corner_names_api;
mod details_api;
mod elevation_api;
mod elevation_section_api;
mod export_api;
mod glue;
mod kerb_api;
mod land_api;
mod land_curve_api;
mod line_api;
pub mod memo;
pub mod memo_set;
mod naming_api;
mod photo_api;
mod pit_api;
mod profile_api;
mod render_api;
pub mod render_scene;
pub mod road_wear;
mod road_wear_api;
mod runoff_api;
mod sector_api;
pub mod session;
mod shading_api;
pub mod shading_view;
mod sky_api;
mod start_api;
mod terrain_api;
pub mod terrain_session;
mod wall_api;
pub mod worker;

use std::path::Path;

use glue::{end_dict, field_dict, index, outcome, points, to_gd_index, to_json};
use godot::prelude::*;
use session::{Edge, Session};

/// The extension's entry point, registered with Godot through `stb.gdextension`.
/// Kept in its own module so the `unsafe impl` that gdext requires is the only
/// code where unsafe is allowed (the macro drops attributes on the impl itself).
mod entry {
    #![allow(unsafe_code)]
    use godot::prelude::*;

    /// The extension library type Godot initialises.
    struct StbExtension;

    #[gdextension]
    unsafe impl ExtensionLibrary for StbExtension {}
}

/// The track being edited, as seen from `GDScript`. Edit calls return an empty
/// string on success, else the reason; indexes are element positions, -1 for none.
#[derive(GodotClass)]
#[class(base=RefCounted, init)]
pub struct TrackSession {
    /// The engine-free session this object forwards to.
    session: Session,
    /// Exports running off the UI thread (T-051); see `export_api.rs`.
    exports: background_export::BackgroundExport,
}

/// Static queries and edits.
#[godot_api]
impl TrackSession {
    /// Edge index of the centre line, for `edge` and `element_edge`.
    #[constant]
    const EDGE_CENTRE: i64 = session::EDGE_CENTRE;
    /// Edge index of the left edge.
    #[constant]
    const EDGE_LEFT: i64 = session::EDGE_LEFT;
    /// Edge index of the right edge.
    #[constant]
    const EDGE_RIGHT: i64 = session::EDGE_RIGHT;

    /// Version of the core library.
    #[func]
    fn core_version() -> GString {
        stb_core::VERSION.into()
    }

    /// The element type names, in add-menu order.
    #[func]
    fn kind_names() -> PackedStringArray {
        Session::kind_names()
            .into_iter()
            .map(GString::from)
            .collect()
    }

    /// The built-in presets' names, in menu order.
    #[func]
    fn preset_names() -> PackedStringArray {
        Session::preset_names().iter().map(GString::from).collect()
    }

    /// The save name of the optional length field (`null` makes it automatic).
    #[func]
    fn length_field() -> GString {
        Session::length_field().into()
    }

    /// Adds an element of type `kind` at the open end and selects it.
    #[func]
    fn append(&mut self, kind: GString) -> GString {
        outcome(self.session.append(&kind.to_string()))
    }

    /// Adds an element before the first and selects it.
    #[func]
    fn prepend(&mut self, kind: GString) -> GString {
        outcome(self.session.prepend(&kind.to_string()))
    }

    /// Inserts an element at the seam before element `at` and selects it.
    #[func]
    fn insert(&mut self, kind: GString, at: i64) -> GString {
        outcome(self.session.insert(&kind.to_string(), index(at)))
    }

    /// Removes an element.
    #[func]
    fn remove(&mut self, at: i64) -> GString {
        outcome(self.session.remove(index(at)))
    }

    /// Changes an element's type.
    #[func]
    fn change_kind(&mut self, at: i64, kind: GString) -> GString {
        outcome(self.session.change_kind(index(at), &kind.to_string()))
    }

    /// Sets one field by its save name; `null` makes a length automatic.
    #[func]
    fn set_field(&mut self, at: i64, name: GString, value: Variant) -> GString {
        let result =
            to_json(&value).and_then(|v| self.session.set_field(index(at), &name.to_string(), v));
        outcome(result)
    }

    /// Sets a whole-layout setting (all widths, rotation) by its name from `layout_fields`.
    #[func]
    fn set_layout_field(&mut self, name: GString, value: Variant) -> GString {
        let result =
            to_json(&value).and_then(|v| self.session.set_layout_field(&name.to_string(), &v));
        outcome(result)
    }

    /// Closes the layout into a circuit, or opens it.
    #[func]
    fn set_closed(&mut self, closed: bool) -> GString {
        outcome(self.session.set_closed(closed))
    }

    /// Selects an element, or clears the selection with -1.
    #[func]
    fn select(&mut self, at: i64) -> GString {
        outcome(self.session.select((at >= 0).then(|| index(at))))
    }

    /// Steps back one edit; false when there is none.
    #[func]
    fn undo(&mut self) -> bool {
        self.session.undo()
    }

    /// Steps forward one undone edit; false when there is none.
    #[func]
    fn redo(&mut self) -> bool {
        self.session.redo()
    }

    /// Opens a `.stbtrack` file (undoable).
    #[func]
    fn open_file(&mut self, path: GString) -> GString {
        outcome(self.session.open_path(Path::new(&path.to_string())))
    }

    /// Saves a `.stbtrack` file; `name` replaces the track's name when not empty.
    #[func]
    fn save_file(&mut self, path: GString, name: GString) -> GString {
        outcome(
            self.session
                .save_path(Path::new(&path.to_string()), &name.to_string()),
        )
    }

    /// Replaces the layout with a new, default track (undoable).
    #[func]
    fn new_track(&mut self) -> GString {
        outcome(self.session.new_track())
    }

    /// Opens a built-in preset (undoable).
    #[func]
    fn load_preset(&mut self, at: i64) -> GString {
        outcome(self.session.load_preset(index(at)))
    }
}

/// Read-only queries for the UI.
#[godot_api(secondary)]
impl TrackSession {
    /// True when the track has edits that were not saved (or opened) yet (U-28).
    #[func]
    fn is_modified(&self) -> bool {
        self.session.is_modified()
    }

    /// True when there is an edit to undo.
    #[func]
    fn can_undo(&self) -> bool {
        self.session.editor().can_undo()
    }

    /// True when there is an edit to redo.
    #[func]
    fn can_redo(&self) -> bool {
        self.session.editor().can_redo()
    }

    /// The selected element, or -1.
    #[func]
    fn selected(&self) -> i64 {
        to_gd_index(self.session.editor().selected())
    }

    /// Number of elements.
    #[func]
    fn element_count(&self) -> i64 {
        to_gd_index(Some(self.session.element_count()))
    }

    /// An element's type name, empty past the end.
    #[func]
    fn kind_name(&self, at: i64) -> GString {
        self.session.kind_name(index(at)).unwrap_or_default().into()
    }

    /// One element in a few words, for the element list.
    #[func]
    fn summary(&self, at: i64) -> GString {
        GString::from(&self.session.summary(index(at)))
    }

    /// An element's editable fields; see `glue::field_dict` for each entry's keys.
    #[func]
    fn fields(&self, at: i64) -> VarArray {
        let mut list = VarArray::new();
        for field in self.session.fields(index(at)) {
            list.push(&field_dict(&field).to_variant());
        }
        list
    }

    /// The whole-layout settings, with the same keys as `fields`.
    #[func]
    fn layout_fields(&self) -> VarArray {
        let mut list = VarArray::new();
        for field in self.session.layout_fields() {
            list.push(&field_dict(&field).to_variant());
        }
        list
    }

    /// True when an element's length is automatic.
    #[func]
    fn length_is_auto(&self, at: i64) -> bool {
        self.session.length_is_auto(index(at))
    }

    /// Lap length (or open length), metres.
    #[func]
    fn length_m(&self) -> f64 {
        self.session.length_m()
    }

    /// The loop state: `{wanted, closed, can_close, gap_m, gap_deg}`.
    #[func]
    fn loop_state(&self) -> VarDictionary {
        let state = self.session.loop_state();
        let mut d = VarDictionary::new();
        d.set("wanted", state.wanted);
        d.set("closed", state.closed);
        d.set("can_close", state.can_close);
        d.set("gap_m", state.gap_m);
        d.set("gap_deg", state.gap_deg);
        d
    }

    /// The layout's rotation, degrees counter-clockwise.
    #[func]
    fn rotation_deg(&self) -> f64 {
        self.session.rotation_deg()
    }

    /// The track's name, empty when it has none.
    #[func]
    fn track_name(&self) -> GString {
        self.session.name().into()
    }

    /// Map points (x east, y south, metres) along an edge of the whole layout.
    #[func]
    fn edge(&self, edge: i64) -> PackedVector2Array {
        points(
            Edge::from_index(edge)
                .map(|e| self.session.edge(e))
                .unwrap_or_default(),
        )
    }

    /// Map points along an edge of one element.
    #[func]
    fn element_edge(&self, at: i64, edge: i64) -> PackedVector2Array {
        let list = Edge::from_index(edge).map(|e| self.session.element_edge(index(at), e));
        points(list.unwrap_or_default())
    }

    /// The element under a map point, or -1.
    #[func]
    fn pick(&self, at: Vector2) -> i64 {
        to_gd_index(self.session.pick(f64::from(at.x), f64::from(at.y)))
    }

    /// The open ends as `[start, finish]`, each `{at, outward}`; empty when closed.
    #[func]
    fn open_ends(&self) -> VarArray {
        let mut list = VarArray::new();
        if let Some((start, finish)) = self.session.open_ends() {
            list.push(&end_dict(start).to_variant());
            list.push(&end_dict(finish).to_variant());
        }
        list
    }

    /// Map points of the seams; entry `k` is where element `k + 1` begins.
    #[func]
    fn seams(&self) -> PackedVector2Array {
        points(self.session.seams())
    }
}
