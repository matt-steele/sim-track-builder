# Scenery: terrain fields for vegetation placement

**Done when:** Laguna and Cholla saves produce slope, aspect, solar load, flow accumulation, TWI, soil depth and erosion index, unit-tested on synthetic terrains, with a TWI and solar overlay in the 3D preview

**Status:** in progress (one PR; merged status is written when it merges)

## What exists now

- `stb_core::terrain_fields` (phase 1 of the vegetation design note): `compute_fields(&Heightfield, &SolarSpec) -> Fields` gives slope (deg), aspect (compass bearing of the downhill side, -1 on level ground), daily solar load (1 = level ground; no cast shadows), D8 flow accumulation (pits filled by priority flood, grid edge is the outlet), topographic wetness index, a rule-of-thumb soil depth (thin on steep, deep on wet flats) and the stream-power erosion index. Files: `slope.rs`, `solar.rs`, `flow.rs`, `wetness.rs`, `field.rs` (one map on the grid), `overlay.rs` (colour ramps and the overlay mesh). Constants (soil depths, TWI range, sun defaults) are named at the top of each file.
- `Editor::terrain_fields(&SolarSpec)` and `Document::natural_ground(layout, spacing)` build the natural ground (points, curves, relief, imported ground; before the road is fitted) on a 4 m grid with a 100 m margin round the road and compute the fields. `tests/terrain_fields.rs` runs it on the Cholla and Laguna saves (both photo-free copies in `tests/fixtures/`; Laguna's background photo was removed).
- 3D preview: a Fields menu in the options row (Off, Wetness, Sun) draws `field_overlay.gd`, one vertex-coloured mesh from `TrackSession.terrain_field_overlay(kind)`. Ground within 30 m of the road's edge is left out because the preview fits the ground into the road there. No shader file was touched.

## Facts the design note left open

- **Per-cell land cover cannot be sampled today.** `ImportedGround` (T-058) carries heights only; there is no land cover raster in the save or the DEM import. Imported land cover (soil class, allowed species) needs a new raster import beside the DEM one.
- **STBG-10 terrain layers and a streak mask:** the 0.3.0 `terrain` block has `material_map` (base slot R, overlay slot G, blend weight B), `color_map`, `hole_map`, plus vegetation `density_map`, `height_map`, `color_map` on the terrain grid. There is no mask for a manual brush or a streak; a streak mask would be a new map (or ride in the blend channel) and needs a format and schema change.

## Follow-ups

- Soil depth is a proxy; swap it for imported soil data when land cover import exists.
- Fields are on the natural ground only; the road's embankment ground is not described.
- Phase 2 (suitability rules and self-thinning) reads `Fields`.
