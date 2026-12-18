"""Comparing baked images within a tolerance (NFR-23): bakes are close, not identical."""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

TOLERANCE = 6
"""Largest per-channel difference (of 255) a texel may show and still match."""
BAD_SHARE = 0.005
"""Largest share of texels that may differ by more than the tolerance."""


@dataclass(frozen=True)
class ImageDifference:
    """How two uint8 images differ.

    Attributes:
        worst: the largest per-channel difference, 0..255.
        mean: the mean per-channel difference.
        bad_share: the share of texels with a channel over the tolerance, 0..1.
        limit: the share allowed.

    """

    worst: int
    mean: float
    bad_share: float
    limit: float = BAD_SHARE

    @property
    def passed(self) -> bool:
        """True when no more than the allowed share of texels is over the tolerance."""
        return self.bad_share <= self.limit


def image_difference(
    actual: np.ndarray,
    expected: np.ndarray,
    tolerance: int = TOLERANCE,
    where: np.ndarray | None = None,
) -> ImageDifference:
    """How uint8 `actual` differs from `expected`, over the texels `where` is True (all: None).

    Raises ValueError when the shapes differ or `where` picks no texel.
    """
    if actual.shape != expected.shape:
        raise ValueError(f"images differ in shape: {actual.shape} and {expected.shape}")
    gap = np.abs(actual.astype(np.int16) - expected.astype(np.int16))
    per_channel = gap.reshape(gap.shape[0], gap.shape[1], -1)
    if where is not None:
        if not where.any():
            raise ValueError("no texel to compare")
        per_channel = per_channel[where][None]
    per_texel = per_channel.max(axis=2)
    bad = float((per_texel > tolerance).mean())
    return ImageDifference(int(per_channel.max()), float(per_channel.mean()), bad)


def uv_islands(corners: np.ndarray, side: int, inset: int = 0) -> np.ndarray:
    """Texels of a (side, side) image whose centre is in a UV triangle; bool, row 0 at v = 0.

    `corners` are (triangles, 3, 2) UVs. `inset` texels are taken off every island's
    edge, where a bake's margin and filtering meet the neighbouring texels.
    """
    # Step 1: each triangle's texels, by edge functions over its bounding box.
    inside = np.zeros((side, side), dtype=bool)
    points = np.asarray(corners, dtype=np.float64) * side - 0.5
    for a, b, c in points:
        low = np.clip(np.floor(np.minimum(np.minimum(a, b), c)), 0, side - 1).astype(int)
        high = np.clip(np.ceil(np.maximum(np.maximum(a, b), c)), 0, side - 1).astype(int)
        v, u = np.mgrid[low[1] : high[1] + 1, low[0] : high[0] + 1]
        edges = [_edge(p, q, u, v) for p, q in ((a, b), (b, c), (c, a))]
        hit = np.all([e >= 0 for e in edges], axis=0) | np.all([e <= 0 for e in edges], axis=0)
        inside[low[1] : high[1] + 1, low[0] : high[0] + 1] |= hit
    # Step 2: the inset, a texel at a time (a texel stays when its four neighbours are in).
    for _ in range(inset):
        kept = inside.copy()
        kept[1:, :] &= inside[:-1, :]
        kept[:-1, :] &= inside[1:, :]
        kept[:, 1:] &= inside[:, :-1]
        kept[:, :-1] &= inside[:, 1:]
        kept[[0, -1], :] = kept[:, [0, -1]] = False
        inside = kept
    return inside


def _edge(p: np.ndarray, q: np.ndarray, u: np.ndarray, v: np.ndarray) -> np.ndarray:
    """Which side of the line p to q each texel centre (u, v) lies on (signed area)."""
    return np.asarray((q[0] - p[0]) * (v - p[1]) - (q[1] - p[1]) * (u - p[0]))
