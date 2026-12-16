# Road mesh and materials: desert ground choice (T-216)

**Done when:** a track can choose dry dirt or scrub ground from the bundled CC0 library (licence recorded per file, inside the texture budget), the choice is saved in the track, used by the export and the 3D preview, and checked on the photo-free Cholla fixture

**Status:** in review (PRs #311, #315, and the app PR)

## What exists now

- **PR 1 (library):** two more CC0 Poly Haven maps in `crates/stb-core/assets/textures/`
  (`dry_dirt.png`, `scrub.png`, about 5.4 MB together) with licence records in
  `manifest.json`; `LibraryTexture::{DryDirt, Scrub}`; `texture::GroundMaterial` (lawn,
  dry dirt, scrub: ids, labels, the library texture behind each).
- **PR 2 (save and export):** the track's `groundMaterial` save field (id text, written only
  when not lawn; `editor::ground_material`), `Editor::set_ground_material` (one undo step,
  no layout rebuild), `ExportSpec::ground_material`. Only `SurfaceTexture::{Grass,
  GrassNormal}` follow it (`ground_for`, `image_for`), under the same `grass.dds` and
  `grass_nm.dds` names, so materials and shaders are unchanged. The texture cache keys on
  the material (`encoded_for`); sizes and the budget are identical for every material.
- **PR 3 (app):** the Land terrain card has a Ground material picker
  (`ui/terrain_ground_material.gd`, choices from `TrackSession.ground_material_options`;
  `ground_material` and `set_ground_material` bridge in `ground_material_api.rs`). The 3D
  preview follows: `TrackMaterials.set_ground` remakes `grass.dds` and `grass_nm.dds`
  (`TrackShaders.ground_texture_names`, `texture_rgba_on`) and rebinds them on the
  materials already built; `preview_view.rebuild` calls it. Cholla Ridge (the photo-free
  fixture, #308) exports and validates on every material at the same `.kn5` size
  (`crates/stb-validate/tests/ground_material.rs`).

## Follow-ups

- Look of the dirt and scrub in Formula Libre and AC on Matt's PC, supervised (queue with T-166).
- Visual goldens: the card gains a row, so `ui_*` goldens that show the Land terrain card may need `scripts/goldens.sh`.
- The lawn is the only tinted material; dry dirt and scrub are the scans as shipped.
- Ground taken from the user's photo is T-218, not this slice.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
