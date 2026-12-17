//! `TerrainPreview`: the 3D preview's terrain and height handle, as seen from
//! `GDScript` (T-054 spike). Like `lib.rs` this only converts types; the logic is
//! in [`crate::terrain_session`], and the `GDScript` tests cover this file.

use crate::TrackSession;
use crate::glue::{image_dict, outcome, ray, to_vector3};
use crate::shading_view::{TREE_PART, paint_part, wall_part};
use crate::terrain_session::{ConformQueue, MeshArrays, Pick, TerrainSession, tree_card_arrays};
use godot::prelude::*;
use stb_core::scenery::TreeSpecies;

/// The preview terrain. Feed it the track with `set_track`, draw `tile_mesh(i)`
/// for each tile and `road_mesh()`, and forward clicks and drags.
#[derive(GodotClass)]
#[class(base=RefCounted, init)]
pub struct TerrainPreview {
    /// The engine-free session this object forwards to.
    terrain: TerrainSession,
    /// The tiles whose ground the last `set_track` or `update_track` changed.
    changed: Vec<usize>,
    /// The worker that fits the ground to the road with background fitting on (T-183).
    queue: ConformQueue,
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

    /// Takes the 3D road from the editor's track. Returns "" or the reason it failed.
    #[func]
    fn set_track(&mut self, track: Gd<TrackSession>) -> GString {
        let taken = self.take_road(&track);
        self.changed = taken.as_ref().cloned().unwrap_or_default();
        outcome(taken.map(|_| ()))
    }

    /// The indexes of the tiles whose ground the last `set_track` or `update_track`
    /// changed (every tile when the ground was laid out anew), so a redraw can leave
    /// the other tiles' meshes as they are (T-162).
    #[func]
    fn changed_tiles(&self) -> PackedInt32Array {
        self.changed.iter().map(|&i| i as i32).collect()
    }

    /// As `set_track`, for live edits: returns the indexes of the tiles whose ground
    /// changed (redraw only those), or an empty array when it failed.
    #[func]
    fn update_track(&mut self, track: Gd<TrackSession>) -> PackedInt32Array {
        self.changed = self.take_road(&track).unwrap_or_default();
        self.changed_tiles()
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

    /// The road surface's arrays, as `tile_mesh`, cut where kerbs are drawn.
    #[func]
    fn road_mesh(&self) -> VarDictionary {
        arrays_dict(&self.terrain.road_arrays())
    }

    /// The kerbs' arrays (T-020), one dictionary per mesh as `tile_mesh`; draw them
    /// with `TrackShaders.kerb_part()`'s material.
    #[func]
    fn kerb_meshes(&self) -> Array<VarDictionary> {
        self.terrain.kerb_arrays().iter().map(arrays_dict).collect()
    }

    /// The kerb colour-pattern texture (T-234) at `side` pixels as an image dictionary.
    #[func]
    fn kerb_texture(&self, side: i64) -> VarDictionary {
        (self.terrain.kerb_texture(side)).map_or_else(VarDictionary::new, |i| image_dict(&i))
    }

    /// The pit lane's road (T-132) as `tile_mesh`'s dictionary, empty when the track has
    /// no pit lane that builds; draw it with `TrackShaders.road_part()`'s material.
    #[func]
    fn pit_mesh(&self) -> VarDictionary {
        self.terrain
            .pit_arrays()
            .map_or_else(VarDictionary::new, |a| arrays_dict(&a))
    }

    /// The pit lane's paint meshes (T-136), one dictionary per mesh as `tile_mesh` plus
    /// `part`, the name to draw it with (`TrackShaders.part_shading(part)`).
    #[func]
    fn pit_paint_meshes(&self) -> Array<VarDictionary> {
        self.terrain
            .pit_paint_arrays()
            .iter()
            .map(|p| {
                let mut d = arrays_dict(&p.arrays);
                d.set("part", paint_part(p.paint).as_str());
                d
            })
            .collect()
    }

    /// The walls' meshes (T-022), one dictionary per mesh as `tile_mesh` plus `part`,
    /// the name to draw it with (`TrackShaders.part_shading(part)`).
    #[func]
    fn wall_meshes(&self) -> Array<VarDictionary> {
        self.terrain
            .wall_arrays()
            .iter()
            .map(|w| {
                let mut d = arrays_dict(&w.arrays);
                d.set("part", wall_part(w.kind).as_str());
                d
            })
            .collect()
    }

    /// The card mesh of the `species`-th tree species (T-043) at unit size, as
    /// `tile_mesh` plus `part`; empty for an index past the last species.
    #[func]
    fn tree_card_mesh(species: i64) -> VarDictionary {
        species_at(species).map_or_else(VarDictionary::new, |s| {
            let mut d = arrays_dict(&tree_card_arrays(s));
            d.set("part", TREE_PART);
            d
        })
    }

    /// The `MultiMesh` buffer of every tree of the `species`-th species: 12 numbers each.
    #[func]
    fn tree_transforms(&self, species: i64) -> PackedFloat32Array {
        species_at(species).map_or_else(PackedFloat32Array::new, |s| {
            PackedFloat32Array::from(self.terrain.tree_transforms(s).as_slice())
        })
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

    /// The ground under the camera ray as `{hit, at}` (`at` in world metres), moving
    /// nothing: where the Land terrain tool adds or picks a point.
    #[func]
    fn ground_hit(&self, origin: Vector3, direction: Vector3) -> VarDictionary {
        let found = self.terrain.ground_hit(&ray(origin, direction));
        let mut d = VarDictionary::new();
        d.set("hit", found.is_some());
        d.set("at", found.map_or(Vector3::ZERO, to_vector3));
        d
    }

    /// The ground's height at world (`x`, `z`), metres (0 off the ground).
    #[func]
    fn ground_height(&self, x: f64, z: f64) -> f64 {
        self.terrain.ground_height(x, z).unwrap_or(0.0)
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
        self.queue.send(&mut self.terrain);
        changed.into_iter().map(|i| i as i32).collect()
    }

    /// Fits the ground to the road on a worker thread after each edit (T-183): an edit
    /// keeps the old ground until `poll_ground` brings the new one. Off by default.
    /// Turning it off fits any waiting job now; `changed_tiles` then lists its tiles.
    #[func]
    fn set_background(&mut self, on: bool) {
        self.changed = self.terrain.set_background(on);
    }

    /// Shows the newest background fit if one has arrived: true then, with
    /// `changed_tiles` listing the tiles to redraw (and walls, which stand on it).
    #[func]
    fn poll_ground(&mut self) -> bool {
        self.take_fit(ConformQueue::poll)
    }

    /// As `poll_ground`, but first waits for the fit on its way; for screenshots and tests.
    #[func]
    fn finish_ground(&mut self) -> bool {
        self.take_fit(ConformQueue::finish)
    }

    /// Whether a background fit is still waiting or running.
    #[func]
    fn ground_busy(&self) -> bool {
        self.queue.busy() || self.terrain.conform_waiting()
    }

    /// Ends a drag; false when none was in progress.
    #[func]
    fn end_drag(&mut self) -> bool {
        self.terrain.end_drag()
    }
}

impl TerrainPreview {
    /// Runs `fit` on the queue and terrain; when it brings new ground, its changed
    /// tiles become `changed` and this returns true.
    fn take_fit(
        &mut self,
        fit: impl FnOnce(&mut ConformQueue, &mut TerrainSession) -> Option<Vec<usize>>,
    ) -> bool {
        let fitted = fit(&mut self.queue, &mut self.terrain);
        // A fit that panicked is reported; the old ground stays until the next edit.
        if let Some(reason) = self.queue.take_failure() {
            godot_warn!("3D preview ground not updated: {reason}");
        }
        let Some(changed) = fitted else {
            return false;
        };
        self.changed = changed;
        true
    }

    /// Reads the 3D road from the core session and hands it to the terrain.
    fn take_road(&mut self, track: &Gd<TrackSession>) -> Result<Vec<usize>, String> {
        // The terrain points, curves, relief, imported ground and falloff first, then the
        // road: the road may lay out a new grid, which is fitted at once, and must have the
        // hills on it then (T-183).
        let track = track.bind();
        let doc = track.session.editor().document();
        let mut changed = self
            .terrain
            .set_land(doc.terrain_points(), doc.terrain_curves());
        changed.extend(self.terrain.set_relief(doc.relief()));
        changed.extend(self.terrain.set_imported(doc.imported_ground()));
        changed.extend(self.terrain.set_land_blend(doc.land_blend()));
        let (frames, closed) = track.session.road_3d()?;
        let shapes = track.session.road_shapes(&frames);
        changed.extend(self.terrain.set_road_shaped(&frames, closed, &shapes)?);
        // Where the export starts the lap, so the road's atlas matches the export's (T-175).
        self.terrain.set_lap(track.session.editor().export_lap());
        // Kerbs that no longer fit the layout are left out of the preview, as the map does.
        let kerbs = track.session.editor().kerb_bands().unwrap_or_default();
        self.terrain.set_kerbs(kerbs);
        // Likewise walls that no longer fit.
        // The boundary wall (T-091) is collision only (T-217), so it is not drawn.
        let walls = track.session.editor().wall_builds().unwrap_or_default();
        self.terrain.set_walls(walls);
        // The trees, scattered once per document (T-043).
        let trees = track.session.band_trees().into_iter().flat_map(|b| b.trees);
        self.terrain.set_trees(trees.collect());
        // The pit lane, if it builds, as the export lays it.
        self.terrain.set_pit(track.session.pit_scene());
        // The white edge line, if the track has it (T-231).
        self.terrain.set_edge_lines(doc.edge_lines());
        // The bridge where the road passes over itself (T-220), and the tunnel under it (T-192).
        self.terrain.set_road_structure(doc.road_structure());
        // A refit left waiting goes to the worker now.
        self.queue.send(&mut self.terrain);
        changed.sort_unstable();
        changed.dedup();
        Ok(changed)
    }
}

/// The `index`-th tree species in chooser order, if there is one.
fn species_at(index: i64) -> Option<TreeSpecies> {
    usize::try_from(index)
        .ok()
        .and_then(|i| TreeSpecies::ALL.get(i).copied())
}

/// Mesh arrays as the dictionary the `GDScript` mesh builder reads.
pub(crate) fn arrays_dict(a: &MeshArrays) -> VarDictionary {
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
