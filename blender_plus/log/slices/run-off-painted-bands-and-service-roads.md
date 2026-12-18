# Run-off: painted bands and service roads

**Done when:** on Cholla r2, the paved run-off behind every kerb carries a painted band (the library's green paint over the asphalt scan, in the run-off macro) and a single-lane service road runs behind the barriers on the outside of the lap, laid on the editor's ground with the library's sealed asphalt, kept clear by props and scatter; the physics passes through unchanged and the output checks, budgets and the visual check pass in CI.

**Tickets:** T-64 (split from T-58). Requirements FR-9 (CC0 textures), FR-13 (stock shaders), FR-22 (output checks), FR-25 (trackside detail from real-track rules), NFR-5 (open assets).

**Stack:** one PR in commits (the session may push only its own branch): painted bands; service roads; the visual check's colour and goldens from CI.

## Status

- Painted bands: `stb_plus.runoff.paint`. The band reads the KERB physics meshes' outline; 2 m of green behind each kerb, worn in patches, crossed by the rubber streaks. No geometry, no extra draw call.
- Service roads: `stb_plus.service` (route, cross-sections, meshes, check), drawn by `stb_plus.runoff.service_surface` in the `polish_runoff` group. Cholla r2: 5 pieces, 2.9 km, 27 meshes; at most 0.2 m above the ground; export passes every check, 657 draw calls of High's 3000, 46 materials.
- Report: `export.serviceRoads` (pieces, meshes, length); `runoffMeshes` still counts the run-off copies only.

## AC look check (Matt's supervised run)

- Paint colour and brightness against the kerbs and the asphalt (the `runoff_paint_green` flat colour, sRGB 86, 132, 84).
- Whether 2 m is the right band width at Cholla's kerbs, and the rounded band ends.
- Service road: does it read as old asphalt from the track, does the dust at its edges blend into the desert ground, and do any edges float on steep cross slopes.

## Next

- Paul Ricard style blue and red bands as a per-track choice (needs a style or region setting).
- Service road spurs to marshal posts and gates, and a second (infield) road.
- Soft edges for the service road (an alpha fringe or a terrain blend).
