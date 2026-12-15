//! Godot 4 extension: the track builder core exposed to the editor UI.
//!
//! The logic lives in [`session`], which has no Godot types and is unit tested.
//! This file only converts between Godot's types and the session's, and is
//! exercised by the headless smoke test in `godot/tests/`.

// Tests are exempt from the function length and float comparison lints.
#![cfg_attr(test, allow(clippy::too_many_lines, clippy::float_cmp))]
// The Godot extension entry point is `unsafe impl` by design; no other unsafe code is written here.
#![allow(unsafe_code)]

pub mod session;

use std::path::Path;

use godot::prelude::*;
use session::{Edge, Session};

/// The extension's entry point, registered with Godot through `stb.gdextension`.
struct StbExtension;

#[gdextension]
unsafe impl ExtensionLibrary for StbExtension {}

/// One track being edited, as seen from `GDScript`.
#[derive(GodotClass)]
#[class(base=RefCounted, init)]
pub struct TrackSession {
    /// The engine-free session this object forwards to.
    session: Session,
}

#[godot_api]
impl TrackSession {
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
