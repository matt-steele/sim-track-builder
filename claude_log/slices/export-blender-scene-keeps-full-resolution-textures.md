# Export: Blender scene keeps full-resolution textures (STBG-4)

**Done when:** the Blender scene's baked road, terrain and normal-map textures are kept at full source resolution, the preset and AC1 side caps are applied when the kn5 textures are written, and the scene-export byte-identity test still passes (STBG-4)

**Status:** in review (one PR)

## What exists now

The Blender scene bakes the road slots, terrain mask and macro, and tagged normal maps at their
source side (`scene_side`, at most 8192) and keeps them in the .blend. The loader's `maxTextureSide`
and the preset's `bakeSidePx` apply only when the kn5's textures are written: `blender_plus/src/stb_plus/bake/ac_textures.py`
(`ac_side`, `ac_slots`, `ac_map`, `shrunk_slots`), called from `road_textures` (`RoadLook.texture_px`),
`terrain.baked_textures(..., limit)` and `with_normals(..., limit)`. The build report keeps `side` (kn5) and adds `sceneSide`.
Tests: `tests/test_bake_ac_textures.py`; `tests/blender/test_scene_export.py` still compares the scene package
byte for byte. This is the first step of STBG-4. Not done: high-poly sources kept in the scene, and the AC shader
mapping moving into the kn5 writer (the slots node groups still name the AC shader's samplers).
Decisions: `claude_log/decisions/export-blender-scene-keeps-full-resolution-textures.md`.

## Follow-ups

- STBG-4 remainder: full-resolution PBR materials and high-poly sources in the scene, AC shader mapping in the kn5 writer. The .stbg export (STBG-9) will read the scene's full-size images.
- Touches no props/ or sign code (the auto-place decor thread is removing those).
