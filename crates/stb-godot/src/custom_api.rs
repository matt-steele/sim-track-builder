//! Custom meshes as seen from `GDScript` (T-275, T-276): loading a model file, what the
//! import found, placing the loaded mesh or a copy of one the track holds. Like `lib.rs`
//! this only converts types and runs inside Godot, so the `GDScript` unit tests in
//! `godot/tests/` cover it; the logic is in `session/custom.rs`.

use godot::prelude::*;

use crate::TrackSession;
use crate::glue::outcome;
use crate::session::Session;

/// A result as `{id, error}` (one of them empty).
fn id_or_error(result: Result<String, String>) -> VarDictionary {
    let (id, error) = match result {
        Ok(id) => (id, String::new()),
        Err(e) => (String::new(), e),
    };
    let mut d = VarDictionary::new();
    d.set("id", &GString::from(&id));
    d.set("error", &GString::from(&error));
    d
}

/// Custom mesh queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// The model file extensions the editor can load, lower case, without the dot.
    #[func]
    fn custom_mesh_extensions() -> PackedStringArray {
        Session::custom_mesh_extensions()
            .into_iter()
            .map(GString::from)
            .collect()
    }

    /// Loads the model file at `path`. Returns `{error}` with the reason, or `{error: "",
    /// file_name, triangles, size (Vector3: width, height, depth, metres), warnings}`.
    #[func]
    fn load_custom_mesh(&mut self, path: GString) -> VarDictionary {
        let mut d = VarDictionary::new();
        match self.session.load_custom_mesh(&path.to_string()) {
            Ok(loaded) => {
                d.set("error", "");
                d.set("file_name", &GString::from(&loaded.file_name));
                d.set("triangles", loaded.triangles as i64);
                let [w, h, depth] = loaded.size_m;
                d.set("size", Vector3::new(w as f32, h as f32, depth as f32));
                let warnings: PackedStringArray =
                    loaded.warnings.iter().map(GString::from).collect();
                d.set("warnings", &warnings);
            }
            Err(message) => d.set("error", message.as_str()),
        }
        d
    }

    /// Forgets the loaded model.
    #[func]
    fn drop_loaded_mesh(&mut self) {
        self.session.drop_loaded_mesh();
    }

    /// Whether a model is loaded and waiting to be placed.
    #[func]
    fn has_loaded_mesh(&self) -> bool {
        self.session.has_loaded_mesh()
    }

    /// Places the loaded model at map position `at`; returns `{id, error}` (one is empty).
    #[func]
    fn place_loaded_mesh(&mut self, at: Vector2) -> VarDictionary {
        id_or_error(
            self.session
                .place_loaded_mesh([f64::from(at.x), f64::from(at.y)]),
        )
    }

    /// The meshes the track holds, as `{id, name, triangles}`, in the order added.
    #[func]
    fn custom_assets(&self) -> VarArray {
        let mut list = VarArray::new();
        for asset in self.session.custom_assets() {
            let mut d = VarDictionary::new();
            d.set("id", &GString::from(&asset.id));
            d.set("name", &GString::from(&asset.name));
            d.set("triangles", asset.triangles as i64);
            list.push(&d.to_variant());
        }
        list
    }

    /// Places another item drawing the track's mesh `asset` at map position `at`;
    /// returns `{id, error}` (one is empty).
    #[func]
    fn add_custom_at(&mut self, asset: GString, at: Vector2) -> VarDictionary {
        id_or_error(
            self.session
                .add_custom_at(&asset.to_string(), [f64::from(at.x), f64::from(at.y)]),
        )
    }

    /// The picture file extensions the card offers, lower case, without the dot.
    #[func]
    fn sign_image_extensions() -> PackedStringArray {
        Session::sign_image_extensions()
            .into_iter()
            .map(GString::from)
            .collect()
    }

    /// Makes sign `id` show the picture file at `path`. Returns "" or the reason.
    #[func]
    fn set_sign_image_file(&mut self, id: GString, path: GString) -> GString {
        outcome(
            self.session
                .set_sign_image_file(&id.to_string(), &path.to_string()),
        )
    }

    /// Takes the picture off sign `id`. Returns "" or the reason.
    #[func]
    fn clear_sign_image(&mut self, id: GString) -> GString {
        outcome(self.session.clear_sign_image(&id.to_string()))
    }

    /// The PNG file of the picture sign `id` shows; empty when it shows none.
    #[func]
    fn sign_image_png(&self, id: GString) -> PackedByteArray {
        PackedByteArray::from(self.session.sign_image_png(&id.to_string()).as_slice())
    }
}
