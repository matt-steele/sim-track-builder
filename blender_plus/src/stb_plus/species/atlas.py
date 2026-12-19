"""The impostor atlas layout: which view each cell holds, and the camera that draws it.

An impostor is one camera-facing quad that shows a baked picture of the plant from
the direction the viewer is in. The pictures sit in a square grid of cells; cell
`(column, row)` holds the view from the direction that the hemi-octahedral map
sends the cell's centre to (Cigolle et al., "A Survey of Efficient Representations
for Independent Unit Vectors"). The map is the same one a runtime applies to a
view direction to find the cell, so the layout needs no per-view table.

Directions are unit vectors in glTF and Godot's frame (metres, y up), pointing from
the plant to the camera. Only the upper hemisphere is baked: nothing in a race is
seen from below ground.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

DEFAULT_GRID = 8
"""Cells per side of an atlas: 8 x 8 = 64 views, about 11 degrees between neighbours."""
DEFAULT_CELL_PX = 128
"""Pixels per side of a cell."""
MIN_GRID = 2
"""The smallest grid with views to blend between."""
POLE_TOLERANCE = 1e-6
"""A direction this close to straight up has no horizontal, so any right axis serves."""
UP = np.array([0.0, 1.0, 0.0])
"""World up."""
FALLBACK_RIGHT = np.array([1.0, 0.0, 0.0])
"""The camera's right axis when looking straight down."""


@dataclass(frozen=True)
class AtlasSpec:
    """The size of an impostor atlas.

    Attributes:
        grid: cells per side.
        cell_px: pixels per side of one cell.

    """

    grid: int = DEFAULT_GRID
    cell_px: int = DEFAULT_CELL_PX

    def __post_init__(self) -> None:
        """Refuses a grid or cell too small to hold views."""
        if self.grid < MIN_GRID or self.cell_px < 1:
            raise ValueError(f"atlas needs grid >= {MIN_GRID} and cell_px >= 1, got {self}")

    @property
    def side_px(self) -> int:
        """Pixels per side of the whole atlas."""
        return self.grid * self.cell_px

    @property
    def cells(self) -> int:
        """Views in the atlas."""
        return self.grid * self.grid


def octahedral_direction(u: float, v: float) -> np.ndarray:
    """The unit direction (y up) that the hemi-octahedral map puts at (u, v) in [0, 1]^2."""
    # Step 1: the square, centred, then turned 45 degrees onto the hemisphere's diamond.
    px, pz = 2.0 * u - 1.0, 2.0 * v - 1.0
    x, z = (px + pz) / 2.0, (px - pz) / 2.0
    # Step 2: height is what is left of the diamond; normalise onto the sphere.
    vector = np.array([x, 1.0 - abs(x) - abs(z), z])
    unit: np.ndarray = vector / np.linalg.norm(vector)
    return unit


def cell_direction(spec: AtlasSpec, column: int, row: int) -> np.ndarray:
    """The direction from the plant to the camera for the cell at (column, row)."""
    if not (0 <= column < spec.grid and 0 <= row < spec.grid):
        raise ValueError(f"cell ({column}, {row}) is outside a {spec.grid} x {spec.grid} atlas")
    return octahedral_direction((column + 0.5) / spec.grid, (row + 0.5) / spec.grid)


def view_axes(direction: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    """(right, up) unit axes of a camera at `direction` looking at the plant.

    Up is the world's up as far as the view allows, so a plant stands upright in
    every cell except the one straight above, where right is the world x axis.
    """
    right = np.cross(UP, direction)
    if np.linalg.norm(right) < POLE_TOLERANCE:
        right = FALLBACK_RIGHT
    right = right / np.linalg.norm(right)
    return right, np.cross(direction, right)
