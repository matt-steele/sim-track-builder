# Export: ship Track Polish in the app bundle (TP-143, TP-144)

**Done when:** The release bundle contains blender_plus/ so a built app's polished export finds its Blender scripts, and the README says how to point it at Blender

**Status:** merged (PR #476)

## What exists now

- `scripts/lib/release.sh` `copy_blender_plus` copies `blender_plus/` (minus tests, docs, log, sample exports) into the bundle beside `project/`; `polish_tools.gd` already looks one folder above the project. The bundle README explains the Blender 5.2 install and `STB_BLENDER`.

## Follow-ups

