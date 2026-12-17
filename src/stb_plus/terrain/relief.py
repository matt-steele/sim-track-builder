"""The ground's shape as a height raster, and the ambient occlusion baked from it.

AC1's stock ground shader has no ambient occlusion of its own, so hollows, gullies
and the feet of slopes would be lit as brightly as crests. The macro colour
(`ground.GroundField.macro`) carries it instead: the ground's points (the editor's
ground and the terrain) are splatted onto a raster and the holes filled from
coarser levels (push-pull), then each texel is darkened by how far it sits below
the mean height round it at a few radii. That is the large-scale occlusion the eye
reads from a distance; close-up grain comes from the scans' own shading.
"""

from __future__ import annotations

from collections.abc import Sequence
from dataclasses import dataclass, field

import numpy as np

from stb_plus.terrain.paint import MacroFrame

RELIEF_PX = 2048
"""Side of the height raster, texels."""
AO_RADII_M = (6.0, 20.0, 60.0, 180.0)
"""Radii at which a texel's depth below its surroundings is measured, metres."""
AO_DEPTH_SCALE = 0.25
"""Depth below the surroundings, as a share of the radius, that counts as fully occluded."""
AO_STRENGTH = 0.45
"""How dark full occlusion makes the ground: the share of light it takes away."""
MAX_SUBDIVISIONS = 48
"""Most steps a triangle's edge is cut into by `surface_samples` (far, huge triangles
are smooth; the push-pull fills between their samples)."""


@dataclass(frozen=True)
class Relief:
    """Heights over a square frame and the ambient light left at each texel.

    Attributes:
        frame: the plan square the rasters cover, row 0 at v = 0.
        heights: (side, side) kn5 y of the ground, metres.
        light: (side, side) ambient light left, 1 in the open, lower in hollows.

    """

    frame: MacroFrame
    heights: np.ndarray = field(repr=False)
    light: np.ndarray = field(repr=False)

    def light_at(self, x: np.ndarray, z: np.ndarray) -> np.ndarray:
        """Ambient light at kn5 points (x, z), bilinear; points outside take the edge's."""
        return sample_grid(self.light, self.frame, x, z)


def sample_grid(grid: np.ndarray, frame: MacroFrame, x: np.ndarray, z: np.ndarray) -> np.ndarray:
    """A square raster over `frame` read at kn5 points (x, z), bilinear between texel centres.

    Points outside the frame take the nearest edge texel's value. Returns the shape of `x`.
    """
    side = grid.shape[0]
    uv = frame.uv(np.ravel(x), np.ravel(z))
    col = np.clip(uv[:, 0] * side - 0.5, 0.0, side - 1.0)
    row = np.clip(uv[:, 1] * side - 0.5, 0.0, side - 1.0)
    c0, r0 = (
        np.minimum(col.astype(np.int64), side - 2),
        np.minimum(row.astype(np.int64), side - 2),
    )
    fc, fr = col - c0, row - r0
    top = grid[r0, c0] * (1.0 - fc) + grid[r0, c0 + 1] * fc
    bottom = grid[r0 + 1, c0] * (1.0 - fc) + grid[r0 + 1, c0 + 1] * fc
    return np.asarray((top * (1.0 - fr) + bottom * fr).reshape(np.shape(x)))


def surface_samples(positions: np.ndarray, triangles: np.ndarray, spacing_m: float) -> np.ndarray:
    """(n, 3) points over the triangles of a mesh, no further apart than about `spacing_m`.

    Splatting a mesh's vertices alone leaves the texels between them empty, and the
    push-pull then fills them in blocks: a ground of long thin triangles (the editor's
    rows) shows as stripes. Each triangle is cut into a barycentric grid of `k` steps
    a side, `k` from its longest edge (at most `MAX_SUBDIVISIONS`); the vertices come
    first. Raises ValueError for a spacing that is not positive.
    """
    if spacing_m <= 0.0:
        raise ValueError(f"sample spacing must be positive, got {spacing_m}")
    if len(triangles) == 0:
        return np.asarray(positions, dtype=np.float64)
    # Step 1: each triangle's step count from its longest edge.
    corners = positions[triangles]
    edges = np.linalg.norm(corners - np.roll(corners, 1, axis=1), axis=2).max(axis=1)
    steps = np.clip(np.ceil(edges / spacing_m), 1, MAX_SUBDIVISIONS).astype(np.int64)
    # Step 2: triangles with the same count share one barycentric grid (its corners
    # left out: the vertices are already in; shared edge points only count twice).
    out = [np.asarray(positions, dtype=np.float64)]
    for k in np.unique(steps[steps > 1]):
        i, j = np.meshgrid(np.arange(k + 1), np.arange(k + 1), indexing="ij")
        corner = ((i == 0) | (i == k)) & ((j == 0) | (j == k))
        keep = (i + j <= k) & ~corner
        a, b = i[keep] / k, j[keep] / k
        c = corners[steps == k]
        out.append(np.einsum("s,tc->tsc", 1.0 - a - b, c[:, 0]).reshape(-1, 3)
                   + np.einsum("s,tc->tsc", a, c[:, 1]).reshape(-1, 3)
                   + np.einsum("s,tc->tsc", b, c[:, 2]).reshape(-1, 3))  # fmt: skip
    return np.vstack(out)


def splat(frame: MacroFrame, side: int, points: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    """(sum of heights, count) of kn5 `points` falling in each texel of a `side` raster."""
    uv = frame.uv(points[:, 0], points[:, 2])
    col = np.floor(uv[:, 0] * side).astype(np.int64)
    row = np.floor(uv[:, 1] * side).astype(np.int64)
    keep = (col >= 0) & (col < side) & (row >= 0) & (row < side)
    flat = row[keep] * side + col[keep]
    total = np.bincount(flat, weights=points[keep, 1], minlength=side * side)
    count = np.bincount(flat, minlength=side * side).astype(np.float64)
    return total.reshape(side, side), count.reshape(side, side)


def push_pull(total: np.ndarray, count: np.ndarray) -> np.ndarray:
    """Mean heights with every empty texel filled from the next coarser level.

    `total` and `count` are a square power-of-two raster's sums and counts. Raises
    ValueError when no texel has a point.
    """
    if not count.any():
        raise ValueError("no ground points fall inside the relief frame")
    side = total.shape[0]
    if side == 1:
        return np.asarray(total / count)
    # Step 1: the coarser level holds the sums of each 2 x 2 block, and is filled first.
    half = side // 2
    coarse_total = total.reshape(half, 2, half, 2).sum(axis=(1, 3))
    coarse_count = count.reshape(half, 2, half, 2).sum(axis=(1, 3))
    coarse = push_pull(coarse_total, coarse_count)
    # Step 2: texels with points keep their own mean; empty ones take the coarse value.
    up = upsample(coarse)
    return np.asarray(np.where(count > 0, total / np.maximum(count, 1.0), up))


def upsample(image: np.ndarray) -> np.ndarray:
    """`image` at twice its side, each new texel 3:1 between its parent and the next.

    That is bilinear interpolation between texel centres, edges repeated, so filled
    holes slope smoothly instead of standing as blocks.
    """
    out = np.asarray(image, dtype=np.float64)
    for axis in (0, 1):
        before = np.concatenate(
            [out.take([0], axis), out.take(range(out.shape[axis] - 1), axis)], axis
        )
        after = np.concatenate(
            [out.take(range(1, out.shape[axis]), axis), out.take([-1], axis)], axis
        )
        low, high = 0.75 * out + 0.25 * before, 0.75 * out + 0.25 * after
        out = np.stack([low, high], axis=axis + 1).reshape(
            [n * 2 if k == axis else n for k, n in enumerate(out.shape)]
        )
    return np.asarray(out)


def box_mean(image: np.ndarray, radius: int) -> np.ndarray:
    """Mean over a (2 radius + 1) square round each texel, edges repeated (summed areas)."""
    if radius <= 0:
        return np.asarray(image, dtype=np.float64)
    out = np.asarray(image, dtype=np.float64)
    for axis in (0, 1):
        padded = np.concatenate(
            [np.repeat(out.take([0], axis), radius + 1, axis), out,
             np.repeat(out.take([-1], axis), radius, axis)], axis=axis)  # fmt: skip
        sums = np.cumsum(padded, axis=axis)
        count = out.shape[axis]
        high = sums.take(range(2 * radius + 1, 2 * radius + 1 + count), axis)
        low = sums.take(range(count), axis)
        out = (high - low) / (2 * radius + 1)
    return np.asarray(out)


def ambient_light(heights: np.ndarray, texel_m: float, radii_m: Sequence[float]) -> np.ndarray:
    """Light left at each texel: 1 minus `AO_STRENGTH` times its mean occlusion over radii.

    A texel is occluded at a radius by how far it sits below the mean height within
    it, as a share of `AO_DEPTH_SCALE` times the radius, clipped to 0..1.
    """
    occlusion = np.zeros_like(heights, dtype=np.float64)
    for radius_m in radii_m:
        radius = max(1, round(radius_m / texel_m))
        depth = box_mean(heights, radius) - heights
        occlusion += np.clip(depth / (AO_DEPTH_SCALE * radius_m), 0.0, 1.0)
    return np.asarray(1.0 - AO_STRENGTH * occlusion / len(radii_m))


def ground_relief(frame: MacroFrame, points: np.ndarray, side: int = RELIEF_PX) -> Relief:
    """The relief of the ground through kn5 `points` (n, 3) over `frame`.

    `side` must be a power of two. Raises ValueError when it is not, or when no point
    falls inside the frame.
    """
    if side < 2 or side & (side - 1):
        raise ValueError(f"relief side must be a power of two, got {side}")
    heights = push_pull(*splat(frame, side, points))
    return Relief(frame, heights, ambient_light(heights, frame.size_m / side, AO_RADII_M))
