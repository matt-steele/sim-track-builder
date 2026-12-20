# godot-env-2 handoff (Desert = GroundMaterial dry_dirt, per Matt)
Branch overnight/env-2 (merge overnight/common often). Versions: godot-quality/env-2/vNNN/ (project files + repo). Reviewer feedback arrives via coordinator relay (reviewer can't message threads).
Target: AAA photoreal, 144 fps @5120x1440 RTX 5070.
## Done
v001 Cholla Ridge dry_dirt baseline; v002 relief/sun/haze/shrub bands; v003 look.post (exposure/agx); v004 stbg_terrain.gdshader (triplanar de-tiled, strata, horizon fade; adapter/terrain_material.gd; classes terrain/dirt/sand/rock); v005 warmer grade; v006 relief 40/300/0.45 (env-4: steeper values get dropped); v007 look.fog override (lap.py+schema+test) sandy fog, aerial 0.12, ambient 1.2.
## Findings
- Horizon hills (345 meshes polish_horizon_*, class generic) render dark brown in software render; near-white in viewer = fog (fixed blue-grey [0.8,0.85,0.9], density haze*0.001, aerial 0.5). v007 addresses.
- Tile edge: textured polish_terrain tile (295x276 cells) vs untextured relief: not yet fixed; horizon material is class generic (not handled by terrain shader). Idea: route class generic on role terrain/prop horizon meshes to stbg_terrain shader, or give polish_horizon class terrain in blender_plus.
- Road near-white with speckle (env-1 owns textures), scrub/rock navy boxes (env-3), line_00 grid fps 1% low ~107 (investigate), kerbs are the best surface.
## Cloud tooling (this box)
Godot 4.8 /tmp/godot_dl, Blender 5.2.6 /tmp/bl, stb-export built (cargo build --release -p stb-cli). Package: stb-export blender --file X.stbtrack --out D --id N; then blender -b --factory-startup --python blender_plus/scripts/blender/build_blend.py -- --document D/N_blender/N.stb-intermediate.json --package D/N_blender/N_ac.zip --output out/x.blend --stbg (~8 min). Software render: xvfb-run godot --rendering-driver opengl3 --script (see godot-quality/SELF-CHECK-RENDER.md).
## Later versions
v008 neutral fog, denser scrub; v009 blue sky colours (not visible: fog_sky_affect default 1 painted the whole sky); v010 runtime fix lighting.post fog_sky_affect default 0.2 (on common); v011 sky_cloud_cover 0.22 + sun_disc_deg 0.7 (Tropical's sky shader).
Also on common from me: stbg terrain ground shader (adapter/terrain.gdshader, terrain_material.gd; selected by material param tile_m, set for polish_horizon materials in blender_plus constants GROUND_*), waterline band (set_waterline), look.fog override.
Reviewer view of v008/v009: tile/relief mismatch fixed, dunes great, road fixed by env-1, fps lows 187-216 (aerial 108-129, line_00 start hitch 69-99).
## Rules from coordinator
Before every push: headless load check of add-on scripts (LOAD_OK; script at /tmp/chk3.gd loads all stbg_runtime/stbg_viewer .gd/.gdshader). On merge conflicts in shared godot files take common's version. Never `git checkout godot/` with uncommitted work.
## Open (priority order)
1 verify v011 sky after re-export; 2 sand more yellow (needs per-env ground tint param through look into horizon/terrain material params); 3 scrub reads as dark blobs and no rocks (scatter packs, env-3 owns foliage; request rock scatter on arid pack); 4 hard tile band on aerial horizon (blend polish_terrain tile into horizon via vertex colour/distance); 5 aerial fps 108-129 (distant terrain/relief cost; LOD the horizon meshes: 345 meshes no LODs -> merge/chunk them); 6 line_00 start hitch.
## Next
Fresh thread: read this note, check reviewer feedback on v011, continue with the open list.
