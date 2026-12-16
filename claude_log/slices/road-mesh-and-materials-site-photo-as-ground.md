# Road mesh and materials: site photo as ground (T-218, T-210)

**Done when:** choosing Site photo as the ground material shows the background photo's own pixels, aligned to where it lies on the map, as the land and grass areas in the 3D preview and the export (inside the texture budget, checked on the photo-free Cholla fixture plus a synthetic photo), and adding a photo needs the user to accept the rights notice first

**Status:** merged (PRs #335, #336, #340)

## What exists now

- **PR 1 (core):** `photo::decode_image` reads JPEG (`zune-jpeg`) and PNG into an
  `Image`; `ImageAsset::pixels` decodes once and shares the result between undo snapshots.
  `site_photo::SitePhoto::macro_image(frame, side)` lays the photo on the land's
  `PlanFrame` square where the map shows it (turned and scaled as placed, north up),
  fading to the photo's average colour over `EDGE_FADE_M` inside its edge. The land macro
  is made at `site_photo::macro_side` (2x the export side, at most 2,048 px) and the
  texture budget counts it. To pay for it, the masks and the land's neutral macro are now
  one block (4 px) like the areas' plain maps; they were flat 1,024 px fills.
- **PR 2 (save and export):** `GroundMaterial::SitePhoto` (id `site_photo`, label "Site
  photo"; its detail is the near-white `grain`, no library texture). The photo is the
  track's background photo: `Document::site_photo()` decodes it, `with_ground_material`
  puts it in `ExportSpec::land_photo`, and `export::land_macro` makes the land's
  `land_macro.dds` over `land_plan` (the same square the land's UVs use). Choosing the
  site photo with no readable photo is refused (`Editor::set_ground_material`); a track
  that chose it and then lost its photo exports the lawn. The photo's `hidden` and
  `opacity` only affect tracing, not the ground. Cholla Ridge plus a made-up photo
  exports and validates at the default side inside the budget
  (`stb-validate/tests/ground_material.rs`). Macro and encode add about 90 ms at the
  default side (180 + 130 ms at 2,048 px).

## Follow-ups

- **PR 3 (app):** the Ground material picker lists Site photo, off (with a tooltip) until
  the track has a background photo (`needs_photo` in `ground_material_options`). Adding or
  replacing a photo first shows the rights notice (`ui/photo_rights_dialog.gd`; the text is
  `photo::RIGHTS_NOTICE`, Matt's wording, read through `TrackSession.photo_rights_notice`)
  and the file picker opens only after "I confirm". The 3D preview's land macro comes
  from the road-wear worker (`WearImages.land`, `RoadWear.land_rgba`), and the multilayer
  shader reads the base colour by world position over `plan_macro_origin` and
  `plan_macro_size` when they are set (the preview's ground tiles have UVs of their own).
  The tiles draw a copy of the land material, so `PreviewView._refresh_ground_material`
  now copies it again whenever the ground material or the photo macro changes (the
  ground material choice of T-216 only reached the tiles on reopening before). A unit test
  checks the preview's land macro equals the export's (`editor/wear/tests.rs`).
- `fit_side` counts only the textures `texture_bytes` knows; trees, walls and kerbs bring a
  1,024 px export over the validator's 40 MiB even on lawn (not caused here). The photo
  adds 2.1 MB at that side.
- The photo's own road and kerbs show on the land beside the road edge (T-219, track-edge blend).
- Visual goldens: the Land terrain card's hint is longer (`scripts/goldens.sh request <pr>`).
- Photos in WebP can be traced over but not used as ground (see DECISIONS).
- AC and Formula Libre look of the photo ground, on Matt's PC, supervised (queue with T-166).

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
- Photo decode refuses a header claiming over `MAX_DECODE_SIDE` (4,096 px) before allocating (found in review of #335).
