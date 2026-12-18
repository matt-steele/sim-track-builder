"""The working grid's masks: where water ran, where the eroded ground curves and steepens.

Erosion leaves two things on the working grid (`working.WorkingGrid`): the eroded
heights and how much water ran through each cell. The paint and the scatter read
them here as 0..1 masks, so a wash is painted (and kept clear of plants) in the
channel the erosion really cut, not in one a second drainage model guessed:

- wash: beds where the flow gathered, from the grid's flow;
- crest and hollow: the eroded ground's convexity, at the grid's cell (finer than the
  terrain's outer rings, so the paint keeps the gullies their triangles lose);
- steep: the eroded ground's slope;
- cliff and scree: bare rock where the ground is too steep to hold soil, and the
  debris fallen from it (`cliffs`).

The grid covers the ground and the erosion's reach round it only. `cover` says how
far each cell can be trusted (it fades to nothing over the grid's last cells), every
mask is zero where the grid has no say, and `on_landform` mixes the grid's washes
and convexity into a `Landform` by it, leaving the land beyond as it was.
"""

from __future__ import annotations

from collections.abc import Iterator, Mapping
from dataclasses import dataclass, field, replace
from functools import cached_property

import numpy as np

from stb_plus.terrain.heights import smoothstep
from stb_plus.terrain.landform import Landform, convexity_of
from stb_plus.terrain.paint import MacroFrame
from stb_plus.terrain.relief import box_mean, sample_grid
from stb_plus.terrain.weathering import CONVEXITY_SPAN, STEEP_FROM, STEEP_SPAN
from stb_plus.terrain.working import WorkingGrid

WASH_FLOW_FROM = 0.45
"""Flow (0..1, the grid's log scale) where a wash bed starts to show."""
WASH_FLOW_FULL = 0.75
"""Flow at which a cell is a full wash bed."""
WASH_WIDEN_CELLS = 1
"""Half-width of the box blur that gives the beds banks instead of one-cell lines, cells."""
WASH_GAIN = 1.6
"""Gain on the blurred wash, so big washes widen and small ones stay narrow."""
SLOPE_SMOOTH_CELLS = 1
"""Half-width of the box blur on heights before their slope is taken, cells."""
EDGE_CELLS = 6
"""Cells from the grid's edge over which its cover grows from nothing."""
MASKS = ("wash", "crest", "hollow", "steep", "cliff", "scree")
"""The names of the 0..1 masks `WorkMasks.at` reads."""
ROCK = ("cliff", "scree")
"""The masks the working grid's cliffs give, in `WorkMasks.rock` order."""


@dataclass(frozen=True)
class WorkMasks:
    """Rasters over the working grid's frame, row 0 at v = 0.

    Attributes:
        frame: the plan square the rasters cover.
        wash: (side, side) 0..1 strength of a wash bed in each cell.
        convexity: (side, side) height above the mean round each cell, per metre of
            radius (positive on crests, negative in hollows).
        slope: (side, side) rise over run of the eroded ground.
        cover: (side, side) 0..1 how far the grid is trusted (zero on its edge cells).
        rock: (2, side, side) 0..1 cliff and scree, as the working grid holds them.

    """

    frame: MacroFrame
    wash: np.ndarray = field(repr=False)
    convexity: np.ndarray = field(repr=False)
    slope: np.ndarray = field(repr=False)
    cover: np.ndarray = field(repr=False)
    rock: np.ndarray = field(repr=False)

    def raster(self, name: str) -> np.ndarray:
        """The (side, side) 0..1 mask `name` (one of `MASKS`), before the cover.

        Raises KeyError for another name.
        """
        if name == "wash":
            return self.wash
        if name in ROCK:
            return np.asarray(self.rock[ROCK.index(name)])
        if name == "steep":
            return np.asarray(smoothstep((self.slope - STEEP_FROM) / STEEP_SPAN))
        sign = {"crest": 1.0, "hollow": -1.0}[name]
        return np.asarray(np.clip(sign * self.convexity / CONVEXITY_SPAN, 0.0, 1.0))

    @cached_property
    def covered(self) -> dict[str, np.ndarray]:
        """Every mask of `MASKS` times the cover, rasterised once and kept."""
        return {name: self.raster(name) * self.cover for name in MASKS}

    def at(self, name: str, x: np.ndarray, z: np.ndarray) -> np.ndarray:
        """The mask `name` (one of `MASKS`) at kn5 points (x, z): 0..1, zero off the grid.

        Raises KeyError for another name.
        """
        return sample_grid(self.covered[name], self.frame, x, z)

    def all_at(self, x: np.ndarray, z: np.ndarray) -> Mapping[str, np.ndarray]:
        """Every mask of `MASKS` at kn5 points (x, z), by name, each sampled when first read.

        A scatter rule reads only the landforms it weights (`MaskSamples`).
        """
        return MaskSamples(self, x, z)


class MaskSamples(Mapping[str, np.ndarray]):
    """The masks at a set of kn5 points, each sampled only when it is read."""

    def __init__(self, masks: WorkMasks, x: np.ndarray, z: np.ndarray) -> None:
        """Holds the masks and the points; samples nothing yet."""
        self._masks, self._x, self._z = masks, x, z

    def __getitem__(self, name: str) -> np.ndarray:
        """The mask `name` at the points; KeyError for a name not in `MASKS`."""
        return self._masks.at(name, self._x, self._z)

    def __contains__(self, name: object) -> bool:
        """Whether `name` is one of `MASKS` (without sampling it)."""
        return name in MASKS

    def __iter__(self) -> Iterator[str]:
        """The names of `MASKS`, in order."""
        return iter(MASKS)

    def __len__(self) -> int:
        """How many masks there are."""
        return len(MASKS)


def edge_cover(side: int) -> np.ndarray:
    """(side, side) 0..1 trust in a grid's cells: zero on the edge, one `EDGE_CELLS` in."""
    index = np.arange(side)
    along = smoothstep(np.minimum(index, side - 1 - index) / EDGE_CELLS)
    return np.asarray(np.outer(along, along))


def wash_beds(flow: np.ndarray) -> np.ndarray:
    """0..1 wash beds of a grid's `flow`: the gathered flow, a little widened."""
    beds = smoothstep((flow - WASH_FLOW_FROM) / (WASH_FLOW_FULL - WASH_FLOW_FROM))
    return np.asarray(np.clip(WASH_GAIN * box_mean(beds, WASH_WIDEN_CELLS), 0.0, 1.0))


def work_masks(work: WorkingGrid) -> WorkMasks:
    """The masks of the eroded working grid `work`."""
    cell = work.cell_m
    # Step 1: the slope of the eroded ground, a little smoothed so single cells do not flicker.
    rise_z, rise_x = np.gradient(box_mean(work.eroded, SLOPE_SMOOTH_CELLS), cell)
    # Step 2: the beds, the curvature and how far the grid reaches.
    return WorkMasks(
        work.frame,
        wash_beds(work.flow),
        convexity_of(work.eroded, cell),
        np.hypot(rise_x, rise_z),
        edge_cover(work.eroded.shape[0]),
        np.stack([work.cliff, work.scree]),
    )


def on_landform(landform: Landform, masks: WorkMasks | None) -> Landform:
    """`landform` with the grid's washes and convexity where `masks` covers it.

    Beyond the grid (and with no grid) the landform's own stay. The grid's washes lie
    in the channels the erosion cut into the mesh, so they are not meandered.
    """
    if masks is None:
        return landform
    x, z = landform.frame.texel_centres(landform.washes.shape[0])
    cover = sample_grid(masks.cover, masks.frame, x, z)
    washes = landform.washes * (1.0 - cover) + masks.at("wash", x, z)
    convexity = sample_grid(masks.convexity * masks.cover, masks.frame, x, z)
    convexity += landform.convexity * (1.0 - cover)
    return replace(landform, washes=np.clip(washes, 0.0, 1.0), convexity=convexity)
