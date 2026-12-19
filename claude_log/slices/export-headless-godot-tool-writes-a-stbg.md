# Export: headless Godot tool writes a .stbg (STBG-22)

**Done when:** A handoff folder (spec in docs/stbg/handoff/) packs into a .stbg that stbg-check passes, by the engine-free stbg-pack command and by the headless Godot tool, which also loads every mesh and image with Godot's loaders; progress lines and exit codes match the kn5 package; every new function has a unit test

**Status:** merged (one PR; see the PR for its number)

## What exists now

- Spec: `docs/stbg/handoff/HANDOFF.md`, `handoff.schema.json`, `examples/minimal.handoff.json`. The handoff is the package before chunking: object-space GLBs with an f64 world `position` and bounds, instance sets as f64 world transforms (`placements/*.bin`, magic `STBP`), and every other manifest part as is. Blender tickets STBG-4 to STBG-7, STBG-9 and STBG-10 build to it.
- Engine-free code in `crates/stb-stbg`: `handoff` (types, `STBP` codec), `pack` (chunk assignment, f64 to chunk-local f32 rebasing, manifest, instance buffers), `pack_io` (reads the folder, copies files, writes, runs the checker), `progress` (the kn5 package's progress lines), `tool` (the whole run, the `AssetLoader` trait, report file) and the `stbg-pack` command (`pack_cli`). Exit codes 0, 1, 2 as `stbg-check` and stb-plus.
- Godot: `godot/tools/stbg_tool.gd` runs the job headless (`godot --headless --path godot --script res://tools/stbg_tool.gd -- <handoff> <out.stbg> [progress]`), `stbg_asset_check.gd` loads every `.glb` with `GLTFDocument` and every image with `Image`, and the bridge `StbgPacker` (`crates/stb-godot/src/stbg_api.rs`) passes the loader as a callable. Run by hand on Godot 4.7.2 against a handoff made from the example: passes, and fails (exit 1, report names the file) on a truncated GLB.
- Not wired into File > Export (TP-145 waits for Matt's AC test).
- Decisions: `claude_log/decisions/export-headless-godot-tool-writes-a-stbg.md`.

## Follow-ups

- `.stex` textures per target format (STBG-2 spike): a format 0.3.0 change plus the import step, on the 4.8 pin (STBG-15).
- A CI job that builds a handoff from the example and runs the Godot tool (waits for STBG-15's pin block; the unit tests cover the bridge now).
- Blender writes the handoff (STBG-9, STBG-10); then a fixture from a real Cholla Ridge build.
- Terrain tiling: Blender splits terrain meshes so each tile fits its chunk bounds; the packager only checks.
