# Terrain: cliff faces where slopes cannot hold

**Done when:** on Cholla, slopes too steep for loose ground to hold become terraced rock faces with ledges, fissures and overhang-dark nooks, the shed material lies below them as debris aprons at the angle of repose, cliff and scree masks reach the scatter and are ready for the paint (the ground shading slice wires them), the cliff detail is baked into the relief normal map (and so the macro shade AC draws), Larkspur's gentle ground is untouched, and every export check passes

**Tickets:** T-116 follow-up.

**Stack:** PR 1 of 1 (cliffs, masks, scatter weights and the baked rock relief).

## What changed

- `terrain/cliffs.py`: a gravity pass after hydraulic and thermal erosion. Ground steeper than soil holds (`SOIL_HOLD`, 20 degrees; fully bare by 27) is bare rock; bare rock is stepped by strata (15 m beds, varied, dipping and warped; 55% hard, power 5 against 1.3 soft) into ledges and faces; 35% of the rock cut stays as debris, which slides off bare rock and rests at its 33 degree repose below. Own clamp, 8 m times the strength; heights move only where the erosion mask allows. `cliff` marks the editor's own steep ground too (paint only).
- `terrain/working.py`: `working_grid` runs the cliffs after `erode`; `WorkingGrid.cliff` and `.scree`; the report's `terrain.erosion` gains `cliffHa` and `screeHa`.
- `terrain/work_masks.py`: `MASKS` gains `cliff` and `scree` (`WorkMasks.rock`); `scatter.landforms.LANDFORMS` matches. Both scatter packs weight them (plants thin on bare rock and scree, rocks and boulders gather on scree).
- `terrain/crannies.py` and `normal_bake.fine_heights`: thin beds, fissures down the fall line, blocks and rubble on bare rock and scree, in the baked relief only; the refined grid grows to 2048 (`refine_for`: 4 times a 512 grid, about 1.3 m on Cholla, never fewer than 2 times, so a 1024 grid stays at 2048 and cheap).
- Cholla (default strength): deepest cut 9.6 m, highest fill 2.8 m, 33 ha marked cliff (about 10 ha of it the editor's own ground), 11 ha scree. Larkspur: no slope steeper than 12 degrees, nothing changes there. Build time +1 s, bake +1 s.

## Status

PR open; the ground shading thread reads `cliff` and `scree` once it merges.

## Next

- The terrain mesh is 10 m between vertices near the track, so a face is at most one ring step steep; more vertices on cliffs (or a separate rock mesh on `ksPerPixelNM` with its own baked normal map) would make the faces sheer in the geometry.
- The editor's steepest ground (road cuttings) cannot move; it is only marked bare for the paint.
- A later heightfield export (Godot Terrain3D) cannot overhang: the cliff pass is already its own layer (`cliffs.cliff_faces` returns heights plus the `cliff` and `scree` masks), so sheer faces could ship as rock meshes over the heightfield where the mask says.
