# Terrain: real ground from a GeoTIFF (T-058)

**Done when:** Importing a GeoTIFF elevation file (lat/long, UTM or Web Mercator; strips or tiles; uncompressed, LZW or Deflate) in the Land terrain card shapes the land round the track from the real heights at the track's place, with a shift and base height to line it up; it undoes, is saved in the .stbtrack, shows the same in the 3D preview, refuses bad or oversized files with a clear message, and a CI fixture with imported ground passes stb-validate and ground-gaps under the 5 km export time gate

**Status:** paused (2026-12-16, usage limit). PRs 1/3 and 2/3 are open; the 3/3 work
(Godot UI) is pushed on `claude/project-thread-wdvk7v-3` with local checks green but no PR
yet. To resume: open 3/3 on top of 2/3, check CI, and hand all three to the reviewer.

## What exists now

- `stb-core::dem` reads GeoTIFF elevation files: `DemFile` (the `tiff` crate under tight
  limits, `raster.rs`), the GeoTIFF keys and projections (`crs.rs`: lat/long, UTM, Web
  Mercator), georeferencing (`georef.rs`), window reads of only the strips or tiles needed
  (`window.rs`), the earth maths (`geodesy.rs`: tangent plane, UTM, Web Mercator) and
  `import_heights`, which samples a file over a plan area into a `ground::HeightGrid`
  (16-bit levels, Catmull-Rom between nodes, `ground/height_grid.rs`).
- The document keeps it as `ground::ImportedGround` (`ground/imported.rs`: file name,
  base height, shift, shared grid), saved as `terrainImport` (`editor/terrain_import.rs`).
  `Landform::with_imported` puts it in place of the flat plane, so the export's land and
  the 3D preview (`TerrainSession::set_imported`) use it. `Editor::import_ground`,
  `align_imported_ground`, `remove_imported_ground` (`editor/terrain_import_state.rs`)
  are undo steps; the import needs the Sky card's place and starts the base height level
  with the road. The app session (`stb-godot/src/session/ground_import.rs`) imports from a
  path and makes a shaded picture of the ground for the map.
- CI exports and validates `ground-import-circuit.stbtrack`
  (`stb-validate/tests/golden_ground_import.rs`, `scripts/validate-exports.sh`).
- Tests write their own GeoTIFFs (`dem/test_tiff.rs`: strips or tiles, Deflate, floats or
  integers); `stb-core/tests/fixtures/hills-45n-7e.tif` is one of them on disk for the
  app's tests. The reader was also checked by hand on a Copernicus GLO-30 tile.
- The Land terrain card has a **Real ground** section (`godot/ui/terrain_import.gd`, bridge
  `stb-godot/src/ground_api.rs`): import or replace a GeoTIFF, remove it, base height and
  shift east/north spins. The map draws the imported ground as a hillshade under the
  layout (`terrain_view.gd`, `_draw_ground`), rebuilt only when the ground changes.

## Follow-ups

- Set road heights from the imported ground (Elevation feature).
- National grids beyond UTM and Web Mercator (for example the British National Grid).
- Import off the main thread for very large files.
- Average fine lidar (under 4 m) instead of sampling it.
- AC check of a real-ground export on Matt's PC.
