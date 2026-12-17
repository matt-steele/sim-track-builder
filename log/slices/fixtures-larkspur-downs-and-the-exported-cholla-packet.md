# Fixtures: Larkspur Downs and the exported Cholla packet

**Done when:** the pin is the published schema 0.1.3, the Cholla fixture is the editor's 17 Dec Blender Toolkit export (photo-free) and Larkspur Downs is a second fixture, and both export from main with every output check passing.

**Tickets:** T-93 (fixtures and pin), T-94 (gantry over a raised road), T-95 (tree footprints over service roads), T-96 (bridges in CSP rain list).

**Stack:** one PR.

## What changed

- `contract/`: schema 0.1.3 (byte copy from upstream), `PIN.json`, example document, `fixtures/cholla_ridge/` (replaces `cholla_ridge_r2/`) and `fixtures/larkspur_downs/`.
- `tests/test_fixture_packets.py`: the packet tests run on both tracks, plus a guard that no packet carries an aerial photo.
- `props/place.py`, `library/props_structures.py`: the gantry stands on the road under its span (T-94).
- `scatter/place.py`: spaced footprint rings (T-95).
- `csp/roles.py`: `BRIDGE` meshes are walls (T-96).
- CI, README and tests point at `contract/fixtures/cholla_ridge/`.

## Status

- Larkspur Downs (no terrain artefact): every check passes; temperate pack by default (tags `circuit, hills, trees`), 2,998 band trees in its 28 bands, 6 service road pieces (2.9 km).
- Cholla Ridge: every check passes. Visual goldens remade on CI for the new fixture.

## Next

- Larkspur has no heightmap and a fictional site (47.2 N, 8.5 E), so `stb-plus ingest` would fetch real Swiss terrain that does not match it; the terrain stage builds from the editor's ground only.
- Larkspur's tags have no region word, so it gets the temperate pack by default; a `temperate` or `woodland` tag in the editor would make it explicit.
