# env-4 (Tropical) v009
v008 plus two terrain curves (overrides.json `terrainCurves`): c1 a sunken line south of the start straight (z about -230, -18 m, 150 m falloff) and c2 down the west side, so land slopes into the water (level -4 m) as a real coast instead of relief noise. Curves stay 150 m or more clear of the road.
Check: do slopes reach the water as a shoreline (no cliff beside the road, no flat shelf)? Still missing: a sand/beach tint at the waterline (needs a terrain-shader band by height, env-2's area), rocks.
Not self-checked in Godot this round (packet export only).
