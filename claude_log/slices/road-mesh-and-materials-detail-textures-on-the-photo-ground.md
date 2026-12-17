# Road mesh and materials: detail textures on the photo ground (T-241)

**Done when:** on a track with a site photo, the land's colour is the photo and its detail is picked by the photo's local colour (lawn where green, dry dirt where brown, scrub where olive, gravel where grey), blended smoothly, in the export and the 3D preview, inside the texture budget

**Status:** in progress (PRs 1/3 to 3/3 open)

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

- **PR 2 (export):** with a site photo `export::land_layers` makes the mask (`class_mask` at
  a quarter of the photo macro's side, BC3) and three extra detail layers (`land_dirt.dds`,
  `land_scrub.dds`, `land_gravel.dds`, BC1 at half the export side, one thread each);
  `LayerTextures::land_details` (`None` without a photo) lets `grass_material` bind
  grass, dirt, scrub and gravel to the four detail slots in the mask's channel order.
  `GroundMaterial::SitePhoto`'s own detail (the grass slot) is now the neutral lawn, not
  the grain. The budget counts the extra layers and the bigger mask for every export
  (`texture_bytes`; so a track with no photo may fit a smaller side than before when it is near the 40 MiB budget); on Cholla with the synthetic photo they add 219 KB at the default side.

- **PR 3 (preview):** `LandMacro` carries the `mask` (same `class_mask` as the export);
  `RoadWear.land_rgba` returns it as `mask`; `TrackShaders.photo_land_textures()` names the
  land's four detail textures (from the export's own material,
  `shading::photo_land_shading`), and `texture_rgba` makes `land_dirt.dds` and the other
  extras. `TrackMaterials._bind_land_macro` binds the mask and the four details when the
  photo arrives and the plain ones when it goes. `track_multilayer.gdshaderinc` reads the
  mask over the land's square, like the photo (the ground tiles have UVs of their own).

## Follow-ups


## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

- Tune the class colours (`LandClass::prototype`, `CHROMA_SIGMA`) on real aerials, and look
  at the result in AC and Formula Libre on Matt's PC, supervised (queue with T-166).
- Visual goldens: none changes unless a golden uses the site photo ground
  (`scripts/goldens.sh request <pr>`).
- T-219 (track-edge blend) can read `class_mask` to blend the road's edge into the ground class beside it.
