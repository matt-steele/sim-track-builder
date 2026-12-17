"""Comparing a rendered picture with its golden: per-channel tolerance plus a bad-pixel share.

A pixel is bad when any channel differs from the golden by more than the tolerance;
the picture passes when bad pixels are at most the allowed share. Pictures of
different sizes never pass. The diff picture shows bad pixels in magenta over a
dimmed copy of the golden, so a reviewer sees where the change is at a glance.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

DEFAULT_CHANNEL_TOLERANCE = 8
"""Largest per-channel difference (of 255) that still counts as the same colour."""
DEFAULT_BAD_SHARE = 0.002
"""Largest share of bad pixels a passing picture may have (0.2%)."""
DIFF_MARK = (255, 0, 255)
"""Colour of bad pixels in the diff picture."""
DIFF_DIM = 0.35
"""Brightness of the golden behind the marks in the diff picture."""


@dataclass(frozen=True)
class Tolerance:
    """How far a picture may drift from its golden and still pass."""

    channel: int = DEFAULT_CHANNEL_TOLERANCE
    bad_share: float = DEFAULT_BAD_SHARE


@dataclass(frozen=True)
class Comparison:
    """The result of comparing one picture with its golden."""

    bad_pixels: int
    total_pixels: int
    max_delta: int
    same_size: bool
    tolerance: Tolerance

    @property
    def bad_share(self) -> float:
        """Share of bad pixels, 0 to 1 (1 when the sizes differ)."""
        return self.bad_pixels / self.total_pixels if self.same_size and self.total_pixels else 1.0

    @property
    def passed(self) -> bool:
        """Whether the picture is close enough to its golden."""
        return self.same_size and self.bad_share <= self.tolerance.bad_share

    def summary(self) -> str:
        """One line for the check's report."""
        if not self.same_size:
            return "size differs from the golden"
        return (
            f"{self.bad_share:.4%} bad pixels (allowed {self.tolerance.bad_share:.4%}), "
            f"largest channel difference {self.max_delta}"
        )


def compare_images(actual: np.ndarray, golden: np.ndarray, tolerance: Tolerance) -> Comparison:
    """Compares two uint8 pictures (h, w, c); only RGB is compared, alpha is ignored."""
    if actual.shape[:2] != golden.shape[:2]:
        return Comparison(0, 0, 0, same_size=False, tolerance=tolerance)
    delta = _delta(actual, golden)
    bad = delta.max(axis=2) > tolerance.channel
    return Comparison(int(bad.sum()), bad.size, int(delta.max(initial=0)), True, tolerance)


def diff_image(actual: np.ndarray, golden: np.ndarray, tolerance: Tolerance) -> np.ndarray:
    """An RGB picture of the golden, dimmed, with bad pixels marked; the actual if sizes differ."""
    if actual.shape[:2] != golden.shape[:2]:
        return np.ascontiguousarray(actual[:, :, :3])
    bad = _delta(actual, golden).max(axis=2) > tolerance.channel
    out = (golden[:, :, :3].astype(np.float64) * DIFF_DIM).astype(np.uint8)
    out[bad] = DIFF_MARK
    return out


def _delta(actual: np.ndarray, golden: np.ndarray) -> np.ndarray:
    """Absolute per-channel RGB difference as int16, shape (h, w, 3)."""
    return np.abs(actual[:, :, :3].astype(np.int16) - golden[:, :, :3].astype(np.int16))
