# Road mesh and materials: better look without photos (T-175)

**Done when:** an export's road macro darkens along the AI line, more into braking zones and fast corners, it passes stb-validate, and the 3D preview shows the same wear at the same place

**Status:** merged (PRs #265, #263, #264); AC look of the wear pending in Matt's supervised window

## What exists now

- The 3D preview draws a circuit's road from the export's lap start (`Editor::export_lap`,
  `TerrainSession::set_lap`, `lap_frames`), so its road atlas pieces match the export's.

- The export paints road wear into `road_macro.dds` (`stb-core::wear`, called from
  `export::road_macro`): a rubber band over the AI line's points (`fast_lane_points`),
  darker with the combined lateral and braking g, wider under braking, at 4 times the
  texture side. Pit lane columns stay white.

- The 3D preview draws the same wear: `Editor::road_macro_image` paints it from the
  export's lap, AI line and pit lane; `RoadWear` (`road_wear.rs`, `road_wear_api.rs`)
  paints it on a newest-only worker after each edit, and `preview_view.gd` polls it
  into the road material (`track_materials.set_road_macro`). Picture: project file
  `road-wear/road-wear-laguna.png`.

## Follow-ups

- Terrain colour drift and baked ambient shadow (the rest of T-175).
- AC and Formula Libre look of the wear on Matt's PC, supervised: band strength (45%
  darkest), width, and that it sits on the AI line in AC (queued with T-166).
- Review nits from #263: a sweep test comparing the DDS solid-block shortcut with a
  per-block encode over many colours; `wear/track.rs` `nearest_ahead` never advances if
  road frames are more than 40 m apart (latent: frames are at most 2 m apart today;
  always allow the next frame); `wear/paint.rs` repeats the block side and bytes per
  pixel constants; `f64::hypot` in `wear/load.rs` may round differently across platforms.
- The preview makes the 2,048 px macro's mip maps on the main thread when a new image
  arrives (tens of ms once per settled edit); they could be made on the worker.
