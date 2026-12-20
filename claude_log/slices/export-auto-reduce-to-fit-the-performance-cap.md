# Export: auto-reduce to fit the performance cap (TP-37, TP-38, TP-50, TP-122)

**Done when:** An export over its preset or override track budget (cap less car reserve) is cut to fit automatically, draw calls, materials and LOD first, the export report lists the cuts, and Export settings shows the track budget

**Status:** merged (PR #539)

## What exists now

An export over its track budget (`Preset.track_budgets`: the preset's cap, or the track's override of it, less the
car reserve) is cut to fit instead of failing. `blender_plus/src/stb_plus/build/reduce.py` runs inside
`compose_package` (`finished_models`): after the preset LODs and before the texture trim it applies, only while still
over budget, `compact_materials` (equal or unused `polish_*` materials), `merge_meshes` (sibling
`polish_*` meshes of one material and LOD, within the 65,535-vertex limit and a 60 m joined radius, so far-apart
tiles keep their own culling), `tighten_lods` (distances x0.7), then `drop_group` over
`DROP_ORDER`, least noticeable first. The cut functions are in `reduce_kn5.py`. Each cut is a `Reduction`
(step, note, counts before and after) listed in the export report under `budget.reduced`; a track that still does
not fit keeps its normal budget problems. The editor (`stb-core::performance::reserve`, bridge
`performance_budget_summary`, a label in `performance_panel.gd`) shows what the track may use after the reserve.

## Follow-ups

- Slice 4: .stbg parity (the `--stbg` path takes the same composed models, so the same cuts apply; check it).
- The budget measure counts every mesh as drawn, so LOD cuts show no count change; a LOD-aware measure would let
  the stutter-relevant cost be reported properly.
- Texture and largest-mesh budgets are not reduced (only reported).
