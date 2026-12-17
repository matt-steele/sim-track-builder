# Road conform: road under a bridge keeps its level

**Done when:** a road under a bridge deck is conformed to its own surface, not the deck over it (two-deck regression tests for the height probe, the road conform and the kerb fit), and Cholla r2's export is unchanged.

**Tickets:** T-69 (QA report 2026-12-17, finding 1).

**Stack:** one PR on `main`.

## Status

- `SurfaceIndex.hit(x, z, near_y)` returns the overlapping surface nearest `near_y`; without it, the highest, as before (the output coverage checks only ask "is anything there?" in plan and keep that).
- `build.conform.level_hit`: the surface at a point's own level, nearest its design height and within `LEVEL_REACH_M` (2 m). Used by the road conform (heights and edge pull-in) and the kerb fit (heights and step-in), so a road or kerb edge that runs past the lower surface under a wider deck steps in instead of jumping up to the deck.
- Cholla r2 export (no terrain), `main` against this branch: identical report and package files except the kn5, whose positions, normals, UVs, textures and materials are bit-identical; four tangent values in `polish_road_015` differ by under one float32 step (about 6e-13), from a different but equal-height triangle being picked on a seam.

## Not in this slice

- Scatter's batched probe still takes the top surface; scatter never lands on drivable surfaces, so a deck over the road does not matter there yet.
- End-to-end check on Aurelia cape waits for its intermediate document (T-73).
