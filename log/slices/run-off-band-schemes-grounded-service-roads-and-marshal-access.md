# Run-off: band schemes, grounded service roads and marshal access

**Done when:** on Cholla r2, a track tagged for it gets Paul Ricard's blue and red bands (others keep green), the service road's edges sit on the ground with a sunk skirt and a worn bare verge beside them, and a spur joins each marshal post the service road can reach; the physics passes through unchanged and the output checks, budgets and the visual check pass in CI.

**Tickets:** T-83, T-84, T-85 (follow-ups from #76). Requirements FR-9 (CC0 textures), FR-22 (output checks), FR-25 (trackside detail from real-track rules).

**Stack:** one PR in commits (the session may push only its own branch): band schemes; grounded edges and worn verges; marshal access spurs; goldens from CI.

## Status

- Band schemes: `stb_plus.runoff.bands` (`green`, `blue_red`), picked by `scheme_for(track_tags)`; `PaintBand` is a row of `Stripe`s.
- Grounded edges: `stb_plus.service.ribbon.laid` (edges on the ground at their own spot, skirts sunk 6 cm); `piece_problems` checks the skirts too. Cholla: the edges no longer float (they floated up to 0.19 m); mean lift of the road 0.057 m.
- Worn verges: `stb_plus.terrain.verge`, fed by `scatter_terrain.service_verges` through `TerrainSources.verges`. Export with the ingest artefact passes.
- Marshal access: `stb_plus.service.spurs`, called in `build.dressing` after the props. Cholla r2: 4 spurs, 9 posts without one (2 at the road already). Report: `serviceRoads.spurs`, `serviceRoads.postsWithoutSpur`.

## AC look check (Matt's supervised run)

- Blue and red band colours and stripe widths (tag a copy of Cholla `paul-ricard` to see them).
- Whether the skirt reads as a soft shoulder, and the darker worn verge's width and depth against the desert ground.
- Spur joins: any flicker where a spur runs 0.15 m under the service road's edge.

## Next

- An infield service road, so posts on the inside of the lap get access too.
- Routed (bending) spurs for posts behind run-off.
- Gates in the catch fence where a spur meets the barrier line.
