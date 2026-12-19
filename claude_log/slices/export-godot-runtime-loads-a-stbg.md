# Export: Godot runtime loads a .stbg (STBG-11)

**Done when:** A .stbg package loads in Godot 4.8 through the runtime add-on (loader, features and adapter layers, layer check enforced); CI loads every fixture package on the pinned 4.8 build, and every new function has a unit test

**Status:** merged (PR #514)

## What exists now

- Add-on `godot/addons/stbg_runtime/`, entry `stbg_runtime.gd` (`load_track(folder, world_origin)` returns ok, root node, manifest, errors, stats; the caller frees the root). Pure GDScript, no extension needed.
  - `loader/`: `package_path` (every manifest file name is checked: no absolute, `..` or backslash names), `semver`, `package_reader` (manifest read, format and `min_runtime_version` checks: another major or a newer minor is refused, older minors read), `binary_buffers` (`STBI` instance buffers, `STBR` road grid), `world_origin` (f64 subtraction, then float32).
  - `adapter/engine_adapter.gd`: every engine call that can change between releases (glTF import, images, materials as intent, multimesh, trimesh collision).
  - `features/`: `material_library`, `mesh_feature` (render meshes, LOD visibility ranges, collision bodies tagged with their surface), `instance_feature` (one multimesh per set), `track_builder` (chunk nodes placed from f64 origins).
- Layer rules (loader and adapter use no other layer; features use both) enforced by `scripts/check-addon-layers.sh` (`scripts/lib/addon-layers.sh`, tested).
- Godot 4.8 pinned with SHA-512 in `scripts/godot/pins.env` (`GODOT_RUNTIME_*`); `scripts/fetch-godot.sh <platform> <dir> runtime` downloads it. The editor stays on 4.7.2. macOS pin is Apple silicon (4.8 has no universal zip).
- Fixtures are made on demand, not committed: `godot/tests/runtime/stbg_fixture_builder.gd` writes every published example manifest (0.1.0, 0.2.0) plus a variant with a LOD group and instances, with real glTF, PNG, EXR and binary files. `godot/tests/runtime_check.gd` loads each and compares counts with the manifest. Run: `scripts/run-godot-tests.sh <godot 4.8> runtime <work dir>`; it is the last step of the `godot` gate and a step of the Rust workflow's Godot job.
- Unit tests run on 4.7.2 (the editor's unit job) and the load check on 4.8, so the add-on is checked on both.
- Decisions: `claude_log/decisions/export-godot-runtime-loads-a-stbg.md`.

## Follow-ups

- Textures load as PNG or EXR; `.stex` per target format waits for format 0.3.0.
- Not loaded yet: terrain maps, grass, impostors, lighting, racing line, timing and spawns (the manifest is returned so callers can read them); road surface grid is decoded by `binary_buffers` but not queried. Later tickets (STBG-12, 13, 20) build on this.
- A fixture from a real Blender-written package (STBG-9 output) once one exists; today fixtures come from the published examples.
- Stack of the add-on's own `plugin.cfg` is not added: it is a runtime library, not an editor plugin.
