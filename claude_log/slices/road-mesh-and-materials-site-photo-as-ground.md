# Road mesh and materials: site photo as ground (T-218, T-210)

**Done when:** choosing Site photo as the ground material shows the background photo's own pixels, aligned to where it lies on the map, as the land and grass areas in the 3D preview and the export (inside the texture budget, checked on the photo-free Cholla fixture plus a synthetic photo), and adding a photo needs the user to accept the rights notice first

**Status:** in progress (PR 1 of 3 open)

## What exists now

- **PR 1 (core):** `photo::decode_image` reads JPEG (`zune-jpeg`) and PNG into an
  `Image`; `ImageAsset::pixels` decodes once and shares the result between undo snapshots.
  `site_photo::SitePhoto::macro_image(frame, side)` lays the photo on the land's
  `PlanFrame` square where the map shows it (turned and scaled as placed, north up),
  fading to the photo's average colour over `EDGE_FADE_M` inside its edge. The land macro
  is made at `site_photo::macro_side` (2x the export side, at most 2,048 px) and the
  texture budget counts it. To pay for it, the masks and the land's neutral macro are now
  one block (4 px) like the areas' plain maps; they were flat 1,024 px fills.

## Follow-ups

- AC and Formula Libre look of the photo ground, on Matt's PC, supervised (queue with T-166).

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
