# Pipeline: Cholla fixture to headless .blend

**Done when:** the Cholla fixture goes from the published intermediate JSON to a `.blend` in headless Blender on Linux, with the physics meshes untouched, and a written list of what is still missing for a `.kn5` export.

**Status:** done. PRs 1 to 4 are merged; PR 5 (Matt's render-flag decision) is with the reviewer. The done-when is met: `scripts/blender/build.sh` builds Cholla in about 20 s and passes its checks, and the CI job "Blender build (Linux)" does the same on every PR.

## What exists now

- Contract pinned by hash (`contract/PIN.json`), fixtures and example in `contract/`.
- Core readers (kn5 v6 with raw node records, AI v7, ini), package sources (folder or zip, with zip safety limits), naming rules, surface height queries.
- `stb-plus validate` and `stb-plus inspect`; CI with every gate.

## Next

1. Done in PR 2: the Cholla r2 document passes the pin and agrees with its export (grid dummies, physics names, lap length). The heightmap sidecar and checksums are in too.
2. Done in PR 3: Blender 5.2.6 pinned by checksum; road rebuilt from the centreline and conformed (worst 2.4 mm); physics passthrough checked by hash and vertices on the saved file; procedural asphalt; AO bake; CI job builds Cholla and uploads the .blend.
3. Done in PR 3: `docs/KN5-GAPS.md`. Item 1 decided by Matt (hide physics meshes by their `visible` and `renderable` flags only); the passthrough hash masks those two bytes (PR 5).
4. Done in PR 4: duplicate physics names and models away from the origin are refused.

## Handoff

- The `.kn5` writer is the next slice and has its own thread. Start from `docs/KN5-GAPS.md` (items 2 to 11). Use `physics_manifest` (render flags masked) to check the written kn5, and copy physics nodes from `Node.raw`, clearing only those two flags.
- Requirements doc and tracker exist; cite FR/NFR and T ids in PRs (no links in the repo).
- Ruleset settings for `main` were sent to Matt (PR required, merge commits, checks Gates (Linux), Tests (Windows), Tests (Python 3.11), Blender build (Linux), no force-push or deletion).
- Merged branches are not deleted yet; Matt was asked to turn on auto-delete.
