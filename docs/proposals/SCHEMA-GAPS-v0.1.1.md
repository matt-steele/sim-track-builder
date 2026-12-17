# Schema gaps found while producing the Cholla packet (notes for v0.1.1)

The schema was not changed. Proposals only, for a PR to `sim-track-builder` if Matt agrees.

1. **`physics` assumes a separate physics file (`1.kn5`).** The editor writes one `<id>.kn5` holding both the physics (`01ROAD1`...) and the visual-only meshes (`TREES_n`, `MARKS1/2`, dummies). Proposal: describe `physics.kn5` as "the kn5 that holds them" and add an optional `physics.meshes` list (name, vertex count) so consumers need not parse the kn5 to find which meshes to hash. The packet gives paths inside the AC zip.
2. **No place for the AC zip or sidecar files.** `physics.kn5` is "relative to this document", but the kn5 is inside a zip. Proposal: a top-level `files` manifest (path, sha256, role).
3. **`terrain.heightmap`**: axes, origin and height datum are undefined. Proposal: say originM is the plan (east, north) of the south-west node, rows run south to north, heights are metres relative to the datum, float32 little-endian when raw.
4. **Resolved area outlines.** `outline[].p` exists but the solved boundary (curve smoothing, kerb offset, pit cut-outs) is not representable. Proposal: optional `area.resolved` ring (and `seam`) of vec3, emitted by the core. In this packet `p` was computed outside the core.
5. **Tree and scatter positions** are not exported (only the band rules); the editor's actual trees are in the kn5 as `TREES_n`. Fine for now, but Blender cannot match them. Proposal: optional `scenery[].instances`.
6. **`sample.profile`** is 25 fixed columns in the core; the schema allows any list. Proposal: state the 25 columns, or add `profileColumns`.
7. **`areas[].acSurfaceKey`, `kerb.profile`/`side` casing**: the core's kerb shape and side names are Debug-style in the probe; the schema enums were used. Proposal: list the mapping from areas to `surfaces.ini` keys, and add a `crossSlope` note that the editor's banking is optional.
8. **Element `lengthM` for corners** is derived (not in the `.stbtrack`); the schema should say it is resolved.
9. **Sectors:** `timing.gates[].id` was set from `sectorLines`; `timing.gates` has no field for which gate is the start/finish timing line offset (`timing_start`) or for sector fractions.
10. **Pit lane** needs entry and exit track references (`entry`/`exit` s) and bridge `decks`; only path and boxes are in 0.1.0.
11. **Provenance and licence** of terrain data is not described. Proposal: `terrain.source` (kind, licence, attribution).
12. **Closed-lap end:** say whether a closing sample at `s = lapLengthM` is emitted (not in this packet).
