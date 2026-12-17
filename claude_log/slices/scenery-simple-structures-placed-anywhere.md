# Scenery: simple structures placed anywhere (T-047)

**Done when:** A user can place a simple stand-in (grandstand, building, gantry or wall) anywhere on the map with a position, rotation and size, see it in the 3D preview, and export it to AC as plain geometry tagged with its structure type

**Status:** in review (#408 model, #411 export and schema 0.1.2, #412 3D preview, #414 editor tool, 5/5 collision)

## What exists now

- **Model** (`stb-core::scenery`): `Structure` (saved as `structures`: stable `id`, `kind`, world `x`/`z`, `rotationDeg`, `widthM`/`depthM`/`heightM`), `StructureKind` (grandstand, building, gantry, wall; the saved name is the tag the Blender stage reads and can become a library category id), and `structure_beams`, which turns one structure into one to three plain boxes (`pit::Beam`s, so the preview and the export draw the same thing).
- **Editor** (`stb-core::editor`): `structures.rs` (save field, add, move, numbers, kind, remove) and `structure_state.rs` (undo steps, drags merged). Structures are world positions: removing elements or reversing the track leaves them alone.

- **Export** (PR 2): `scene::placed` writes each box as a visual-only mesh `STRUCT_<kind>_<id>_<n>` on the concrete material, standing on the built ground less 0.3 m (a structure with no ground under it is left out). The Blender contract is schema **0.1.2** (`docs/schema/stb-intermediate/0.1.2/`), which adds a top-level `structures` array: id, `kind` tag, kn5-frame position, rotation, size and the mesh names.

- **Preview** (PR 3): `TerrainSession::set_structures` and `placed_structure_arrays` (in `terrain_session/walls.rs`) hand the boxes to the existing wall drawing as concrete, standing on the shown ground; `terrain_api.rs` sets them with the document on every sync.

- **Editing** (PR 4): the Structures tool (key D, Surfaces group) with `structure_panel.gd` (edit switch, kind chooser, click the map to place one, list), `structure_inspector.gd` (kind, turn, width, depth, height, remove; ranges from the core), `structure_view.gd` (turned footprints on the map with the front edge marked; press to pick and drag; it sits last in the map view chain, after `split_view.gd`) and a Structures map layer. Rust side: `session/structures.rs` and `structure_api.rs` (declared from `tree_api.rs` to keep `lib.rs` under the size limit).

- **Collision** (PR 5): `Structure::collides` (default on); a solid structure also exports hidden `NNWALLn` copies of its boxes, and the schema's `structures[].collides` says so. The inspector has a "Cars collide with it" box.

## Follow-ups

- Library model id, snap, LOD and swap key come with the model library.
- Placing by clicking in the 3D preview (the map only for now), copy and paste, and a snap to the road edge.
- Structures standing on the pit bridge or road (they stand on the ground only).

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
