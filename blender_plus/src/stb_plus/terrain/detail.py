"""Small landforms laid over the terrain's heights: the knolls, ribs and swales real ground has.

The document's heightmap is 10 m between nodes and the open data 30 m or coarser, so
beyond the editor's ground the terrain is smooth as a sheet: every hill a soft
dome, nothing between them. Real ground is broken at every scale. Two noise layers
are added to the terrain's heights here, both faded in from zero at the border
(so the seam with the editor's ground stays exact):

- relief: rolling knolls and hollows, coarse octaves plus ridged ones (sharp crests
  and rounded valleys, as water leaves them), `DETAIL_M` high;
- micro-relief: the low swells (`landform.MICRO_RELIEF_M`) that also steer the
  drainage washes painted on the ground, so the washes run in the hollows the mesh
  really has.

The octaves fade out where the terrain's rings grow coarse (the fine ones first),
since vertices hundreds of metres apart can only alias them. Noise is laid on a plan grid in world
metres and read back at the vertices, so the same place always gets the same bumps.
"""

from __future__ import annotations

import numpy as np

from stb_plus.terrain.field import GridField
from stb_plus.terrain.heights import smoothstep
from stb_plus.terrain.noise import fbm

DETAIL_M = 4.0
"""Largest height of the rolling relief, metres."""
COARSE_WAVELENGTHS_M = (420.0, 160.0)
"""Feature sizes of the rolling relief's smooth octaves, metres."""
RIDGE_WAVELENGTHS_M = (90.0, 36.0)
"""Feature sizes of its ridged octaves (sharp crests, rounded hollows), metres."""
RIDGE_SHARE = 0.4
"""Share of the relief's height in the ridged octaves."""
MICRO_RELIEF_M = 1.6
"""Largest height of the low swells that also steer the painted washes, metres."""
MICRO_WAVELENGTHS_M = (220.0, 80.0, 30.0)
"""Feature sizes of the low swells, coarsest first, metres."""
MICRO_SEED = 3000
"""Seed offset of the low swells, apart from the other noise."""
DETAIL_SEED = 5000
"""Seed offset of the rolling relief."""
FADE_IN_M = 90.0
"""Distance from the border over which the detail grows from nothing, metres."""
FINE_UNTIL_M = 420.0
"""Distance from the border where the fine octaves start to fade (the rings coarsen), metres."""
FINE_FADE_M = 300.0
"""Distance over which the fine octaves fade out past `FINE_UNTIL_M`, metres."""
COARSE_UNTIL_M = 650.0
"""Distance from the border where the smooth octaves start to fade, metres (out there
vertices are 100 m or more apart, and even 400 m swells turn into facets)."""
COARSE_FADE_M = 400.0
"""Distance over which the smooth octaves fade out past `COARSE_UNTIL_M`, metres."""
GRID_M = 5.0
"""Spacing of the plan grid the noise is laid on and read back from, metres."""


def micro_relief(xs: np.ndarray, zs: np.ndarray, seed: int) -> np.ndarray:
    """(len(zs), len(xs)) heights of the low swells on a plan grid, metres."""
    return np.asarray(MICRO_RELIEF_M * fbm(xs, zs, MICRO_WAVELENGTHS_M, seed + MICRO_SEED))


def ridged(xs: np.ndarray, zs: np.ndarray, seed: int) -> np.ndarray:
    """(len(zs), len(xs)) ridged noise about -1..1: sharp crests where fbm crosses zero."""
    return np.asarray(1.0 - 2.0 * np.abs(fbm(xs, zs, RIDGE_WAVELENGTHS_M, seed)))


def detail_grids(xz: np.ndarray, seed: int) -> tuple[GridField, GridField]:
    """(coarse, fine) detail height fields on a plan grid covering kn5 points `xz` (n, 2).

    Coarse holds the smooth octaves; fine the ridged ones and the low swells.
    """
    low = np.floor(xz.min(axis=0) / GRID_M) * GRID_M - GRID_M
    high = xz.max(axis=0) + 2.0 * GRID_M
    xs = np.arange(low[0], high[0], GRID_M)
    # why: grids run south to north (plan north is -z), so rows go from the largest z down.
    norths = np.arange(-high[1], -low[1] + GRID_M, GRID_M)
    zs = -norths
    own = seed + DETAIL_SEED
    coarse = (1.0 - RIDGE_SHARE) * DETAIL_M * fbm(xs, zs, COARSE_WAVELENGTHS_M, own)
    fine = RIDGE_SHARE * DETAIL_M * ridged(xs, zs, own + 1) + micro_relief(xs, zs, seed)
    origin = (float(xs[0]), float(norths[0]))
    return GridField(origin, GRID_M, coarse), GridField(origin, GRID_M, fine)


def relief_detail(xz: np.ndarray, distance_m: np.ndarray, seed: int = 0) -> np.ndarray:
    """Height to add at kn5 points `xz` (n, 2) lying `distance_m` (n,) outside the border.

    Zero at the border, growing over `FADE_IN_M`; the fine octaves fade out past
    `FINE_UNTIL_M`, the smooth ones past `COARSE_UNTIL_M`. Returns (n,) metres.
    """
    if len(xz) == 0:
        return np.zeros(0)
    coarse, fine = detail_grids(xz, seed)
    x, z = xz[:, 0], xz[:, 1]
    grow = smoothstep(distance_m / FADE_IN_M)
    keep_fine = 1.0 - smoothstep((distance_m - FINE_UNTIL_M) / FINE_FADE_M)
    keep_coarse = 1.0 - smoothstep((distance_m - COARSE_UNTIL_M) / COARSE_FADE_M)
    near = keep_coarse * coarse.bilinear(x, z) + keep_fine * fine.bilinear(x, z)
    return np.asarray(grow * near)
