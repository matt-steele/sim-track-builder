//! The terrain fields' preview overlay as seen from `GDScript` (vegetation design note,
//! phase 1). Like `lib.rs` this only converts types and runs inside Godot, so the
//! `GDScript` unit tests in `godot/tests/` cover it; the work is in
//! `stb_core::editor::Editor::terrain_field_overlay`.

use godot::prelude::*;

use stb_core::terrain_fields::{OverlayKind, SolarSpec};

use crate::TrackSession;

/// The overlay kinds the preview can show, in menu order.
const KINDS: [&str; 2] = ["wetness", "sun"];

/// Terrain field overlays.
#[godot_api(secondary)]
impl TrackSession {
    /// The names of the overlays `terrain_field_overlay` accepts, in the order a menu lists them.
    #[func]
    fn terrain_field_kinds() -> PackedStringArray {
        KINDS.iter().map(|k| GString::from(*k)).collect()
    }

    /// The overlay named `kind` over the track's natural ground as
    /// `{positions, colours, indices}`, or `{error}` for an unknown kind or a ground that
    /// cannot be built. The ground the road is fitted into is left out.
    #[func]
    fn terrain_field_overlay(&self, kind: GString) -> VarDictionary {
        let mut d = VarDictionary::new();
        let Some(kind) = OverlayKind::from_name(&kind.to_string()) else {
            d.set("error", "unknown overlay");
            return d;
        };
        match self
            .session
            .editor()
            .terrain_field_overlay(kind, &SolarSpec::DEFAULT)
        {
            Ok(mesh) => {
                let positions: PackedVector3Array = mesh
                    .positions
                    .iter()
                    .map(|p| Vector3::new(p[0], p[1], p[2]))
                    .collect();
                let colours: PackedColorArray = mesh
                    .colours
                    .iter()
                    .map(|c| Color::from_rgba(c[0], c[1], c[2], c[3]))
                    .collect();
                d.set("positions", &positions);
                d.set("colours", &colours);
                let indices: Vec<i32> = mesh.indices.iter().map(|&i| i as i32).collect();
                d.set("indices", &PackedInt32Array::from(indices.as_slice()));
            }
            Err(e) => d.set("error", e.to_string()),
        }
        d
    }
}
