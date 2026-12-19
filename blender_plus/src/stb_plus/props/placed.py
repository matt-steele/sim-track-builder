"""What a placed prop is, and the ground it is placed on (T-57, T-273).

The editor's Decor list decides where each prop stands (`stb_plus.props.decor` reads it);
this module holds the shared result types so meshes, shadows and the build agree on them.
"""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

from stb_plus.props.fit import Footprint

GANTRY_RULE = "gantry"
"""The decor kind of the start gantry, whose model is built to the item's span."""
MARSHAL_RULE = "marshalPost"
"""The decor kind of the marshal posts, which the access spurs lead to."""
UNIT_SCALE = (1.0, 1.0, 1.0)
"""A prop drawn at the library model's own size."""


@dataclass(frozen=True)
class PlacedProp:
    """One placed library model.

    Attributes:
        rule: the decor kind that placed it (`gantry`, `marshalPost`, ...).
        model: the library model name.
        position: (3,) base point in the kn5 frame.
        yaw: turn about +y, radians (model +z goes to plan (sin, cos)).
        s: centreline distance it belongs to (for chunking).
        span_m: clear span between the gantry's legs; 0 for every other model.
        variant: the prop's number within its kind in list order, 0 up (a marshal post
            shows `variant + 1`).
        drop_m: how far the gantry's legs reach below its base; 0 for every other model.
        feet: the plan rectangles it stands on, in its own frame; empty means the model's own.
        scale: the (x, y, z) stretch that fits the model to the item's size.
        meshes: names of the editor's drawn meshes this prop replaces (hidden in the kn5).

    """

    rule: str
    model: str
    position: np.ndarray
    yaw: float
    s: float
    span_m: float = 0.0
    variant: int = 0
    drop_m: float = 0.0
    feet: tuple[Footprint, ...] = ()
    scale: tuple[float, float, float] = UNIT_SCALE
    meshes: tuple[str, ...] = ()


@dataclass
class Placement:
    """Every placed prop, how many items had no library model, and the ground they took.

    `occupied` (k, 2) holds every placed footprint's plan samples, so later stages
    (scatter) can keep clear of the props as they do of walls. `skipped` counts decor
    items per kind that stay as the editor drew them.
    """

    props: list[PlacedProp] = field(default_factory=list)
    skipped: dict[str, int] = field(default_factory=dict)
    occupied: np.ndarray = field(default_factory=lambda: np.zeros((0, 2)))

    def counts(self) -> dict[str, int]:
        """Placed props per rule, in first-placed order."""
        out: dict[str, int] = {}
        for prop in self.props:
            out[prop.rule] = out.get(prop.rule, 0) + 1
        return out
