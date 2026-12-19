"""Height queries over surfaces in order of preference: "what is under this x, z?", layer first.

Where two physics surfaces overlap a few centimetres apart, the nearest-height rule of
`SurfaceIndex` picks between them by the caller's guess. The pit lane sits 2 cm above
the ground it lies on, also where it joins the lap road, and kerb ribs stand 2 cm
proud of their kerb, so a road vertex guessed 1 cm high could land on either. A
`LayeredSurface` asks its layers in turn instead: a point takes the first layer with a
surface under it within `reach_m` of its height, so the lap road stays on the lap's
own physics and only falls back to the others where the lap has none.
"""

from __future__ import annotations

import math

import numpy as np

from stb_plus.core.surface_index import Hits, SurfaceIndex


class LayeredSurface:
    """Surfaces asked in order: each point takes the first layer that has a level surface under it.

    Same `hits` call as `SurfaceIndex`, so the conform and its checks take either.
    """

    def __init__(self, layers: tuple[SurfaceIndex, ...], reach_m: float = math.inf) -> None:
        """Layers in order of preference; `reach_m` is how far in height a hit may be and count.

        Raises ValueError without a layer.
        """
        if not layers:
            raise ValueError("a layered surface needs at least one layer")
        self.layers = layers
        self.reach_m = reach_m

    def hits(self, x: np.ndarray, z: np.ndarray, near_y: np.ndarray | None = None) -> Hits:
        """The surface point under each (x, z) from the first layer that has one in reach.

        A point no layer has in reach takes the first layer's hit at any height, so a
        caller that measures how far off a level miss is still gets an answer.
        """
        px = np.asarray(x, dtype=np.float64).ravel()
        position = np.full((len(px), 3), np.nan)
        normal = np.full((len(px), 3), np.nan)
        answers = [layer.hits(x, z, near_y) for layer in self.layers]
        # Step 1: in reach, layer by layer; a point keeps the first layer that answers.
        for answer in answers:
            usable = answer.found & np.isnan(position[:, 1])
            if near_y is not None:
                near = np.asarray(near_y, dtype=np.float64).ravel()
                usable &= np.abs(answer.height - near) <= self.reach_m
            position[usable], normal[usable] = answer.position[usable], answer.normal[usable]
        # Step 2: what is left takes the first hit at any height.
        for answer in answers:
            usable = answer.found & np.isnan(position[:, 1])
            position[usable], normal[usable] = answer.position[usable], answer.normal[usable]
        return Hits(position, normal)
