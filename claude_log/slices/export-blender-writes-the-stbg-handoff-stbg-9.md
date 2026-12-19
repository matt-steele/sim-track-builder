# Export: Blender writes the .stbg handoff (STBG-9)

**Done when:** A Blender build run with --stbg writes a <track id>.stbg-handoff folder (GLB meshes, PNG textures, material intent, surfaces, racing line, timing, spawns, lighting) from the same Game-collection kn5 models as the kn5 package, and stbg-pack plus stbg-check pass it with no findings for every fixture; every new function has a unit test (STBG-9)

**Status:** in review (one PR)

## What exists now

- `blender_plus/src/stb_plus/stbg/` (no Blender dependency): `build_handoff(package, models, document, frames)` returns a `Handoff` (the `handoff.json` document plus every file) for `docs/stbg/handoff/HANDOFF.md`; `write_handoff` writes `<track id>.stbg-handoff/` beside the AC package, replacing an earlier handoff folder only.
  - `glb.py` writes GLB without a library; `tiles.py` cuts a mesh along the chunk grid so each tile fits (the packager only translates); `meshes.py` maps kn5 mesh nodes to placed meshes (role, render, collision, surface from the tags, `mesh_tags` keeps AC's collision for names like `01ROAD1`); `materials.py` and `textures.py` give material intent and PNG files (DDS top mip, RGB when opaque, equal bytes share a file); `lap.py` gives racing line, gates (distance by nearest line sample), spawns and lighting from the document.
- Wired into the build as `BuildOptions.stbg` and `build_blend.py --stbg`: the `export` step reads the same `scene_models` (the reopened `.blend`'s Game collection) the kn5 files come from, and the report gets a `stbg` entry. Off by default (PNG encoding adds time); File > Export will switch it on (TP-145).
- Result: all five fixtures pack with `stbg-pack` (which runs `stbg-check`) with no findings.
- Tests: `tests/test_stbg_parts.py`, `tests/test_stbg_handoff.py` (every fixture, handoff schema, GLB bounds; new package at 100% coverage) and `tests/blender/test_stbg_export.py` (the build's handoff equals one made from the kn5 files it wrote).
- Decisions: `claude_log/decisions/export-blender-writes-the-stbg-handoff-stbg-9.md`.

## Follow-ups

- STBG-10 adds terrain and road-surface data; STBG-6 adds instance sets (`instances` is empty now, so is `cameras`).
- Material intent drops multilayer masks and `txMaps` (no slot in the spec); LOD groups are empty (no LOD chains yet); a retagged `dynamic` or `mass` has no manifest field yet.
- A CI step that runs `stbg-pack` on a handoff written from a fixture (the Python gate has no Rust build).
- The racing line in the edited-scene path uses level frames until the frames are adopted from the scene (STBG-7 follow-up).
