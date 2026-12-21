# Road mesh and materials: better look without photos (T-175)

**Done when:** an export's road macro darkens along the AI line, more into braking zones and fast corners, it passes stb-validate, and the 3D preview shows the same wear at the same place

**Status:** merged (PRs 1/3 to 3/3 on main)

## What exists now

- The 3D preview draws a circuit's road from the export's lap start (`Editor::export_lap`,
  `TerrainSession::set_lap`, `lap_frames`), so its road atlas pieces match the export's.

- (Its single darkening band was replaced by g-load layers; see
  `road-mesh-and-materials-road-wear-painted-from-g-load.md`.)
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
- The preview makes the 2,048 px macro's mip maps on the main thread when a new image
  arrives (tens of ms once per settled edit); they could be made on the worker.
