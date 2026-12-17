# Road mesh and materials: detail textures on the photo ground (T-241)

**Done when:** on a track with a site photo, the land's colour is the photo and its detail is picked by the photo's local colour (lawn where green, dry dirt where brown, scrub where olive, gravel where grey), blended smoothly, in the export and the 3D preview, inside the texture budget

**Status:** in progress (PR 1/3, core)

## What exists now

- **Idea (Matt):** the site photo is the land's base colour only; detail textures are
  picked by the photo's local colour (grass where green, dry dirt where brown, and so on).
  The land's multilayer material already has four detail layers weighted by a mask
  (R, G, B, A), which the land filled with one detail until now.
- **PR 1 (core):** `site_photo::classes`: `LandClass` (Grass, DryDirt, Scrub, Gravel; the
  mask's channels in that order, each with a library texture), `class_weights(rgb)` (a
  Gaussian of the chromaticity's distance to each class's colour, shared out to sum to 1,
  so brightness does not change the class and dark pixels go to Scrub) and
  `class_mask(colour, side)` (block-averages the land's colour image down, classifies,
  smooths one pixel). `texture::neutral` makes a library scan a grey detail averaging 230
  with 60% of its contrast, so over a photo it adds texture and no second tint;
  `LandClass::detail(side)` is flatten then neutral.

## Follow-ups

- PR 2: export (mask and details in the land material, budget, validator). PR 3: preview.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
