//! Godot 4 extension: the track builder core exposed to the editor UI.
//!
//! The logic lives in [`session`], which has no Godot types and is unit tested.
//! This file only converts between Godot's types and the session's, and is
//! exercised by the headless smoke test in `godot/tests/`.

// Tests are exempt from the function length and float comparison lints.
#![cfg_attr(test, allow(clippy::too_many_lines, clippy::float_cmp))]

pub mod session;

use std::path::Path;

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

/// One track being edited, as seen from `GDScript`.
#[derive(GodotClass)]
#[class(base=RefCounted, init)]
pub struct TrackSession {
    /// The engine-free session this object forwards to.
    session: Session,
}

#[godot_api]
impl TrackSession {
    /// Edge index of the centre line, for `outline`.
    #[constant]
    const EDGE_CENTRE: i64 = session::EDGE_CENTRE;
    /// Edge index of the left edge.
    #[constant]
    const EDGE_LEFT: i64 = session::EDGE_LEFT;
    /// Edge index of the right edge.
    #[constant]
    const EDGE_RIGHT: i64 = session::EDGE_RIGHT;

    /// The oval settings as `[{label, value, min, max}]`, in the order `set_oval` takes them.
    #[func]
    fn settings(&self) -> VarArray {
        let mut list = VarArray::new();
        for s in self.session.settings() {
            let mut entry = VarDictionary::new();
            entry.set("label", s.label);
            entry.set("value", s.value);
            entry.set("min", s.min);
            entry.set("max", s.max);
            list.push(&entry.to_variant());
        }
        list
    }

    /// True when the oval turns left.
    #[func]
    fn turns_left(&self) -> bool {
        self.session.turns_left()
    }

    /// Version of the core library.
    #[func]
    fn core_version() -> GString {
        stb_core::VERSION.into()
    }

    /// Sets the oval's size and turn direction. Returns an empty string, or the reason it failed.
    #[func]
    fn set_oval(
        &mut self,
        straight_m: f64,
        radius_m: f64,
        width_m: f64,
        turn_left: bool,
    ) -> GString {
        match self
            .session
            .set_oval(straight_m, radius_m, width_m, turn_left)
        {
            Ok(()) => GString::new(),
            Err(message) => GString::from(&message),
        }
    }

    /// Lap length in metres.
    #[func]
    fn lap_length(&self) -> f64 {
        self.session.lap_length()
    }

    /// Points `(x, z)` along an edge: 0 centre, 1 left, 2 right. Empty for any other value.
    #[func]
    fn outline(&self, edge: i64) -> PackedVector2Array {
        Edge::from_index(edge)
            .map(|e| self.session.outline(e))
            .unwrap_or_default()
            .into_iter()
            .map(|[x, z]| Vector2::new(x, z))
            .collect()
    }

    /// Exports to `<dir>/<id>/`. Returns `{ok, message}`: the folder on success, else the reason.
    // Godot passes strings by value, so the signature cannot take references.
    #[allow(clippy::needless_pass_by_value)]
    #[func]
    fn export_track(&self, dir: GString, id: GString) -> VarDictionary {
        let result = self
            .session
            .export(Path::new(&dir.to_string()), &id.to_string());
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
