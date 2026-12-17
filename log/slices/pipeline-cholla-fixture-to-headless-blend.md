# Pipeline: Cholla fixture to headless .blend

**Done when:** the Cholla fixture goes from the published intermediate JSON to a `.blend` in headless Blender on Linux, with the physics meshes untouched, and a written list of what is still missing for a `.kn5` export.

**Status:** PR 1 (foundation), PR 2 (Cholla r2 fixture) and PR 3 (headless .blend and the gap list) open. The done-when is met on PR 3: `scripts/blender/build.sh` builds Cholla in about 20 s and passes its checks. The r2 packet is complete (heightmap sidecar added from Matt's clean kit).

## What exists now

- Contract pinned by hash (`contract/PIN.json`), fixtures and example in `contract/`.
- Core readers (kn5 v6 with raw node records, AI v7, ini), package sources (folder or zip, with zip safety limits), naming rules, surface height queries.
- `stb-plus validate` and `stb-plus inspect`; CI with every gate.

## Next

1. Done in PR 2: the Cholla r2 document passes the pin and agrees with its export (grid dummies, physics names, lap length). The heightmap sidecar and checksums are in too.
2. Done in PR 3: Blender 5.2.6 pinned by checksum; road rebuilt from the centreline and conformed (worst 2.4 mm); physics passthrough checked by hash and vertices on the saved file; procedural asphalt; AO bake; CI job builds Cholla and uploads the .blend.
3. Done in PR 3: `docs/KN5-GAPS.md`. It needs Matt's call on item 1 (hiding the physics road).

## Follow-ups

- No requirements doc or tracker exists for this project yet; PRs cite brief goals until one does.
- Rulesets for `main`: tell Matt once CI has run on `main` (required checks: Gates (Linux), Tests (Windows), Tests (Python 3.11), Blender build (Linux)).
