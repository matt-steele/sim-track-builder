# Edges and props: shipped kerbs and barriers from node groups

**Done when:** on Cholla and Larkspur the kn5's kerb and barrier meshes are read back from Geometry Nodes groups in the .blend, their physics fit checks pass, and the Python kerb and barrier mesh generators are gone

**Tickets:** T-120.

**Stack:** two PRs: (1/2) kerbs, this thread; (2/2) barriers, a fresh thread from "Next" below.

## What changed

- PR 1 (kerbs). `stb_plus.build.kerb_frames` (no bpy): `KERB_CONTRACT` (the `STB Kerb` group's inputs), `KerbFrame` (one point per station on the conformed road edge, outward vector, tapered and fold-limited width, lap distance), `kerb_plan`, `group_values`. `build_edges` now plans the kerbs (`EdgeBuild.kerb_plan`) and builds only the barriers; `with_kerbs` takes the read-back kerbs, cuts them into strips (`kerbs.kerb_meshes`), checks them (`kerbs.fit_kerbs`: misses and the 1 cm quad-centre gap) and adds the KERB physics they cover to `hidden`.
- `blender/kerb_group.py` builds `STB Kerb`: grid of stations by columns plus skirt, profile swept across, every column but the shared one laid on the `Physics` collection by raycast (level reach either way), stepping in 5 mm at a time up to 10 cm in a repeat zone, misses and pulled vertices marked, skirt dropped, UVs in texture repeats, faces up on the right. `blender/kerbs.py`: one object per kerb (`stb_kerb_<id>`, frame as mesh, modifier inputs from the frame), `kerb_physics` (a collection of the KERB physics objects, not linked to the scene), `read_kerb`.
- `blender/edge_step.py`: the edges step (barriers, kerbs, read back into the plan, relief tiles) and `hide_tiles` (new step after the bake). `steps.py`: the edges step calls it; one added step. `blender/node_math.py`: shared node helpers and the contract read-back (from `edge_relief`, whose `TAU` now has a docstring; no in-function import left in `blender/edges.py`).
- `stb-plus export` without Blender plans kerbs but ships none (decision); `tests/blender/test_scene_export.py` compares with the plan export given the kerbs read back from the saved `.blend`.
- Cholla (local, no bake, no terrain/scatter/props): passes; 26 kerbs, worst gap 0.8 mm, no misses, 317 vertices stepped in (334 before), the same 33 physics meshes hidden; 9,564 of 9,702 kerb vertices within 1e-5 m of the old generator's, the rest one 5 mm step apart.

- PR 2 (barriers). `stb_plus.build.barriers` (no bpy) plans each wall: `WallFrame` (face line, outward and forward, top and foot from the physics walls, and each station's `reach` from `edge_sweep.station_reach` so no section folds on a bend), `BarrierFrame`, `BarrierPlan` with the fit report (`BarrierReport.unread` fails a planned part the scene did not build), `keepout_points` (face and part back lines, for scatter, props and service roads, which run before the scene builds). `barrier_parts` is data only: `SECTIONS`, `SHAPES` and `KINDS`. `barrier_frames`: `SWEPT_CONTRACT`/`SWEPT_OUTPUTS`, `PLACED_CONTRACT`/`PLACED_OUTPUTS`, `part_values`. `barrier_reads`: `SweptRead`, `PlacedRead`, `fit_barriers` (strips and Python-fanned caps for swept parts, chunks by distance for placed ones). `edges.with_barriers` takes them back with the covered walls, as `with_kerbs` does.
- `blender/barrier_swept.py` (`STB Barrier Swept`) and `blender/barrier_placed.py` (`STB Barrier Placed`); `blender/barriers.py`: one object per wall part (`stb_barrier_<id>[_<part>]`, frame as mesh, modifier inputs from `part_values`), `read_barrier(s)`. `edge_step` builds and reads back barriers, then kerbs; `edges.missing` checks the part objects the plan calls for. `node_math` gained `named`, `store`, `sample`, `index_switch`. Deleted: `barrier_shapes.py`, the mesh half of `barriers.py`, `barrier_parts` solids, `edge_look.textured`, `plan.edge_objects`, `blender.edges.add_edges`. `build/__init__.py` dropped 19 exports nothing imported (limit).
- Test wall (all four kinds): every part's shipped vertices match the old generator's within 0.2 mm except tyre tops (n-gon, no hub vertex).

## Status

PR 1 merged (#145). PR 2 open.

## Next

1. Once PR 2 merges, no Python kerb or barrier generator is left (the slice's done-when); the batch wrap-up checks Cholla and Larkspur.
2. Props as library instances with high-to-low baked models (T-124, T-101); run-off (T-88, T-87); fence flicker recipe as a library asset.
3. Scatter's preview material flips the normal map's green the wrong way (`edges.normal_map`); for the vegetation slice.
4. Move `STB Edge Relief`, `STB Kerb`, `STB Barrier Swept` and `STB Barrier Placed` into the versioned node-group library once T-117 PR 4 makes it (dev bible: groups in library files, not generated at run time).
