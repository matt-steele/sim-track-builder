"""A model's plan footprint: the rectangle a prop stands on, in its own frame (T-57, T-273).

The fitting that probed the built ground for a spot went when the editor's Decor list became
the only source of placement; what stays is the rectangle, sampled for shadows and keep-out.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np


@dataclass(frozen=True)
class Footprint:
    """A model's plan rectangle in its own frame (x right, z back from its front), metres."""

    min_x: float
    max_x: float
    min_z: float
    max_z: float

    @property
    def reach_m(self) -> float:
        """Distance from the origin to the rectangle's farthest corner."""
        return float(np.hypot(max(-self.min_x, self.max_x), max(-self.min_z, self.max_z)))
