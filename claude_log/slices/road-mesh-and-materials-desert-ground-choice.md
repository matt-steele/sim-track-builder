# Road mesh and materials: desert ground choice (T-216)

**Done when:** a track can choose dry dirt or scrub ground from the bundled CC0 library (licence recorded per file, inside the texture budget), the choice is saved in the track, used by the export and the 3D preview, and checked on the photo-free Cholla fixture

**Status:** in progress

## What exists now

- **PR 1 (library):** two more CC0 Poly Haven maps in `crates/stb-core/assets/textures/`
  (`dry_dirt.png`, `scrub.png`, about 5.4 MB together) with licence records in
  `manifest.json`; `LibraryTexture::{DryDirt, Scrub}`; `texture::GroundMaterial` (lawn,
  dry dirt, scrub: ids, labels, the library texture behind each).

## Follow-ups

- PR 2: export and saved track. PR 3: app card and preview, Cholla fixture check.
- Ground taken from the user's photo is T-218, not this slice.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
