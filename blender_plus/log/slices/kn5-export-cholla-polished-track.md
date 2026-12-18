# KN5 export: Cholla polished track to kn5

**Done when:** the Cholla build writes an AC package whose kn5 comes from this project's writer, carries the conformed road, hides only the physics meshes that road replaces (by their render flags), and passes the output checks in CI.

**Tickets:** T-10 (writer), T-15 (polished road in the kn5), T-16 (package and output checks). Requirements FR-12, FR-13, FR-22, NFR-7.

**Stack:** built on #5 (render-flag passthrough, slice 1).

1. kn5 writer with a byte-for-byte round trip on every fixture kn5 (T-10).
2. Road meshes for the kn5 (normals, tangents, UVs, kerb strips) and the polished kn5 assembled (T-15).
3. Package writer, output validation, `stb-plus export`, the Blender build writing the package, docs (T-16).

## Status

- PR 1: the writer encodes every record from parsed values; all four fixture kn5 files (Cholla 08b5e09 and r2, Aurelia cape and hillclimb) come back byte-identical.
- PR 2: road chunks become kn5 meshes (normals, UV tangents, the editor's road UVs and material) under a `polish_road` dummy in the editor's kn5; only the `ROAD` physics meshes are hidden. On Cholla r2 the first chunk's first vertex, normal and UV match the editor's first road vertex.
- PR 3: `export_package` writes `<track id>/` (polished kn5 plus every other file copied) and reads it back through `output_problems`; `stb-plus export` and the Blender build both write it. Cholla r2: 17 road chunks, `01ROAD1` to `04ROAD4` hidden, every check passes, about 20 s on the CLI.

## Next

- Tier 1 materials (T-6): CC0 textures, DDS encoder, AO into the kn5 (KN5-GAPS items 4 to 6).
- Queue for Matt's supervised AC and Formula Libre test: load `cholla_ridge/` from the CI artifact `cholla-ridge-ac`, drive a lap, compare with the editor's export.
- Formula Libre profile (T-11) decides whether the road should move to its own kn5.
