//! Godot 4 extension: the track builder core exposed to the editor UI.
//!
//! The logic lives in [`editor`], which has no Godot types and is unit tested.
//! This file only converts between Godot's types and the editor's, and is
//! exercised by the headless smoke test in `godot/tests/`.

// Tests are exempt from the function length and float comparison lints.
#![cfg_attr(test, allow(clippy::too_many_lines, clippy::float_cmp))]
// The Godot extension entry point is `unsafe impl` by design; no other unsafe code is written here.
#![allow(unsafe_code)]
// Godot passes strings by value, so `#[func]` signatures cannot take references.
#![allow(clippy::needless_pass_by_value)]

pub mod editor;

use std::path::Path;
use std::time::Instant;

use editor::fields::{self, Field};
use editor::kinds::ElementKind;
use editor::{Editor, export, io, preview};
use godot::prelude::*;
use stb_core::layout::{ElementSpec, default_corner_radius};

/// The extension's entry point, registered with Godot through `stb.gdextension`.
struct StbExtension;

#[gdextension]
unsafe impl ExtensionLibrary for StbExtension {}

/// The top-down track editor, as seen from `GDScript`.
#[derive(GodotClass)]
#[class(base=RefCounted)]
pub struct TrackEditor {
    /// The engine-free editor this object forwards to.
    editor: Editor,
    /// When this object was made; edit times are measured from it for undo merging.
    born: Instant,
}

#[godot_api]
impl IRefCounted for TrackEditor {
    /// A new editor holding the starting layout.
    fn init(_base: Base<RefCounted>) -> Self {
        Self {
            editor: Editor::default(),
            born: Instant::now(),
        }
    }
}

/// An empty string for success, or the error text.
fn outcome(result: Result<(), String>) -> GString {
    result.err().map(|e| GString::from(&e)).unwrap_or_default()
}

/// A Godot index as an element index; negative values become `None`.
fn index(i: i64) -> Option<usize> {
    usize::try_from(i).ok()
}

/// A Godot index that must name an element.
fn required(i: i64) -> Result<usize, String> {
    index(i).ok_or_else(|| format!("there is no element {i}"))
}

/// Ground points as Godot vectors.
fn points(list: &[[f32; 2]]) -> PackedVector2Array {
    list.iter().map(|&[x, z]| Vector2::new(x, z)).collect()
}

#[godot_api]
impl TrackEditor {
    /// Version of the core library.
    #[func]
    fn core_version() -> GString {
        stb_core::VERSION.into()
    }

    /// Milliseconds since this object was made.
    fn now_ms(&self) -> u64 {
        u64::try_from(self.born.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    /// Number of elements.
    #[func]
    fn element_count(&self) -> i64 {
        self.editor.track().elements.len() as i64
    }

    /// The selected element's index, or -1.
    #[func]
    fn selected(&self) -> i64 {
        self.editor.selected().map_or(-1, |i| i as i64)
    }

    /// Selects an element; -1 or a bad index clears the selection.
    #[func]
    fn select(&mut self, i: i64) {
        self.editor.select(index(i));
    }

    /// Adds an element (0 straight, 1 corner, 2 chicane) after the selection. Returns an error or "".
    #[func]
    fn add(&mut self, kind: i64) -> GString {
        outcome(ElementKind::from_index(kind).map(|k| self.editor.add(k)))
    }

    /// Removes an element. Returns an error or "".
    #[func]
    fn remove(&mut self, i: i64) -> GString {
        outcome(required(i).and_then(|i| self.editor.remove(i)))
    }

    /// Changes an element's type. Returns an error or "".
    #[func]
    fn change_kind(&mut self, i: i64, kind: i64) -> GString {
        outcome(
            required(i)
                .and_then(|i| Ok((i, ElementKind::from_index(kind)?)))
                .and_then(|(i, k)| self.editor.change_kind(i, k)),
        )
    }

    /// Sets a field by name. Returns an error or "".
    #[func]
    fn set_field(&mut self, i: i64, name: GString, value: f64) -> GString {
        let now = self.now_ms();
        outcome(
            required(i)
                .and_then(|i| Ok((i, Field::from_name(&name.to_string())?)))
                .and_then(|(i, f)| self.editor.set_field(i, f, value, now)),
        )
    }

    /// Returns a straight's or chicane's length to automatic. Returns an error or "".
    #[func]
    fn reset_length(&mut self, i: i64) -> GString {
        outcome(required(i).and_then(|i| self.editor.reset_length(i)))
    }

    /// Sets every element's width. Returns an error or "".
    #[func]
    fn set_all_widths(&mut self, width_m: f64) -> GString {
        let now = self.now_ms();
        outcome(self.editor.set_all_widths(width_m, now))
    }

    /// Closes the layout into a circuit, or opens it.
    #[func]
    fn set_closed(&mut self, closed: bool) {
        self.editor.set_closed(closed);
    }

    /// Steps back one edit.
    #[func]
    fn undo(&mut self) {
        self.editor.undo();
    }

    /// Steps forward one undone edit.
    #[func]
    fn redo(&mut self) {
        self.editor.redo();
    }

    /// Opens a track file. Returns an error or "".
    #[func]
    fn load_file(&mut self, path: GString) -> GString {
        let text = io::read_file(Path::new(&path.to_string()));
        outcome(text.and_then(|t| self.editor.load(&t)))
    }

    /// Saves the layout to a file. Returns an error or "".
    #[func]
    fn save_file(&self, path: GString) -> GString {
        outcome(io::write_file(
            Path::new(&path.to_string()),
            &self.editor.save_text(),
        ))
    }

    /// One element: `{kind, auto_length, radius_m, fields: [{name, value, min, max, step}]}`.
    /// Empty for a bad index.
    #[func]
    fn element(&self, i: i64) -> VarDictionary {
        let mut reply = VarDictionary::new();
        let Some(spec) = index(i).and_then(|i| self.editor.track().elements.get(i)) else {
            return reply;
        };
        let mut list = VarArray::new();
        for view in fields::views(spec) {
            let mut entry = VarDictionary::new();
            entry.set("name", view.field.name());
            entry.set("value", view.value);
            entry.set("min", view.min);
            entry.set("max", view.max);
            entry.set("step", view.step);
            list.push(&entry.to_variant());
        }
        let radius = match spec {
            ElementSpec::Corner(c) => default_corner_radius(c),
            _ => 0.0,
        };
        reply.set("kind", ElementKind::of(spec).index() as i64);
        reply.set("auto_length", fields::length_is_auto(spec));
        reply.set("radius_m", radius);
        reply.set("fields", &list);
        reply
    }

    /// The outline to draw: `{left, right, centre, elements}`; empty arrays if the layout cannot be built.
    #[func]
    fn preview(&self) -> VarDictionary {
        let view = self
            .editor
            .layout()
            .map(preview::preview)
            .unwrap_or_default();
        let mut reply = VarDictionary::new();
        reply.set("left", &points(&view.left));
        reply.set("right", &points(&view.right));
        reply.set("centre", &points(&view.centre));
        reply.set(
            "elements",
            &PackedInt32Array::from(view.elements.as_slice()),
        );
        reply
    }

    /// `{error, length_m, closed, can_close, gap_m, can_undo, can_redo}` for the status line and buttons.
    #[func]
    fn status(&self) -> VarDictionary {
        let mut reply = VarDictionary::new();
        reply.set("can_undo", self.editor.can_undo());
        reply.set("can_redo", self.editor.can_redo());
        reply.set("wants_closed", self.editor.track().closed);
        match self.editor.layout() {
            Ok(layout) => {
                let state = preview::loop_state(layout);
                reply.set("error", "");
                reply.set("length_m", layout.length_m);
                reply.set("closed", state.closed);
                reply.set("can_close", state.can_close);
                reply.set("gap_m", state.gap_m);
            }
            Err(e) => {
                reply.set("error", e);
                reply.set("length_m", 0.0);
                reply.set("closed", false);
                reply.set("can_close", false);
                reply.set("gap_m", 0.0);
            }
        }
        reply
    }

    /// The element under a ground point, or -1.
    #[func]
    fn pick(&self, x: f64, z: f64) -> i64 {
        self.editor
            .layout()
            .ok()
            .and_then(|l| preview::pick(l, x, z))
            .map_or(-1, |i| i as i64)
    }

    /// Exports to `<dir>/<id>/`. Returns `{ok, message}`: the folder on success, else the reason.
    #[func]
    fn export_track(&self, dir: GString, id: GString) -> VarDictionary {
        let result =
            self.editor.layout().map_err(str::to_owned).and_then(|l| {
                export::export_layout(l, Path::new(&dir.to_string()), &id.to_string())
            });
        let (ok, message) = match result {
            Ok(folder) => (true, folder),
            Err(reason) => (false, reason),
        };
        let mut reply = VarDictionary::new();
        reply.set("ok", ok);
        reply.set("message", &GString::from(&message));
        reply
    }
}
