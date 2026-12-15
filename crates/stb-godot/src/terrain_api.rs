//! `TerrainPreview`: the 3D preview's terrain and height handle, as seen from
//! `GDScript` (T-054 spike). Like `lib.rs` this only converts types; the logic is
//! in [`crate::terrain_session`], and the `GDScript` tests cover this file.

use godot::prelude::*;
use stb_core::handle::Ray;
use stb_core::math::Vec3;

use crate::TrackSession;
use crate::glue::outcome;
use crate::session::Edge;
use crate::terrain_session::{MeshArrays, Pick, TerrainSession, road_arrays};

/// The preview terrain. Feed it the track with `set_track`, draw `tile_mesh(i)`
/// for each tile and `road_mesh()`, and forward clicks and drags.
#[derive(GodotClass)]
#[class(base=RefCounted, init)]
pub struct TerrainPreview {
    /// The engine-free session this object forwards to.
    terrain: TerrainSession,
}

#[godot_api]
impl TerrainPreview {
    /// `pick` result: the click hit nothing.
    #[constant]
    const PICK_NOTHING: i64 = 0;
    /// `pick` result: the handle moved to the clicked ground.
    #[constant]
    const PICK_MOVED: i64 = 1;
    /// `pick` result: the handle was grabbed; send mouse moves to `drag_to`.
    #[constant]
    const PICK_GRABBED: i64 = 2;

    /// Takes the road from the editor's track. Returns "" or the reason it failed.
    #[func]
    fn set_track(&mut self, track: Gd<TrackSession>) -> GString {
        // Read the edges straight from the core session, then hand them over.
        let track = track.bind();
        let left = track.session.edge(Edge::Left);
        let right = track.session.edge(Edge::Right);
        let closed = track.session.loop_state().closed;
        outcome(self.terrain.set_road(&left, &right, closed))
    }

    /// Tiles along X.
    #[func]
    fn tile_columns(&self) -> i64 {
        self.terrain.tile_counts().0 as i64
    }

    /// Tiles along Z.
    #[func]
    fn tile_rows(&self) -> i64 {
        self.terrain.tile_counts().1 as i64
    }

    /// Tile `index`'s arrays (`positions`, `normals`, `uvs`, `indices`), or an empty dictionary.
    #[func]
    fn tile_mesh(&self, index: i64) -> VarDictionary {
        let Ok(at) = usize::try_from(index) else {
            return VarDictionary::new();
        };
        self.terrain
            .tile_arrays(at)
            .map_or_else(|_| VarDictionary::new(), |a| arrays_dict(&a))
    }

    /// The road strip's arrays, as `tile_mesh`.
    #[func]
    fn road_mesh(&self) -> VarDictionary {
        arrays_dict(&road_arrays(self.terrain.road()))
    }

    /// Whether the handle has been placed.
    #[func]
    fn has_handle(&self) -> bool {
        self.terrain.handle_position().is_some()
    }

    /// The handle's position, world metres (zero before it is placed).
    #[func]
    fn handle_position(&self) -> Vector3 {
        self.terrain
            .handle_position()
            .map_or(Vector3::ZERO, to_vector3)
    }

    /// Handles a click along the camera ray, with the handle's knob
    /// `knob_height_m` above the ground and `grab_radius_m` round: one of the `PICK_` constants.
    #[func]
    fn pick(
        &mut self,
        origin: Vector3,
        direction: Vector3,
        knob_height_m: f64,
        grab_radius_m: f64,
    ) -> i64 {
        let r = ray(origin, direction);
        match self.terrain.pick(&r, knob_height_m, grab_radius_m) {
            Pick::Nothing => Self::PICK_NOTHING,
            Pick::Moved => Self::PICK_MOVED,
            Pick::Grabbed => Self::PICK_GRABBED,
        }
    }

    /// Grabs the handle's knob if the camera ray passes within `grab_radius_m`
    /// of it (`knob_height_m` above the ground); returns whether it did.
    #[func]
    fn grab(
        &mut self,
        origin: Vector3,
        direction: Vector3,
        knob_height_m: f64,
        grab_radius_m: f64,
    ) -> bool {
        let r = ray(origin, direction);
        self.terrain.grab(&r, knob_height_m, grab_radius_m)
    }

    /// Moves the handle to the ground under the camera ray; false when it misses.
    #[func]
    fn place(&mut self, origin: Vector3, direction: Vector3) -> bool {
        self.terrain.place(&ray(origin, direction))
    }

    /// Drags the grabbed handle along the camera ray; returns the tiles to rebuild.
    #[func]
    fn drag_to(&mut self, origin: Vector3, direction: Vector3) -> PackedInt32Array {
        let changed = self.terrain.drag_to(&ray(origin, direction));
        changed.into_iter().map(|i| i as i32).collect()
    }

    /// Ends a drag; false when none was in progress.
    #[func]
    fn end_drag(&mut self) -> bool {
        self.terrain.end_drag()
    }
}

/// A camera ray from Godot vectors.
fn ray(origin: Vector3, direction: Vector3) -> Ray {
    let v = |g: Vector3| Vec3::new(f64::from(g.x), f64::from(g.y), f64::from(g.z));
    Ray::new(v(origin), v(direction))
}

/// A core vector as a Godot one.
fn to_vector3(v: Vec3) -> Vector3 {
    let p = v.to_f32();
    Vector3::new(p[0], p[1], p[2])
}

/// Mesh arrays as the dictionary the `GDScript` mesh builder reads.
fn arrays_dict(a: &MeshArrays) -> VarDictionary {
    let v3 = |list: &[[f32; 3]]| -> PackedVector3Array {
        list.iter()
            .map(|p| Vector3::new(p[0], p[1], p[2]))
            .collect()
    };
    let mut d = VarDictionary::new();
    d.set("positions", &v3(&a.positions));
    d.set("normals", &v3(&a.normals));
    let uvs: PackedVector2Array = a.uvs.iter().map(|u| Vector2::new(u[0], u[1])).collect();
    d.set("uvs", &uvs);
    d.set("indices", &PackedInt32Array::from(a.indices.as_slice()));
    d
}
