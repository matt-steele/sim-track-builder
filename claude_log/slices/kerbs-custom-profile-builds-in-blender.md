# Kerbs: custom profile builds in Blender (T-244)

**Done when:** A track with a hand-edited (custom) kerb gets through the Blender build's planning step

**Status:** merged (PR #483)

## What exists now

`blender_plus/src/stb_plus/build/kerb_frames.py` accepts the `custom` kerb profile and builds it with the flat group preset, so the physics meshes give the shape.
Test: `blender_plus/tests/test_build_kerbs.py` (`test_a_custom_kerb_is_planned_and_built_with_the_flat_preset`).

## Follow-ups

- None.
