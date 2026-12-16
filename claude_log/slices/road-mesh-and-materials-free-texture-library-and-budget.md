# Road mesh and materials: free texture library and budget (T-200, T-201)

**Done when:** an export's road, grass, gravel and sand detail textures come from a bundled CC0 library with a licence record for every file, and an export's textures stay within a size budget that stb-validate checks

**Status:** in progress (PR stack of two, in review)

## What exists now

- **Size budget (PR 1, T-201):** `stb-core::export::budget` works out an export's texture
  bytes from the formats and sides alone (`texture_bytes`, `dds_file_size`) and `fit_side`
  halves a too-big side until it fits. `ExportSpec::texture_budget_bytes` (default 40 MiB,
  `DEFAULT_TEXTURE_BUDGET_BYTES`) is applied in `checked_side`, so every export path obeys
  it: a 4,096 px request becomes 1,024 px. `stb-validate`'s `textures` check warns when a
  model's textures pass the default budget.
- **CC0 library (PR 2, T-200):** four Poly Haven 1K diffuse maps in
  `crates/stb-core/assets/textures/` (asphalt, grass, gravel, sand; about 10 MB in the
  repo) with `manifest.json` (author, source URL, `CC0-1.0`, original file and MD5) and a
  README on how to add one. `texture::library::LibraryTexture` decodes and resizes each to
  any side; `SurfaceTexture::image` uses them for the road, grass, gravel and sand and for
  the detail normal maps made from asphalt and grass. Tests fail if a file has no CC0
  record, a record has no file, or a field is empty. The 3D preview follows (same images).
  The old procedural `asphalt`, `grass`, `gravel` and `sand` stay in `texture::procedural`
  (unused by the export now, still tested).

- **Grass colour:** Poly Haven's grass scans are all dry and brownish (the greenest of the
  five I measured, Grass Path 2, averaged RGB 141,129,99), so `LibraryTexture::Grass` is
  scaled per channel at load to a lawn-green average (`GRASS_TARGET_MEAN`), keeping the
  scan's variation. The stored file is unchanged.

## Follow-ups

- Visual goldens (`ui_preview_3d` and friends) change with the new textures: take them
  with `scripts/goldens.sh` after CI runs.
- Sides above 1024 px repeat pixels, so a 2K export gains size but no detail (the budget
  keeps exports at 1,024 px or less anyway). Decoded images are not cached (about 15 ms
  each, cached DDS bytes follow the existing per-kind cache) to avoid 16 MB held for good.
- Runoff and kerbs stay procedural. HDRI skies are a later slice (T-202); an in-app
  satellite download is won't-do (licensing).
- Poly Haven's licence page could not be opened from the build sandbox (host blocked);
  the CC0 claim rests on Poly Haven's published API guide. Worth one look by a person.

- No setting in the app for the budget yet (the CLI and `ExportSpec` have it).
