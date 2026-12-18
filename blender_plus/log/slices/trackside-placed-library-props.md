# Trackside: placed library props

**Done when:** the Cholla export and the headless `.blend` carry the asset library's trackside models (start gantry, braking boards, marshal posts with cones, grandstands, light poles, Tecpro runs, hoardings) placed by the rules in `props/placement.json` on the built ground, in the kn5 groups `polish_props` and `polish_structures` with their `_lod1` far variants, within every preset's budgets, and an output check fails any prop surface lower than 4.5 m over a drivable or run-off surface.

**Tickets:** T-57. Requirements FR-25, FR-13, NFR-7.

**Stack:**

1. `stb_plus.props`: rules file, track reading (corners, start line, pit side, main straight from the document; edges from the built road), slots per rule and fitting by probing the built meshes (scatter's `GroundProbe`).
2. Props as merged meshes per group, chunk and material (library models, high and `_lod1` variants), and the output check (needs the library models, #39/#49).
3. Wiring: build plan, kn5 groups and materials, `.blend` objects, export report (needs scatter's site, #44, and the presets' near/far swap, #41).

## Status

- PR 1: placement on Cholla r2 (scratch run on main with the library's model bounds) takes about 2 s and places 97 props: 1 start gantry (29 m span, right leg behind the pit wall, left behind the catch fence), 12 braking boards, 13 marshal posts with 25 cones, 4 grandstands opposite the pits behind the catch fence, 3 Tecpro runs, 33 hoardings and 6 light poles; 1 cone and 1 Tecpro run found no room and were skipped.

- PR 2: library models merged per group, 400 m chunk and material (high and `_lod1` variants, the gantry built to its fitted span). Cholla r2 (scratch): 96 props, about 200 meshes, 16.6k triangles over both variants, 16 materials, largest mesh 1,248 vertices; the output check passes.

- PR 3: props in the plan (`build/dressing.py`: one site for props then scatter), the kn5 (`polish_props*`/`polish_structures*` groups, 16 stock materials, pack licences), the `.blend` and the export report. Cholla r2 export passes Low and High (Low: 621 of 1,000 draw calls, 1.18M of 1.5M triangles, with scatter); AC1 compat 0 errors; headless `.blend` build passes in 120 s.

## Next

- PR 2 and 3 as above. Follow-ups already in the tracker: T-60 (AO under props), T-61 (marshal post numbers, hoarding variety).
