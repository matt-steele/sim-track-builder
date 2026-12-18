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
    actual: np.ndarray, expected: np.ndarray, tolerance: int = TOLERANCE
) -> ImageDifference:
    """How uint8 `actual` differs from `expected`. Raises ValueError when shapes differ."""
    if actual.shape != expected.shape:
        raise ValueError(f"images differ in shape: {actual.shape} and {expected.shape}")
    gap = np.abs(actual.astype(np.int16) - expected.astype(np.int16))
    per_texel = gap.reshape(gap.shape[0], gap.shape[1], -1).max(axis=2)
    bad = float((per_texel > tolerance).mean())
    return ImageDifference(int(gap.max()), float(gap.mean()), bad)
