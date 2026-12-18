"""Converting between the kn5 world frame and Blender's.

kn5 (and the intermediate document) is Y up, x east, z south. Blender is Z up. The
conversion is a proper rotation (x, y, z) -> (x, -z, y), so face winding and
handedness survive it. It moves and negates coordinates without arithmetic, so it
round-trips bit for bit (signed zeros included), which lets the Game collection
borrow a scene mesh and turn it back into the exact kn5 positions (`game_meshes`).
"""

from __future__ import annotations

import numpy as np


def to_blender(points: np.ndarray) -> np.ndarray:
    """kn5 points (..., 3) in Blender space, (x, -z, y), exactly."""
    turned = np.asarray(points, dtype=np.float64)
    return np.stack([turned[..., 0], -turned[..., 2], turned[..., 1]], axis=-1)


def from_blender(points: np.ndarray) -> np.ndarray:
    """Blender points (..., 3) back in kn5 space, (x, z, -y): the exact inverse."""
    turned = np.asarray(points, dtype=np.float64)
    return np.stack([turned[..., 0], turned[..., 2], -turned[..., 1]], axis=-1)
