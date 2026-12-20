# Export: Blender preview textures load as data (TP-86)

**Done when:** mask, normal and data textures load as Non-Color in stb_plus.blender.preview, an explicit ksAlphaRef of 0 is kept, and tests cover both

**Status:** <in progress | merged (PRs #N, #N)>: write "merged" in the slice's last PR, so no docs PR follows the merge

## What exists now

<A few lines a later thread needs: what the feature does, where the code lives
(modules, scripts, tests), and how it is saved or exported.>

## Follow-ups

- <Anything left open, or "None".>

Status: PR open (TP-86). image_for takes a colour flag; ksAlphaRef 0 is kept (only a missing one defaults to 0.5). The bpy test (tests/blender/test_preview_textures.py) could not run locally: no Blender in the cloud container, CI runs it.
