# env-2 Desert v008 (v007 review, first Forward+ render)
Sky/grade: fog colour neutral [0.78,0.78,0.78] (the sandy fog turned the whole sky brown-grey: fog affects the sky), haze 0.3 -> 0.1, aerial perspective 0.08, exposure -0.9 EV, ambient 1.0, saturation 1.12. Aim: blue sky, thin warm haze, brighter sand.
Scrub: density x1.8 (cap 520/ha), bands start nearer the road (x0.6), min spacing 3 m.
Code since v007 (already on branch): far hills use the ground shader (tile_m param), so the tile/relief mismatch and diamond tiling should change at re-export. Please check tile vs relief colour/value and the edge, then tell me what's left.
Not done: road bleaching (env-1), line_00 fps at the grid (needs a profile of the grid meshes), soft tile-to-relief blend.
