# Export: Blender preview textures load as data (TP-86)

**Done when:** mask, normal and data textures load as Non-Color in stb_plus.blender.preview, an explicit ksAlphaRef of 0 is kept, and tests cover both

**Status:** merged (PR #544)

## What exists now

The Blender preview (`blender_plus/src/stb_plus/blender/preview.py`) loads the multilayer mask as Non-Color via `is_colour_sampler` (`stb_plus/visual/kn5_preview.py`, which lists the data samplers). `image_for` caches by (name, colour). An explicit `ksAlphaRef` of 0 is kept; only a missing one defaults to 0.5. Tests: `tests/visual/test_visual_kn5_preview.py`, `tests/blender/test_preview_textures.py` (needs Blender; runs in CI).

## Follow-ups

None.
