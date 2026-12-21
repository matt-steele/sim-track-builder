# stb-intermediate schema

The contract between Sim Track Builder and the Blender Toolkit: one JSON document that
holds the layout the editor knows (elements, kerbs, walls, areas, pit lane, grid, timing,
terrain, sky, trees) together with the road the core resolved from it (the centreline
frames the exporter builds meshes from). JSON Schema 2020-12.

| Version | Folder | What changed |
| --- | --- | --- |
| 0.1.0 | [`0.1.0/`](0.1.0/schema.json) | The draft the Blender project started from. Kept byte for byte. |
| 0.1.1 | [`0.1.1/`](0.1.1/schema.json) | Additive only: `physics.meshes`, `terrain.source`, `terrain.heightmap.format`, `areas[].resolved`, `custom` as a kerb profile, an area outline of one point, and descriptions of the height grid axes, the closed lap and the 25 profile columns. A 0.1.1 document passes the 0.1.0 schema unless it has a custom kerb or a one-point area. |
| 0.1.2 | [`0.1.2/`](0.1.2/schema.json) | Additive only: a top-level `structures` array of simple placed structures (grandstand, building, gantry, wall), each with its tag (`kind`), position, rotation, size and the `.kn5` meshes standing in for it. A 0.1.2 document always carries the `structures` key (an empty list for none), which the 0.1.1 root does not allow, so readers pinned to 0.1.1 must move to 0.1.2. |
| 0.1.3 | [`0.1.3/`](0.1.3/schema.json) | Additive only: an optional top-level `aerialPhoto` naming the aerial photo's image file in the packet, with its plan centre, size and turn so it can be draped over the terrain. A 0.1.3 document passes the 0.1.2 schema only when it has no `aerialPhoto`. |
| 0.1.4 | [`0.1.4/`](0.1.4/schema.json) | Additive only: an optional top-level `racingLine` with the racing line's speed, lateral g and longitudinal g as parallel arrays (one entry per evenly spaced point, plus positions). A 0.1.4 document passes the 0.1.3 schema only when it has no `racingLine`. |
| 0.1.5 | [`0.1.5/`](0.1.5/schema.json) | Additive only: optional top-level `look` (post-processing, light strength and ground look settings) carried from the track file for the .stbg export. A 0.1.5 document passes the 0.1.4 schema only when it has no `look`. |
| 0.1.6 | [`0.1.6/`](0.1.6/schema.json) | Additive only: optional `layers` (0 to 3 energy diffusion layers) and `adSurface` on a wall, for the metal barrier. A 0.1.6 document passes the 0.1.5 schema only when no wall has either. |

Rules for changing it:

- Semver in `schema.version`. A reader refuses another major version. Adding an optional
  field is a minor change; a new folder is added and the old one stays.
- A published `schema.json` is never edited. Change it by adding the next version's folder.
- The exporter writes the newest version. `stb-export blender` and File > Export to >
  Export to Blender Toolkit validate their own output against it in tests
  (`crates/stb-core/tests/schema_files.rs` checks the files themselves).

Conventions (full text in each field's `description`): positions are the kn5 world frame in
metres, Y up, x east, z south; `s` is metres along the lap from the start line; a closed
lap does not repeat its first sample.
