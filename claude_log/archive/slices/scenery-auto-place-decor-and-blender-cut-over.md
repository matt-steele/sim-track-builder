# Scenery: Auto-place decor and Blender cut-over (T-271, T-272, T-273, T-274)

**Done when:** Auto-place on Cholla Ridge makes the same kinds and similar positions as the Blender props step did (differences logged), a moved item survives a second Auto-place, scatter keeps clear of decor, and Blender no longer contains placement code or tests for it.

**Status:** merged (this PR: T-271, T-272, T-274); T-273 (Blender cut-over) follows in its own slice

## What exists now

### T-271 audit: what leaves `blender_plus` (done from reading the code, 19 Dec)

| File (under `blender_plus/`) | Does | Fate |
| --- | --- | --- |
| `src/stb_plus/props/slots.py`, `track.py`, `place.py`, `fit.py`, `config.py`, `props/placement.json` | Where each rule wants a prop, road frames and corners, fitting on built ground, the rules file | Leaves: ported to Rust Auto-place (T-272), then deleted with their tests (`test_props_place.py`, `test_props_rules.py`, `props_oval.py`) |
| `props/check.py` (board distance and keep-out checks) | Checks Blender's own placement | Leaves with placement; the editor's Auto-place report replaces it |
| `library/glyphs.py`, `hoardings.py`, `signs.py` (face drawing) | Draw sign and hoarding faces headless | Leaves: the editor draws faces (slice 1 strokes in `scenery/glyphs`); Blender keeps only weathering of the supplied face |
| `props/meshes.py`, `shadows.py`, `library/models*.py`, `props_*.py`, `catalogue.py`, `shaders.py`, `textures.py`, `mesh.py` | Library art, merge, contact shadows, materials | Stays: becomes "read decor list, fit art to each item's transform" |
| `build/dressing.py`, `service/` (marshal spurs) | Calls `build_props`, leads spurs to marshal posts | Stays, but reads marshal posts from the decor list instead of `build_props` |
| `scatter/` | Vegetation and rocks | Stays; its keep-out gains the decor footprints (T-274) |

Order of work: Rust Auto-place first (nothing breaks), then the Blender reader, then deletion.

### What this PR built

- **Auto-place core** (`crates/stb-core/src/scenery/autoplace/`): `rules` (every spacing and threshold, defaults from the old `placement.json`), `road` (edges, corners, start line, pit side), `slots` (boards, marshals, grandstands, poles, tyre runs, hoardings), `fit` (first allowed spot out from the edge, behind walls, clear of items), `place` (priority order, cones, gantry), `plan` (keep, replace, add counts).
- **Editor** (`editor/auto_place.rs`): `auto_place_plan` changes nothing; `apply_auto_place` is one undo step. Only `origin` auto, unlocked items in the chosen categories are replaced; moved, edited or locked items stay and new items keep clear of them.
- **UI**: the Decor card has Auto-place for the chosen category and for all, a plan row (keeps, replaces, adds, what found no room), Apply, Another layout (next seed) and Cancel (`ui/structure_panel.gd`, bridge `structure_api.rs`, `session/auto_place.rs`).
- **Keep-out (T-274)**: editor trees keep clear of every decor footprint; Blender scatter reads the contract's `decor` footprints (`blender_plus/src/stb_plus/build/decor_keepout.py`).
- Logic is checked on the stadium test layout; the Cholla Ridge comparison against Blender's old output is part of the cut-over slice, since both sides must run for it.

## Follow-ups

- **T-273, Blender cut-over (next slice, Python only):** `props/decor.py` turns the contract's `decor` entries into `PlacedProp`s (library model by kind, yaw is minus the item's `rotationDeg`, origin set so the model's box centre lands on the item centre); `build_props` uses them instead of the rules; delete `props/{place,slots,track,config}.py`, `props/placement.json`, the placement half of `fit.py`, `check.board_problems`, their tests; marshal spurs read posts from decor. Sign drawing (`library/{glyphs,signs,hoardings}.py`) leaves once the editor renders each face to a texture for the contract. Open: model scaling to the item's size.
- Timing: Auto-place with every category on Larkspur Downs (release build) takes about 125 ms and adds 92 items (the start gantry found no room).
- Ground slope is not checked by Auto-place (see its decision).
