# Scenery: library models for structures (T-252)

**Done when:** A structure can pick a library model by id, snap to the surface, and use the model's LOD in the 3D preview and the AC export

**Status:** in review (one PR, a commit for each step)

## What exists now

- **Catalogue** (`stb-core::scenery::library`): `MODELS` lists the ids of Blender's library (`stb_plus.library.models`): grandstand, start_gantry, light_pole, hoarding, marshal_post, cone, distance_board_{300,200,100,50}. Each row has its kind, its `Snap` (ground or road) and the swap distance. `Lod` is `High` or `Low`.
- **Saved:** `Structure.model` (optional id, omitted when unset, so old files read as none). `check` refuses an unknown model or one for another kind. Changing the kind clears a model that no longer fits.
- **Editor:** `Document::set_structure_model` (`editor/structure_model.rs`), one undo step; picking a model sets `on_road` from its snap (T-253 does the standing). Bridge: `TrackSession.set_structure_model`, `models_for_kind`, the view's `model`.
- **Low variant:** `structure_beams_lod(s, base, Lod::Low)` is one box round the whole item, named `STRUCT_<kind>_<id>_lod1_1`.
- **Export:** a structure with a model writes its detailed boxes with kn5 `lod_out` = swap distance and the low box with `lod_in` = swap distance (`lod_out` 0 is no limit). The solid copy for collision is unchanged. The contract (0.1.4, additive) gains the decor entry's `model` `{id, swapDistanceM, lowMeshes}`.
- **Preview:** `TerrainSession::set_structure_lod` (bridge `TerrainPreview.set_structure_far_detail(far)`) draws the low variant of every item that has a model; items with no model are unchanged.

## Follow-ups

- The model picker in the inspector and a far-detail toggle in the 3D view (GDScript; the bridge calls exist).
- Blender should replace the boxes by the named model and its `_lod1` variant using `decor[].model` (the cut-over slice, T-273, owns `props/decor.py`).
- The low variant is a plain outline box; real low-detail art comes from Blender.
