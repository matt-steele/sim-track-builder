# Road mesh and materials: no photo road beside ours (T-219)

**Done when:** on a track with a site photo, the land under our road's edge takes the ground colour beside it, so the photo's own road, kerbs and lines do not show next to our road, in the export and the 3D preview

**Status:** merged (PR #403; memory and time follow-up in the wrap-up PR)

## What exists now

- **Cause:** the site photo shows the real road, kerbs and lines; our road never matches
  its edge exactly, so a strip of the photo's road showed beside ours.
- **Fix:** `site_photo::clear` (`road_footprint`, `fill_covered`). `SitePhoto::macro_image`
  now takes the road's frames. Pixels our road covers, plus `EDGE_MARGIN_M` (4 m) each side
  for kerbs and lines, take the colour of the nearest uncovered pixel (a two-pass nearest
  search; the colour is a masked 5 by 5 box average so a fleck is not streaked). The class
  mask is made from the cleared image, so the road's edge is classified as the ground beside
  it. Export (`land_layers`, `export::land_macro`) and the 3D preview (`Editor::land_macro_image`)
  use the same call.

## Follow-ups

- The pit lane and drivable areas' own edges are not cleared (only the main road's frames);
  a pit lane photographed beside the track may still show.
- The 4 m margin is a constant, not per kerb width; wide kerbs (T-232 to T-234) may need it.
- Look at it on a real aerial in the app (visual golden only changes if one uses the photo ground).
- T-209, T-210, T-211 and T-190: ticket text is in the private tracker; not started.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
