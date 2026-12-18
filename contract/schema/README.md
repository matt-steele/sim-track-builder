# stb-intermediate schema

The pinned version is **0.1.4**, published by Sim Track Builder at `docs/schema/stb-intermediate/0.1.4/schema.json` (byte copy here; `PIN.json` holds its hash). Upstream's README lists what each version added: 0.1.1 `physics.meshes`, `terrain.source`, `areas[].resolved`; 0.1.2 the required `structures` list; 0.1.3 the optional `aerialPhoto` (never used here: CLAUDE.md hard rule 5); 0.1.4 the optional `racingLine`: per-point g-loads and speed along the AI line (the rubber model's load input).

The notes below are about the 0.1.0 draft the project started from.

`stb-intermediate.schema.json` (JSON Schema 2020-12) describes the document the editor would export for Blender: the resolved centreline plus the semantic layout, with stable ids. Base: the `.stbtrack` scenario (format `stb-track`, version 2) and `stb-core`'s centreline `Frame`. It was drafted from the repo at `08b5e09` and the three fixtures.

- **Not emitted yet.** `fixtures/` has `.stbtrack` sources and AC export zips; `examples/` has an illustrative document. The emitter is proposed as `stb-export intermediate`.
- **Semantic names kept** from the editor (`kerbs`, `walls`, `runoffAreas` becomes `areas`), enums copied from real files (kerb profile flat/ramp/rounded; wall kind armco/catchFence/concrete/tyreWall; area surface asphalt/grass/gravel/sand; weather clear/scatteredCloud/overcast).
- **Resolved additions** (`centreline.samples`, `sRange`, `p`, `pitLane.path`, `grid`, `timing`, `terrain.heightmap`, `physics`) do not exist in the `.stbtrack`; the upstream emitter would compute them.
- **Versioning:** semver in `schema.version`; consumers refuse another major.
- **Unknowns to confirm upstream:** sample spacing, whether `side` is emitted, pit lane resolved path shape, heightmap sidecar format.
- Upstream home proposal: `docs/schema/stb-intermediate/<version>/schema.json` in `sim-track-builder`. No PR opened.
