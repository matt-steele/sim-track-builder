"""The ground's landforms read from its relief: slopes, crests, hollows and drainage washes.

A landscape reads as real from a distance because its colour follows its shape:
water cuts branching washes down every slope and leaves paler sand (or damper,
darker soil) in their beds; steep faces lose their soil and show rock; crests are
scoured and bleached while hollows collect fines. The relief raster
(`relief.Relief`) gives the shape; this module turns it into those fields, all on
the relief's frame and in world metres so every texture frame reads the same ones.

Drainage is routed with D8 (each cell drains to its steepest lower neighbour). Pits
are not filled: a wash that reaches one ends there, as desert washes fan out and
die in a flat; filled pits are flats that D8 crosses in long straight runs, which
read as canals. The editor's ground and much of a desert are almost flat; a little
hidden micro-relief (`micro_relief`), noise a metre or two high, is added before
routing so washes meander and branch as they do on real alluvial fans. The terrain
mesh carries the same swells (`detail`), so beyond the editor's ground the washes
lie in real hollows.
"""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

from stb_plus.terrain.detail import micro_relief
from stb_plus.terrain.heights import smoothstep
from stb_plus.terrain.noise import fbm
from stb_plus.terrain.paint import MacroFrame
from stb_plus.terrain.relief import Relief, box_mean, sample_grid, upsample

FLOW_PX = 512
"""Side of the raster drainage is routed on, cells (the relief's, coarsened)."""
WASH_START_M2 = 1.5e3
"""Area drained through a cell at which a wash starts to show, square metres."""
WASH_FULL_M2 = 1.2e5
"""Area drained through a cell at which its wash is at full strength, square metres."""
CONVEXITY_RADII_M = (12.0, 48.0)
"""Radii at which a texel's height above its surroundings is measured, metres."""
WASH_WIDEN_CELLS = 1
"""Half-width of the box blur that gives washes beds instead of one-cell lines, flow cells."""
WASH_GAIN = 2.2
"""Gain on the blurred wash strength, so big washes widen and small ones stay narrow."""
MEANDER_M = 14.0
"""Farthest a wash's course is pushed sideways by noise, so D8's straight runs wander, metres."""
MEANDER_WAVELENGTHS_M = (90.0, 30.0)
"""Feature sizes of the meander noise, metres."""
MEANDER_SEED = 3500
"""Seed offset of the meander noise, apart from the other noise."""
RISE_SMOOTH_TEXELS = 6
"""Half-width of the box blur on heights before their rise is taken, texels (about 10 m:
wider than the editor's 10 m heightmap streaks, so rills and rock do not trace them)."""
NEIGHBOURS = ((-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1))
"""Row and column steps to a cell's eight neighbours."""


@dataclass(frozen=True)
class Landform:
    """Fields of the ground's shape over the relief's frame, row 0 at v = 0.

    Attributes:
        frame: the plan square the rasters cover.
        rise_x: (side, side) rise of the ground per metre east (kn5 +x).
        rise_z: (side, side) rise of the ground per metre south (kn5 +z).
        convexity: (side, side) height above the mean round each texel, as a share of
            the radius (positive on crests, negative in hollows), averaged over radii.
        washes: (side, side) 0..1 strength of a drainage wash in each texel.

    """

    frame: MacroFrame
    rise_x: np.ndarray = field(repr=False)
    rise_z: np.ndarray = field(repr=False)
    convexity: np.ndarray = field(repr=False)
    washes: np.ndarray = field(repr=False)

    def at(self, name: str, x: np.ndarray, z: np.ndarray) -> np.ndarray:
        """The field `name` at kn5 points (x, z), bilinear.

        `name` is "rise_x", "rise_z", "convexity", "washes" or "slope" (rise over run,
        from the two rises).
        """
        if name == "slope":
            return np.asarray(np.hypot(self.at("rise_x", x, z), self.at("rise_z", x, z)))
        grids = {"rise_x": self.rise_x, "rise_z": self.rise_z}
        grids |= {"convexity": self.convexity, "washes": self.washes}
        return sample_grid(grids[name], self.frame, x, z)


def coarsen(image: np.ndarray, side: int) -> np.ndarray:
    """A square power-of-two `image` averaged down to `side` (a power of two no larger)."""
    factor = image.shape[0] // side
    if factor <= 1:
        return np.asarray(image, dtype=np.float64)
    return np.asarray(image.reshape(side, factor, side, factor).mean(axis=(1, 3)))


def receivers(heights: np.ndarray) -> np.ndarray:
    """Flat index of each cell's steepest lower neighbour (D8), or -1 where none is lower."""
    rows, cols = heights.shape
    padded = np.pad(heights, 1, mode="edge")
    best = np.zeros(heights.shape)
    target = np.full(heights.shape, -1, dtype=np.int64)
    r, c = np.meshgrid(np.arange(rows), np.arange(cols), indexing="ij")
    for dr, dc in NEIGHBOURS:
        drop = (heights - padded[1 + dr : 1 + dr + rows, 1 + dc : 1 + dc + cols]) / np.hypot(dr, dc)
        nr, nc = np.clip(r + dr, 0, rows - 1), np.clip(c + dc, 0, cols - 1)
        better = drop > best
        best = np.where(better, drop, best)
        target = np.where(better, nr * cols + nc, target)
    return target


def drained_area(heights: np.ndarray, cell_m: float) -> np.ndarray:
    """Area draining through each cell (itself included), square metres, by D8 on `heights`."""
    target = receivers(heights).ravel().tolist()
    area = [cell_m * cell_m] * len(target)
    # why: highest first, so each cell has all its inflow before it passes it on.
    for cell in np.argsort(heights.ravel(), kind="stable")[::-1].tolist():
        down = target[cell]
        if down >= 0:
            area[down] += area[cell]
    return np.asarray(area).reshape(heights.shape)


def wash_strength(area_m2: np.ndarray) -> np.ndarray:
    """0..1 wash strength of drained areas, rising on a log scale from start to full."""
    span = np.log(WASH_FULL_M2 / WASH_START_M2)
    return smoothstep(np.log(np.maximum(area_m2, 1e-9) / WASH_START_M2) / span)


def convexity_of(heights: np.ndarray, texel_m: float) -> np.ndarray:
    """Mean over `CONVEXITY_RADII_M` of height above the mean within each radius, per metre."""
    total = np.zeros_like(heights, dtype=np.float64)
    for radius_m in CONVEXITY_RADII_M:
        radius = max(1, round(radius_m / texel_m))
        total += (heights - box_mean(heights, radius)) / radius_m
    return np.asarray(total / len(CONVEXITY_RADII_M))


def landform(relief: Relief, seed: int = 0) -> Landform:
    """The slopes, crests and washes of `relief`; `seed` varies the hidden micro-relief."""
    frame, heights = relief.frame, relief.heights
    side = heights.shape[0]
    texel_m = frame.size_m / side
    # Step 1: the ground's rise (a little smoothed, so slopes do not flicker across the
    # editor's triangles) and convexity at the relief's own resolution.
    rise_z, rise_x = np.gradient(box_mean(heights, RISE_SMOOTH_TEXELS), texel_m)
    # Step 2: drainage on a coarser raster, steered by the micro-relief, then enlarged.
    flow_side = min(FLOW_PX, side)
    xs, zs = frame.texel_axes(flow_side)
    coarse = coarsen(heights, flow_side) + micro_relief(xs, zs, seed)
    washes = wash_strength(drained_area(coarse, frame.size_m / flow_side))
    washes = np.clip(WASH_GAIN * box_mean(washes, WASH_WIDEN_CELLS), 0.0, 1.0)
    while washes.shape[0] < side:
        washes = upsample(washes)
    washes = meandered(washes, frame, seed)
    convexity = convexity_of(heights, texel_m)
    return Landform(frame, rise_x, rise_z, convexity, np.clip(washes, 0.0, 1.0))


def meandered(washes: np.ndarray, frame: MacroFrame, seed: int) -> np.ndarray:
    """`washes` read at points pushed sideways by noise, so their straight runs wander."""
    xs, zs = frame.texel_axes(washes.shape[0])
    seed += MEANDER_SEED
    dx = MEANDER_M * fbm(xs, zs, MEANDER_WAVELENGTHS_M, seed)
    dz = MEANDER_M * fbm(xs, zs, MEANDER_WAVELENGTHS_M, seed + 1)
    x, z = np.meshgrid(xs, zs)
    return sample_grid(washes, frame, x + dx, z + dz)
