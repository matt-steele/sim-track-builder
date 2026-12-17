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
