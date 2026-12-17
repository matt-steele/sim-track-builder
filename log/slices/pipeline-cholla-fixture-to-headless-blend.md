# Pipeline: Cholla fixture to headless .blend

**Done when:** the Cholla fixture goes from the published intermediate JSON to a `.blend` in headless Blender on Linux, with the physics meshes untouched, and a written list of what is still missing for a `.kn5` export.

**Status:** PR 1 (foundation) open. Waiting for STB's emitted Cholla document; Matt is generating it.

## What exists now

- Contract pinned by hash (`contract/PIN.json`), fixtures and example in `contract/`.
- Core readers (kn5 v6 with raw node records, AI v7, ini), package sources (folder or zip, with zip safety limits), naming rules, surface height queries.
- `stb-plus validate` and `stb-plus inspect`; CI with every gate.

## Next

1. Add the emitted Cholla document when it arrives; validate it.
2. Blender layer: pin Blender 5.2 LTS, import the document headlessly, rebuild the road from the centreline conforming to the physics mesh (1 cm), Tier 1 materials, AO bake, save `.blend`; hash check on physics meshes.
3. Gap list for the `.kn5` export.

## Follow-ups

- No requirements doc or tracker exists for this project yet; PRs cite brief goals until one does.
- Rulesets for `main`: tell Matt once CI has run on `main` (required checks: Gates (Linux), Tests (Windows), Tests (Python 3.11)).
