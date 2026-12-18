# Blend size: Game shares the remaining scene meshes

**Done when:** Game borrows the scatter, physics and road meshes from the scene, the .blend shrinks on Cholla and Larkspur, and every kn5 mesh stays byte-identical

**Tickets:** T-133.

**Stack:** one PR onto main.

## What changed

Follow-up to `blend-size-game-shares-the-scenes-images-and-meshes.md` (T-131).

- `build/axes.py`: the kn5/Blender turn moves and negates coordinates, so -0.0 survives (the matrix product made it 0.0, which kept every physics mesh from matching).
- `blender/objects.py`: scene meshes keep every face (no `validate`), so two-sided scatter cards keep their second winding; scatter materials cull back faces, as AC does. The kn5 preview still cleans (`clean=True`).
- `blender/game_meshes.py`: physics meshes lend too; a scene object can name its kn5 node in `stb_kn5_name` (road chunks); lent faces are cut as fans (quad (0,1,2),(0,2,3), as the kn5 road); lender matrix identity to 1e-6 m after a view-layer update (the AO bake leaves a 7e-10 m residue). `game_read` cuts a lent mesh's faces the same way.

| Built on main vs this branch (MB) | Cholla | Larkspur |
| --- | --- | --- |
| `.blend` before | 146.1 | 158.0 |
| `.blend` after | 140.7 (-3.7%) | 146.1 (-7.6%) |
| Game mesh vertices lent, before | 479 k of 954 k | 247 k of 1,473 k |
| Game mesh vertices lent, after | 884 k | 1,093 k |

Every kn5 mesh, material and the other textures are byte-identical to main's build; both reports pass. The road AO image differs on about 0.02% of pixels (at most 49 of 255): the AO bake now sees the scatter's back faces. A main build with only the axes change is byte-identical, so the difference is the kept faces alone.

## Status

PR #138 open, waiting on CI and review. Coordinator: keep the AO change (back faces of two-sided cards occluding is more correct); the PR ticks "Changes the picture".

## Next

- Larkspur's hidden editor trees (`TREES_*`, 327 k vertices) and `MARKS2` live only in Game: the scene never draws them. Dropping them from the kn5 when hidden would change kn5 bytes (a separate ticket).
- Terrain: the scene draws one `terrain` mesh, the kn5 eight angular sectors (28 k vertices on Larkspur). Sharing needs the scene terrain cut into the same sectors, which touches the relief bake's target object (bake thread's files).
- Two to six editor walls have a non-identity scene matrix and stay copied.
