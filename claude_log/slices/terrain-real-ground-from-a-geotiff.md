# Terrain: real ground from a GeoTIFF (T-058)

**Done when:** Importing a GeoTIFF elevation file (lat/long, UTM or Web Mercator; strips or tiles; uncompressed, LZW or Deflate) in the Land terrain card shapes the land round the track from the real heights at the track's place, with a shift and base height to line it up; it undoes, is saved in the .stbtrack, shows the same in the 3D preview, refuses bad or oversized files with a clear message, and a CI fixture with imported ground passes stb-validate and ground-gaps under the 5 km export time gate

**Status:** in progress

## What exists now

- `stb-core::dem` reads GeoTIFF elevation files: `DemFile` (the `tiff` crate under tight
  limits, `raster.rs`), the GeoTIFF keys and projections (`crs.rs`: lat/long, UTM, Web
  Mercator), georeferencing (`georef.rs`), window reads of only the strips or tiles needed
  (`window.rs`), the earth maths (`geodesy.rs`: tangent plane, UTM, Web Mercator) and
  `import_heights`, which samples a file over a plan area into a `ground::HeightGrid`
  (16-bit levels, Catmull-Rom between nodes, `ground/height_grid.rs`).
- Tests write their own GeoTIFFs (`dem/test_tiff.rs`: strips or tiles, Deflate, floats or
  integers); the reader was also checked by hand on a Copernicus GLO-30 tile.

## Follow-ups

- None yet.
