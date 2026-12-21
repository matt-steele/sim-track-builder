# Sim testing: road seams and crossovers (STBG-29)

**Done when:** The start-line UV2 seam on closed laps is mended, a crossover reads its own road by height, uv2_for on a Larkspur-sized road is measured within the load budget, and the feedback feature binds to a loaded road in a live session

**Status:** in progress (one PR, one commit per fix)

## What exists now

- Start-line seam: on a closed lap `track_space.gd` no longer clamps `x` (`texture_uv(..., wrap_u)`), and `split_seam` copies the low corners of any triangle that spans the line one lap on (`x` + 1). `adapter/seam_copies.gd` appends the copies to the surface arrays, `set_surface_uv2` takes the optional `seam`, and `road_uv2.gd` applies it on closed laps. `detail.gdshader` repeats the rubber and wear maps so `x` past 1 reads the lap's start. Open laps are unchanged.
- Crossovers: `project` reads the nearest racing line sample within `HEIGHT_TOLERANCE_M` (3 m) of the point's height, so a road under a bridge deck (overpass_tunnel) is not read as the deck; with none level it falls back to any height. The search now goes ring by ring over 8 m cells and stops when nothing unread can be closer (same 48 m reach as before).
- Load time: `tests/unit/test_track_space_load.gd` builds a Larkspur-sized road (3219 m lap, 1597 samples, 20,930 vertices) and holds `uv2_for` under `RuntimeBudget.ROAD_UV2_LOAD_MS` (1000 ms). Measured 290 to 340 ms here; before the ring search it was 800 ms (84,000 vertices: 4.0 s before, 1.2 s after).
- Live binding: placed mesh holders carry their manifest `role` (`ROLE_META`); `Adapter.road_materials(root)` finds the road's detail materials; `FeedbackFeature.bind_roads` shows one texture on all of them; `StbgRuntime.bind_feedback(loaded, source)` ties them together and returns the feature to `refresh()`.

## Follow-ups

- The sim (or the viewer) still has to call `StbgRuntime.bind_feedback` with its `StbgFeedback`; nothing calls it yet. The extension was not built in this session, so the bridge tests (`test_feedback_feature.gd` with `StbgFeedback`) were not run here; CI runs them.
- The measurement is a synthetic road of Larkspur's size and spacing, not the real .stbg mesh (none is in the repository).
- With the maps repeating, the road edge row (`v` = 0 or 1) blends with the opposite edge at the half texel; the road's own edges carry no layer.
