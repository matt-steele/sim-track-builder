# Walls and barriers: editor-built barrier models (T-291)

**Done when:** A polished Cholla export shows the editor-built Metal barrier (with layers) and tyre wall, matching the editor preview, with no barrier geometry generated in the Blender stage

**Status:** in review (one PR, two commits: editor geometry, then Blender removal)

## What exists now

Pipeline: Editor (wall model creation) -> Blender polish scene -> AC and Godot (.stbg). The shapes
are authored in the editor; Blender polishes and never invents them (TP-FR-45).

- `crates/stb-core/src/wall/detail/` builds the real shapes: the Metal barrier's three ribbed W-beam
  rails (swept along the wall, double sided) on square posts every 3 m (`rails.rs`); tyre walls as rows
  of 4 to 5 high stacks behind a thick sheet with bolt heads (`tyres.rs`); diffusion layers' red
  standoffs as separate blocks with gaps (`blocks.rs`). Crash layers, concrete and catch fence stay boxes.
  `detail_meshes` is the one entry; `has_detail` says which looks use it.
- Export (`scene/wall.rs`): a detailed part keeps its box as the collision mesh `NNWALLn`, not drawn,
  and the shape is written as drawn-only meshes `WALLDETAILnn_k` (no leading digits, so AC reads them
  as visual). The 3D preview (`terrain_session/walls.rs`) calls the same function, so it matches the export.
  Textures reuse the existing wall looks (rail steel, tyre sheet band, red standoff).
- Blender: the barrier node groups, their plan, read-back and covering logic are deleted
  (`build/barrier_*.py`, `build/barriers.py`, `blender/barrier_*.py`, `blender/barriers.py` and tests).
  The `WALLDETAIL` meshes pass through as editor graphics; the WALL boxes are no longer hidden by this stage.
  Edge pack materials stay for kerbs. CSP alias `WALLDETAIL` -> WALL.
- PR 574 (layers, ad and urethane in Blender) is superseded by this and is closed unmerged.

## Follow-ups

- Not run here: the Blender-dependent tests (`blender_plus/tests/blender/`), and a polished Cholla export
  and an AC drive. Matt's AC test window should look at rails, tyre walls and layers.
- Polish of the materials (bolt and sheet colour, rubber, galvanised steel) is Blender's next step; today
  the shapes use the editor's textures.
- `walls[]` in the contract does not list mesh names yet; Blender passes `WALLDETAIL*` through by name.
- Tyre walls draw only what shows (top tyre of each stack, full stacks at row ends), capped at 800 vertices a metre by a test.
