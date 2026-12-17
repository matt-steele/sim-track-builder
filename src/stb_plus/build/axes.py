"""Converting between the kn5 world frame and Blender's.

kn5 (and the intermediate document) is Y up, x east, z south. Blender is Z up. The
conversion is a proper rotation (x, y, z) -> (x, -z, y), so face winding and
handedness survive it, and it round-trips exactly.
"""

from __future__ import annotations

import numpy as np

KN5_TO_BLENDER = np.array([[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]])
"""Row-vector matrix: `points @ KN5_TO_BLENDER` maps kn5 points into Blender space."""


def to_blender(points: np.ndarray) -> np.ndarray:
    """kn5 points (..., 3) in Blender space."""
    return np.asarray(np.asarray(points, dtype=np.float64) @ KN5_TO_BLENDER)


def from_blender(points: np.ndarray) -> np.ndarray:
    """Blender points (..., 3) back in kn5 space."""
    return np.asarray(np.asarray(points, dtype=np.float64) @ KN5_TO_BLENDER.T)
