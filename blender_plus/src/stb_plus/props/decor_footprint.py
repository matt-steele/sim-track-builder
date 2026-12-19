"""A decor item's plan footprint as sample points (T-274, T-273).

Shared by the props (which mark the ground they stand on) and the scatter's keep-out
(`stb_plus.build.decor_keepout`); it lives here because the build imports the props.
"""

from __future__ import annotations

import math
from collections.abc import Mapping
from typing import Any

import numpy as np

DECOR_SAMPLE_M = 1.0
"""Spacing of the plan points taken over each item's footprint, metres."""


def footprint_points(item: Mapping[str, Any], step_m: float = DECOR_SAMPLE_M) -> np.ndarray:
    """(n, 2) plan points (x, z) over `item`'s footprint, edges included, `step_m` apart at most.

    The footprint is the rectangle `widthM` by `depthM` centred on `position`, turned
    `rotationDeg` clockwise on the map, as the editor draws it: its width runs along
    (cos, sin) and its depth along (-sin, cos) in the plan's (x, z).
    """
    # Step 1: the rectangle's own axes, in steps no longer than `step_m`.
    width, depth = float(item["widthM"]), float(item["depthM"])
    along = np.linspace(-width / 2.0, width / 2.0, max(2, math.ceil(width / step_m) + 1))
    across = np.linspace(-depth / 2.0, depth / 2.0, max(2, math.ceil(depth / step_m) + 1))
    u, v = np.meshgrid(along, across)
    # Step 2: turned about the centre and moved there.
    turn = math.radians(float(item["rotationDeg"]))
    cos, sin = math.cos(turn), math.sin(turn)
    x0, _, z0 = item["position"]
    x = x0 + u.ravel() * cos - v.ravel() * sin
    z = z0 + u.ravel() * sin + v.ravel() * cos
    return np.column_stack([x, z])
