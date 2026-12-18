"""The terrain's baked normal map: the relief its triangles are too coarse to carry.

The working grid knows the eroded ground at a few metres a cell, but the terrain's
rings grow from that to hundreds of metres a triangle, so gullies and ribs melt away
with distance. Here the grid is refined (`refine_for` times the cells, low ground noise
where erosion was allowed, wash beds sunk a little) and compared with the surface
the meshes really have, sampled from their triangles. Bare rock and scree add their
own small relief there (`crannies`): thin beds, fissures, blocks and rubble. The
difference is the relief the mesh lost; its slopes, read over the terrain's UV frame,
are the normal map.

The map is tangent space over the terrain's planar UVs: red along +u (kn5 +x), green
along +v (kn5 +z, row 0 at v = 0), blue up. It is flat (128, 128, 255) on the editor's
ground, at the border and beyond the grid, since the difference is zero there.
"""

from __future__ import annotations

import numpy as np

from stb_plus.terrain.crannies import rock_detail
from stb_plus.terrain.noise import fbm
from stb_plus.terrain.paint import MacroFrame
from stb_plus.terrain.relief import push_pull, sample_grid, splat, upsample
from stb_plus.terrain.work_masks import edge_cover, wash_beds
from stb_plus.terrain.working import WorkingGrid

FINE_M = 0.3
"""Height of the fine ground noise added on the refined grid, metres."""
FINE_WAVELENGTHS_M = (14.0, 6.0)
"""Feature sizes of the fine ground noise, metres."""
FINE_SEED = 5200
"""Seed offset of the fine ground noise, apart from the other noise."""
GROOVE_M = 0.35
"""How far a full wash bed is sunk below the eroded grid, metres."""
FINE_PX = 2048
"""Side the refined grid grows to, texels: the largest relief map's (presets' `terrainReliefPx`)."""
MIN_REFINE = 2
"""Fewest times finer than the working grid the refined grid is."""
LOST_LIMIT_M = 6.0
"""Largest lost relief kept, metres, so a hole in the mesh samples cannot spike the map."""


def refine_for(side: int) -> int:
    """How many times finer than a `side` grid its refined grid is: a power of two.

    As many as reach `FINE_PX` (about 1.3 m on a 5 m grid, finer than the relief
    map's texels), never fewer than `MIN_REFINE`, so a huge grid stays cheap.
    """
    refine = MIN_REFINE
    while side * refine * 2 <= FINE_PX:
        refine *= 2
    return refine


def refined(image: np.ndarray) -> np.ndarray:
    """`image` (side, side) at `refine_for(side)` times its side, bilinear (`upsample`)."""
    out = np.asarray(image, dtype=np.float64)
    for _ in range(int(np.log2(refine_for(out.shape[0])))):
        out = upsample(out)
    return out


def fine_heights(work: WorkingGrid, seed: int = 0) -> np.ndarray:
    """The eroded grid refined (`refine_for`): (side * refine, side * refine) heights, metres.

    Noise, grooves and the rock's small relief are scaled by the erosion mask, so
    nothing changes where erosion was not allowed (the editor's ground and its border).
    """
    side = work.eroded.shape[0] * refine_for(work.eroded.shape[0])
    axes = work.frame.texel_axes(side)
    heights = refined(work.eroded)
    noise = FINE_M * fbm(*axes, FINE_WAVELENGTHS_M, seed + FINE_SEED)
    grooves = GROOVE_M * refined(wash_beds(work.flow))
    rock = np.stack([refined(work.cliff), refined(work.scree)])
    detail = noise - grooves + rock_detail(heights, rock, axes, seed)
    return np.asarray(heights + refined(work.mask) * detail)


def lost_relief(work: WorkingGrid, points: np.ndarray, seed: int = 0) -> np.ndarray:
    """Refined heights minus the mesh surface through `points`, metres, on the refined grid.

    `points` are (n, 3) kn5 samples of the built meshes' triangles. Scaled by the
    erosion mask and zero on the grid's edge cells, so the map is flat on the
    editor's ground and where the grid ends.
    """
    side = work.eroded.shape[0]
    mesh = push_pull(*splat(work.frame, side, points))
    lost = fine_heights(work, seed) - refined(mesh)
    cover = refined(edge_cover(side) * work.mask)
    return np.asarray(np.clip(lost, -LOST_LIMIT_M, LOST_LIMIT_M) * cover)


def normal_map(heights: np.ndarray, texel_m: float) -> np.ndarray:
    """uint8 (side, side, 4) tangent-space normal map of a height raster, alpha opaque.

    Red is the normal's part along the columns (+u), green along the rows (+v), blue up.
    """
    rise_v, rise_u = np.gradient(np.asarray(heights, dtype=np.float64), texel_m)
    normal = np.dstack([-rise_u, -rise_v, np.ones_like(rise_u)])
    normal /= np.linalg.norm(normal, axis=2, keepdims=True)
    rgba = np.full((*heights.shape, 4), 255, dtype=np.uint8)
    rgba[..., :3] = np.round(127.5 + 127.5 * normal).astype(np.uint8)
    return rgba


def bake_relief_normal(
    work: WorkingGrid, points: np.ndarray, frame: MacroFrame, side: int
) -> np.ndarray:
    """The normal map of the relief the meshes lost, uint8 (side, side, 4) over `frame`.

    `points` are (n, 3) kn5 samples of the built meshes' triangles; `frame` and `side`
    are the terrain texture's, so the map shares the terrain's UVs.
    """
    lost = lost_relief(work, points)
    x, z = frame.texel_centres(side)
    return normal_map(sample_grid(lost, work.frame, x, z), frame.size_m / side)
