"""Small decal settings and footprints for the decal tests."""

import numpy as np

from stb_plus.scatter import DecalKind, DecalSettings

PEBBLES = DecalKind("rock", (0, 1), 4.0, 1.5, (0.3, 0.6))
"""A rule with plenty of decals per cell so small footprints still draw some."""


def decal_settings(*kinds, **changes):
    """Decal settings around `kinds` (one `PEBBLES` rule when none), changed by keyword."""
    values = dict(
        texture="decal",
        grid=(2, 1),
        seed=3,
        chunk_m=20.0,
        lod_out_m=200.0,
        cell_m=0.5,
        lift_m=0.01,
        max_slope_deg=35.0,
        segments=2,
        inset=0.05,
        max_count=10_000,
        kinds=tuple(kinds) or (PEBBLES,),
    )
    values.update(changes)
    return DecalSettings(**values)


def footprints(x=30.0, z=30.0, count=12):
    """Rock footprints: `count` plan points on a small ring round (x, z)."""
    angle = np.linspace(0.0, 2.0 * np.pi, count, endpoint=False)
    return {"rock": np.stack([x + np.cos(angle), z + np.sin(angle)], axis=1)}
