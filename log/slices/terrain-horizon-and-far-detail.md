# Terrain: horizon and far detail

**Done when:** on Cholla r2 the far ground shows no repeating tile pattern and the ground reaches the skyline (8 km) in the polished package and the .blend, sharing the terrain's outer ring with no crack, checked on every export.

**Tickets:** T-51 (horizon), T-52 (tile pattern). Requirements FR-8, FR-9, FR-18, FR-22.

**Stack:** one PR, based on the land-cover terrain stack (merge after #40).

## Status

- Pack textures gain `evenPx` (core `even_out`): scrub and bare layers rebuilt; the aerial render's dot grid is gone.
- `terrain.build_horizon` and `paint_horizon`: Cholla with a 4 km-margin artefact gets a band of about 500 triangles to 8 km; export passes in 33 s (high: 351,376 triangles, 356 draw calls, 22 materials, 21.5 MB textures); headless .blend build passes in 99 s.
- Known limit carried from the terrain slice (reviewer's note): a deeply concave editor border would give long thin triangles from the border to the first ring; a U-shaped border test and fix are next.
