# env-3 Forest report (thread 1, v001 to v008)
## State
Track: Hollow Pines Circuit, 3.55 km closed, built by `vNNN/source/build.py` (numpy, scipy). Latest: v009 (data-only perf pass, see v009/NOTES.md; awaiting review of v008/v009). Godot code on env-3 equals overnight/common; all runtime changes go to common (own worktree: `git worktree add /tmp/common_wt overnight/common`).
## What was fixed (shared, on common)
- White trees: instance sets never received manifest materials (InstanceFeature.apply_materials).
- foliage_card shader and adapter (wind, tone variation, translucency); moved into addons/stbg_runtime/adapter so the viewer can load it.
- Only instance meshes 2 m tall or more cast shadows.
## Look data (scenario.look in the stbtrack, see v008/source/build.py)
post: exposure -1.0, agx, sun 1.25 warm, ambient 1.0, ssao 1.0, glow 0.2, aerial 0.3, cull 350 m, shadow 80 m, sky colours, cloud cover 0.45; fog 0.0016 cream; groundColour 4a5a2c; groundLook in preset.json (reviewer pastes it).
## Open items (next thread)
1. Real forest-floor ground: needle litter and undergrowth texture or detail layer; terrain is flat dark brown.
2. Tree variety and LODs/impostors (one mesh per instance, ~12k cards); fly-through low was 124 fps at v006, fix with fewer or cheaper cards at distance.
3. Terrain edge rectangle and horizon plane; sun look.
4. Road colour (re-check after env-1 road fixes), kerbs and walls.
5. Grass and moss near the track, dappled light through canopy (shadow-cast leaf cards, or a light-shaft approach), ground fog pooling in hollows.
6. Re-check each version with: reviewer feedback, fps at bookmarks, aerial view.
## Cloud toolbox
/home/user/tools has Godot 4.8 and Blender 5.2.6 (re-download if the box was reset). Pipeline: `stb-export blender --file X.stbtrack --out D --id id` then `blender -b --python blender_plus/scripts/blender/build_blend.py -- --document ... --package ... --output ... --stbg --no-bake` (build.sh fails the schema pin), then `godot --headless --path godot --script res://tools/stbg_tool.gd -- handoff out` (needs `cargo build --release -p stb-godot`, copy libstb_godot.so to godot/bin, one `godot --import`). Render: `xvfb-run godot --rendering-driver vulkan` works on lavapipe (apt install mesa-vulkan-drivers) for Forward+.
Rules: load a package headlessly (viewer_app.open_package) before every push; keep godot/ equal to common.
