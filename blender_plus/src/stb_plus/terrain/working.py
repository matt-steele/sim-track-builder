"""The terrain's working grid: the ground as a dense height raster, displaced and eroded.

The terrain mesh is coarse by design (rings 10 m apart near the track, hundreds far
out), but land is shaped at a finer scale. The working grid holds the whole ground
(the editor's and the terrain round it) as a square raster a few metres to the
cell, runs erosion over it (`erosion`), and hands the change back to the mesh's
vertices. It also keeps what the water did (the flow), and where the rock stands bare
and where debris lies (`cliffs`), for paint and scatter.

Erosion is masked: nothing inside the border (the editor's ground and its physics
never move), growing from zero over `FADE_IN_M` outside it so the seam stays exact,
and fading out again where the rings grow too coarse to show a gully
(`UNTIL_M` to `UNTIL_M + FADE_OUT_M`). The raster covers the border's hull plus that
reach, at the smallest power-of-two side whose cells are `CELL_M` or finer.
"""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

from stb_plus.terrain.cliffs import cliff_faces
from stb_plus.terrain.erosion import ErosionOptions, erode
from stb_plus.terrain.heights import smoothstep
from stb_plus.terrain.paint import MacroFrame, outside_distance
from stb_plus.terrain.relief import push_pull, sample_grid, splat, surface_samples

CELL_M = 8.0
"""Coarsest cell of the working grid, metres."""
MIN_PX = 64
"""Smallest side of the working grid, cells."""
MAX_PX = 1024
"""Largest side of the working grid, cells (a huge track gets coarser cells)."""
FADE_IN_M = 60.0
"""Distance from the border over which erosion grows from nothing, metres."""
UNTIL_M = 420.0
"""Distance from the border where erosion starts to fade (the rings coarsen), metres."""
FADE_OUT_M = 300.0
"""Distance over which erosion fades out past `UNTIL_M`, metres."""
HALF = 0.5
"""Mask value from which a cell counts as cliff or scree in the report."""
MARGIN_M = 2.0 * CELL_M
"""Extra reach of the grid past the erosion's, metres, so its edge cells never change
(points beyond the grid read the edge cell)."""


@dataclass(frozen=True)
class WorkingGrid:
    """The ground as a square height raster before and after erosion.

    Attributes:
        frame: the plan square the rasters cover, row 0 at v = 0.
        base: (side, side) heights before erosion, metres.
        eroded: (side, side) heights after erosion, metres.
        flow: (side, side) 0..1 how much water ran through each cell.
        mask: (side, side) 0..1 how far each cell was allowed to change.
        cliff: (side, side) 0..1 bare rock: ground too steep to hold soil, faces and
            ledges not buried by debris (the editor's steep ground too, unmoved).
        scree: (side, side) 0..1 debris fallen from the faces.

    """

    frame: MacroFrame
    base: np.ndarray = field(repr=False)
    eroded: np.ndarray = field(repr=False)
    flow: np.ndarray = field(repr=False)
    mask: np.ndarray = field(repr=False)
    cliff: np.ndarray = field(repr=False)
    scree: np.ndarray = field(repr=False)

    @property
    def cell_m(self) -> float:
        """Side of one cell, metres."""
        return float(self.frame.size_m / self.base.shape[0])

    def change_at(self, x: np.ndarray, z: np.ndarray) -> np.ndarray:
        """Height change by erosion at kn5 points (x, z), metres, bilinear."""
        return sample_grid(self.eroded - self.base, self.frame, x, z)

    def summary(self) -> dict[str, float | int]:
        """The grid in the report: its size, cell, the deepest cut and fill, cliffs and scree."""
        change = self.eroded - self.base
        hectares = self.cell_m * self.cell_m / 1e4
        return {
            "side": int(self.base.shape[0]),
            "cellM": round(self.cell_m, 2),
            "deepestCutM": round(float(-change.min()), 2),
            "highestFillM": round(float(change.max()), 2),
            "erodedShare": round(float((np.abs(change) > 0.05).mean()), 3),
            "cliffHa": round(float((self.cliff > HALF).sum()) * hectares, 2),
            "screeHa": round(float((self.scree > HALF).sum()) * hectares, 2),
        }


def work_frame(hull: np.ndarray) -> tuple[MacroFrame, int]:
    """(frame, side) of the working grid round a plan (east, north) `hull`.

    A square holding the hull plus the erosion's reach each way, centred on it.
    """
    reach = UNTIL_M + FADE_OUT_M + MARGIN_M
    low, high = hull.min(axis=0) - reach, hull.max(axis=0) + reach
    size = float(max(high - low))
    centre = (low + high) / 2.0
    side = MIN_PX
    while side < MAX_PX and size / side > CELL_M:
        side *= 2
    # why: kn5 z is minus north, so the frame's z0 is minus the square's north edge.
    return MacroFrame(float(centre[0] - size / 2.0), float(-centre[1] - size / 2.0), size), side


def erosion_mask(frame: MacroFrame, side: int, hull: np.ndarray) -> np.ndarray:
    """(side, side) 0..1 share of erosion allowed at each cell; see the module's notes."""
    x, z = frame.texel_centres(side)
    distance = outside_distance(hull, x, z)
    grow = smoothstep(distance / FADE_IN_M)
    keep = 1.0 - smoothstep((distance - UNTIL_M) / FADE_OUT_M)
    return np.asarray(grow * keep)


def working_grid(
    meshes: list[tuple[np.ndarray, np.ndarray]], hull: np.ndarray, options: ErosionOptions
) -> WorkingGrid:
    """The working grid of the ground made of `meshes`, eroded with `options`.

    `meshes` are (kn5 positions, triangles) of the terrain and the editor's ground;
    `hull` is the border's plan (east, north) convex hull. Raises ValueError when no
    mesh point falls inside the grid.
    """
    frame, side = work_frame(hull)
    cell = frame.size_m / side
    points = np.vstack([surface_samples(p, t, cell / 2.0) for p, t in meshes])
    base = push_pull(*splat(frame, side, points))
    mask = erosion_mask(frame, side, hull)
    result = erode(base, cell, mask, options)
    rock = cliff_faces(result.heights, cell, mask, options)
    return WorkingGrid(frame, base, rock.heights, result.flow, mask, rock.cliff, rock.scree)
