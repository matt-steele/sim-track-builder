# Road mesh and materials: ground repeat hidden (T-235)

**Done when:** lawn, dry dirt and scrub show no obvious tile grid from above or driver height in the export and the 3D preview, inside the texture budget

**Status:** in progress (PR 1/1 open)

## What exists now

- **Cause:** the ground detail (lawn, dry dirt, scrub) repeats every 10 m, and each scan had
  slow dark blotches and loud tufts that read as a grid of copies. The land's macro was a flat
  white fill, so nothing broke the repeat. AC's shaders cannot change, so the fix is in the images.
- **`texture::ground_variation`:** `flatten` takes slow blotches out of a tileable detail
  (wrapped box blur, per channel, mean kept) and softly limits tufts and pebbles (`ease_landmarks`);
  `GroundMaterial::detail` applies it to every library ground (so the export, the grass normal
  map and the preview all follow). `drift` is the land's no-photo macro colour: never-repeating
  light/dark and warm/cool patches (4 km to 4 m) over the whole land square, 1,024 px BC1
  (`SurfaceTexture::LandMacro`, `DRIFT_SIDE`). It only darkens (a macro cannot brighten),
  by up to 30%. A site photo still replaces it. The budget already counted the land macro at a
  photo's size, so it is unchanged.
- The preview reads the same `land_macro.dds` and grass detail, so it matches the export.

## Follow-ups

- Look from driver height in Formula Libre and AC on Matt's PC, supervised (queue with T-166);
  the 10 m repeat of fine detail can still be found by a careful eye close up.
- If more is wanted: a stochastic (random rotation per tile) sample in `track_multilayer`
  would help the preview and Formula Libre only; AC's shader is fixed.
- Visual goldens that show ground change: take them with `scripts/goldens.sh`.
- T-219 (track-edge blend) can build on `drift` for the land macro.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
