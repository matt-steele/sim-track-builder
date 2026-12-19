//! `CameraPathView`: one camera route (STBG-24) as `GDScript` sees it: its length, markers
//! and the eyes' pose at any distance. Like the other bridges this only converts types; the
//! maths is in `stb_core::camera_path`, and the `GDScript` tests cover this file.

use godot::prelude::*;
use stb_core::camera_path::{CameraPath, MarkerKind};

use crate::TrackSession;
use crate::glue::to_vector3;

/// What `next_marker` returns when there is none.
const NO_MARKER: f64 = -1.0;

/// A snapshot of one route through the track. Load it again after each edit.
#[derive(GodotClass)]
#[class(base=RefCounted, init)]
pub struct CameraPathView {
    /// The route; `None` until `load` finds one.
    path: Option<CameraPath>,
}

#[godot_api]
impl CameraPathView {
    /// Takes the route `id` (`race`, `pit` or `run`) of `track`; false when the track lacks it.
    #[func]
    fn load(&mut self, track: Gd<TrackSession>, id: GString) -> bool {
        self.path = track.bind().session.camera_path(&id.to_string());
        self.path.is_some()
    }

    /// The route's length, metres; 0 before a successful `load`.
    #[func]
    fn length(&self) -> f64 {
        self.path.as_ref().map_or(0.0, CameraPath::length_m)
    }

    /// Whether distances wrap past the end (a circuit's racing line).
    #[func]
    fn closed(&self) -> bool {
        self.path.as_ref().is_some_and(CameraPath::is_closed)
    }

    /// The route's markers in order, each `{s, kind, label, pit}`: `kind` is a marker id
    /// (`start`, `sector`, `corner`, `pit_entry`, `pit_exit`, `box`, `limit`) and `pit` is true for the pit lane's.
    #[func]
    fn markers(&self) -> VarArray {
        let mut list = VarArray::new();
        for m in self.path.iter().flat_map(CameraPath::markers) {
            let mut d = VarDictionary::new();
            d.set("s", m.s);
            d.set("kind", &GString::from(m.kind.id()));
            d.set("label", &GString::from(&m.label));
            d.set("pit", m.kind.is_pit());
            list.push(&d.to_variant());
        }
        list
    }

    /// The eyes `s` metres along, `eye_height_m` above the road, as `{ok, eye, forward, up}`
    /// (world `Vector3`s); `ok` is false before a successful `load`.
    #[func]
    fn pose(&self, s: f64, eye_height_m: f64) -> VarDictionary {
        let mut d = VarDictionary::new();
        d.set("ok", self.path.is_some());
        if let Some(path) = &self.path {
            let p = path.pose(s, eye_height_m);
            d.set("eye", to_vector3(p.eye));
            d.set("forward", to_vector3(p.forward));
            d.set("up", to_vector3(p.up));
        }
        d
    }

    /// The distance of the nearest marker of kind id `kind` beyond `from` (or before it when
    /// `forward` is false), or -1 when there is none.
    #[func]
    fn next_marker(&self, from: f64, forward: bool, kind: GString) -> f64 {
        let Some(kind) = MarkerKind::from_id(&kind.to_string()) else {
            return NO_MARKER;
        };
        self.path
            .as_ref()
            .and_then(|p| p.next_marker(from, forward, kind))
            .unwrap_or(NO_MARKER)
    }
}
