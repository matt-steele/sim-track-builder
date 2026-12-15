//! The loaded `.kn5` as seen from `GDScript`: [`Kn5Scene`] hands the headless visual
//! check (`godot/tools/`) each drawable mesh as arrays for an `ArrayMesh`. Like `lib.rs`
//! this only converts types and runs inside Godot, so the `GDScript` tests cover it.

use godot::prelude::*;

use crate::glue::outcome;
use crate::render_scene::{DrawMesh, load_file};

/// A track's `.kn5` flattened into drawable meshes.
#[derive(GodotClass)]
#[class(base=RefCounted, init)]
pub struct Kn5Scene {
    /// The meshes of the last successful `load`.
    meshes: Vec<DrawMesh>,
}

#[godot_api]
impl Kn5Scene {
    /// Loads a `.kn5` file. Returns an empty string on success, else the reason.
    #[func]
    fn load(&mut self, path: GString) -> GString {
        let result = load_file(std::path::Path::new(&path.to_string())).map(|m| self.meshes = m);
        outcome(result)
    }

    /// How many meshes are loaded.
    #[func]
    fn mesh_count(&self) -> i64 {
        i64::try_from(self.meshes.len()).unwrap_or(i64::MAX)
    }

    /// Mesh `at` as `{name, positions, normals, indices, colour}`; empty when out of range.
    #[func]
    fn mesh(&self, at: i64) -> VarDictionary {
        let mut d = VarDictionary::new();
        let Some(m) = usize::try_from(at).ok().and_then(|i| self.meshes.get(i)) else {
            return d;
        };
        let vec3 = |v: &[f32; 3]| Vector3::new(v[0], v[1], v[2]);
        d.set("name", &GString::from(&m.name));
        d.set(
            "positions",
            &m.positions.iter().map(vec3).collect::<PackedVector3Array>(),
        );
        d.set(
            "normals",
            &m.normals.iter().map(vec3).collect::<PackedVector3Array>(),
        );
        let indices: Vec<i32> = m
            .indices
            .iter()
            .map(|&i| i32::try_from(i).unwrap_or(0))
            .collect();
        d.set("indices", &PackedInt32Array::from(indices));
        d.set(
            "colour",
            Color::from_rgb(m.colour[0], m.colour[1], m.colour[2]),
        );
        d
    }
}
