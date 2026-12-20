# Export: Godot runtime frame and draw-call budgets (STBG-21)

**Done when:** Loading any .stbg fixture with the runtime add-on measures its triangles, draw calls and materials and CI fails when they exceed the quality tier's track budget; a frame monitor checks frame time and renderer draw calls against the same tier, shown in the viewer; every new function has a unit test (STBG-21)

**Status:** merged (PR to be numbered)

## What exists now

- `loader/runtime_budget.gd`: per-tier track budget (triangles, draw calls, materials) and frame rate; `overruns` names each count over budget. Equals each preset's budget minus car reserve (a test reads `blender_plus/presets/presets.json`).
- `loader/frame_stats.gd`: mean, 95th percentile and worst of frame times; `overrun` compares the 95th to a budget.
- `adapter/render_adapter.gd`: triangles of a mesh and the renderer's last-frame draw calls and triangles.
- `features/scene_cost.gd`: upper-bound census of a loaded scene; `load_track` puts it in `stats["cost"]`, `Runtime.budget_problems(result, tier)` checks it, and `tests/runtime_check.gd` fails a fixture over the default tier.
- `features/frame_monitor.gd`: a node that keeps the last 600 frame times; the viewer shows its readout.

## Follow-ups

- Frame rates per tier are a choice until NFR-8 is measured on the reference GPU; the viewer readout is not checked in CI (no GPU).
- The census counts every LOD level, so it overstates a real frame; a camera-aware count could follow.
