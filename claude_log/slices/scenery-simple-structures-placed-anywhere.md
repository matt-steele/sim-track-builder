# Scenery: simple structures placed anywhere (T-047)

**Done when:** A user can place a simple stand-in (grandstand, building, gantry or wall) anywhere on the map with a position, rotation and size, see it in the 3D preview, and export it to AC as plain geometry tagged with its structure type

**Status:** in progress (1/4 model, save and undo; 2/4 export and schema 0.1.2; 3/4 3D preview; 4/4 editor tool)

## What exists now

- **Model** (`stb-core::scenery`): `Structure` (saved as `structures`: stable `id`, `kind`, world `x`/`z`, `rotationDeg`, `widthM`/`depthM`/`heightM`), `StructureKind` (grandstand, building, gantry, wall; the saved name is the tag the Blender stage reads and can become a library category id), and `structure_beams`, which turns one structure into one to three plain boxes (`pit::Beam`s, so the preview and the export draw the same thing).
- **Editor** (`stb-core::editor`): `structures.rs` (save field, add, move, numbers, kind, remove) and `structure_state.rs` (undo steps, drags merged). Structures are world positions: removing elements or reversing the track leaves them alone.

- **Export** (PR 2): `scene::placed` writes each box as a visual-only mesh `STRUCT_<kind>_<id>_<n>` on the concrete material, standing on the built ground less 0.3 m (a structure with no ground under it is left out). The Blender contract is schema **0.1.2** (`docs/schema/stb-intermediate/0.1.2/`), which adds a top-level `structures` array: id, `kind` tag, kn5-frame position, rotation, size and the mesh names.

- **Preview** (PR 3): `TerrainSession::set_structures` and `placed_structure_arrays` (in `terrain_session/walls.rs`) hand the boxes to the existing wall drawing as concrete, standing on the shown ground; `terrain_api.rs` sets them with the document on every sync.

## Follow-ups

- Collision (a per-structure switch; off by default, as for decor), library model id, snap, LOD and swap key come with the model library.
- Structures standing on the pit bridge or road (they stand on the ground only).

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
