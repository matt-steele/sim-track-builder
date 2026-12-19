# Scenery: species LODs and impostors (STBG-14)

**Done when:** every vegetation species of the scatter packs has a LOD chain and a headless-baked impostor atlas, written as .glb and .png files by 'stb-plus species', plus the grass blade asset with cylinder normals (STBG-14)

**Status:** in review (one PR)

## What exists now

`stb-plus species OUT_DIR [--grid N] [--cell-px N]` writes a species library for every registered scatter pack
plus the grass blade: `meshes/<species>_lod<n>.glb`, `impostors/<species>.png` (colour) and `_normal.png` (packed
world normals), and `species.json` listing, per species, the mesh files, switch distances, cull distance and the
atlas layout (hemi-octahedral, grid, cell size, frame radius, centre). Paths match the .stbg folders, so the
packager (STBG-22) copies them and fills the manifest's `meshes`, `lod_groups` and `instances.impostor`.

Code: `blender_plus/src/stb_plus/species/` (`atlas` layout maths, `raster` software renderer, `impostor` bake and
colour bleed, `blade` cylinder normals, `chain` species and LODs, `gltf` writer, `library`, `run`); tests
`tests/test_species_*.py`. Species ids are `<region>_<model>` (`arid_tree_a`, `temperate_shrub_b`); rocks are not
species here. Decisions: `claude_log/decisions/scenery-species-lods-and-impostors.md`.

## Follow-ups

- Format addition planned in the .stbg spec: impostor atlas layout fields (read them from `species.json`, STBG-15 and 16).
- The runtime shader that picks and blends cells (STBG-15/16) and normals in the grass renderer are not here.
- Packaging into a .stbg waits for STBG-22's handoff spec; STBG-4's high-poly sources could later replace the card meshes as the bake input.
