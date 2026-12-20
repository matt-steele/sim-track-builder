# env-4 (Tropical) v004
Same look as v003, plus instance culling (needs overnight/common, merged here): trees are split into 64 m ground cells
(frustum and distance culled per cell, not per chunk) and the farthest LOD stops drawing at 350 m (`instance_cull_m`).
Please measure fps against v003 on the same views (aerial, line_00, fly-through) and say whether pop-in at 350 m is visible.
