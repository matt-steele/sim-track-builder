# Export: Blender Toolkit work packet (T-244)

**Done when:** File > Export to > Export to Blender Toolkit (and stb-export blender) writes a work packet folder for the open track: a contract JSON that validates against the published schema, the terrain height file, the AC zip, SHA256SUMS and a README, with no aerial photo inside.

**Status:** in review (PRs of the stack "Export: Blender Toolkit work packet (N/4)")

## What exists now

- **Schema**: `docs/schema/stb-intermediate/` holds `0.1.0` (the Blender project's draft, byte for byte)
  and `0.1.1` (optional additions only; see its README). A test (`crates/stb-core/tests/schema_files.rs`)
  checks both are valid JSON Schema and the example passes.
- **Contract emitter**: `stb-core::export::intermediate` writes the document from the same build as the
  kn5 (`Editor::build_export_detailed` keeps the road, scene and surface in an `ExportDetail`). Modules:
  `laps` (station to lap distance), `road` (centreline samples, elements), `features` (kerbs, walls, tree
  bands), `areas` (author points plus the solved boundary), `markers` (grid, pit boxes, timing gates and
  mesh names read back from the kn5), `ground` (terrain with the float32 height grid, sky, details, pit
  lane). `tests/intermediate.rs` checks every validator fixture against the schema.
- **Photo-free copy**: `Editor::photo_free` drops the photo, its field and every embedded image, and
  turns the site photo ground into scrub. `build_intermediate` and `build_blender_packet` always build from it.
- **Packet**: `stb-core::export::blender_packet` writes `<id>.stb-intermediate.json`, the height grid, the
  schema, `<id>_ac.zip`, `<id>_photofree.stbtrack`, `README.md` and `SHA256SUMS` into `<id>_blender/`. It is
  repeatable (fixed zip stamps, sorted entries). `stb-export blender --file x.stbtrack --out dir` writes it.
- **App**: File > Export to > Blender Toolkit (`godot/ui/shell/blender_export_target.gd`) runs the same
  background export worker as the AC export (`start_blender_export` in `export_api.rs`,
  `session/files/blender.rs`).

## Update: aerial photo included

- The packet now carries the aerial photo (Matt, 17 Dec: it was left out only to keep it out of the repo).
  `<id>_aerial.<ext>` sits beside the contract, `aerialPhoto` (schema 0.1.3) gives its plan centre, size
  and turn, and the save in the packet is `<id>.stbtrack`. `Editor::photo_free` is gone. See DECISIONS.md
  "Export: aerial photo in the Blender packet". Tests use a stand-in image; no photo is in the repo.

## Follow-ups

- Schema gaps 5, 7, 9 and 10 of the Blender project's `SCHEMA-GAPS-v0.1.1.md` (tree instances, area surface
  keys, timing offsets, pit entry, exit and decks) are not emitted yet; each is an optional field for 0.1.2.
- A real hand-off to the Blender project: replace the hand-built Cholla packet with one from this exporter.
- `commit` in `meta.generator` is left out (no build-time git hash in the core).

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
