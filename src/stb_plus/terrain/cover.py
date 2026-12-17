"""Land cover on the terrain: each place's open-data class and the ground layer it draws.

Classes are ESA WorldCover codes from the ingest artefact. The terrain material has
four layers (the mask's red, green, blue and alpha); red is the region's near layer
(named "editor": it draws on and round the editor's ground), and the others are the
land-cover layers below.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.ingest import TerrainArtefact
from stb_plus.terrain.field import GridField

UNKNOWN = 0
"""Class code where there is no land-cover data (WorldCover's no-data code)."""
LAYERS = ("editor", "grass", "scrub", "bare")
"""Ground layers in mask channel order (red, green, blue, alpha)."""
LAYER_OF_CLASS = {
    10: "scrub",  # tree cover: the floor under the trees (the trees are scatter's)
    20: "scrub",  # shrubland
    30: "grass",  # grassland
    40: "grass",  # cropland
    50: "bare",  # built-up: hard, pale ground until a built-up layer exists
    60: "bare",  # bare or sparse vegetation
    70: "bare",  # snow and ice: no snow layer yet
    80: "bare",  # permanent water: no water surface yet (a follow-up)
    90: "grass",  # herbaceous wetland
    95: "scrub",  # mangroves
    100: "bare",  # moss and lichen
}
"""Layer drawn for each WorldCover class (docs/DECISIONS.md)."""
DEFAULT_LAYER = "bare"
"""Layer for an unknown class or a place with no land-cover data."""


@dataclass(frozen=True)
class LandCoverMap:
    """Land-cover classes over the plan, from the ingest artefact; empty without one.

    Attributes:
        classes: the class grid, or None when no artefact was given.
        unknown_layer: the layer drawn where there is no data (the region's own:
            grass where the land is green, bare in a desert).

    """

    classes: GridField | None = None
    unknown_layer: str = DEFAULT_LAYER

    @classmethod
    def from_artefact(cls, artefact: TerrainArtefact | None) -> LandCoverMap:
        """The map of `artefact`'s classes; an empty map for None."""
        if artefact is None:
            return cls()
        grid = artefact.grid
        return cls(GridField(grid.origin_m, grid.spacing_m, artefact.land_cover))

    def classes_at(self, x: np.ndarray, z: np.ndarray) -> np.ndarray:
        """uint8 class codes at kn5 points (x, z), from the nearest node; UNKNOWN without data.

        Points outside the artefact's grid take the nearest edge node's class.
        """
        if self.classes is None:
            return np.full(np.shape(x), UNKNOWN, dtype=np.uint8)
        return np.asarray(self.classes.nearest(x, z), dtype=np.uint8)


def layer_index(classes: np.ndarray, unknown: str = DEFAULT_LAYER) -> np.ndarray:
    """Mask channel (index into LAYERS) of each class code; never the editor's channel.

    `unknown` is the layer of the no-data code (a region's own: grass where the land
    is green, bare in a desert). Raises ValueError when it is not a land layer.
    """
    if unknown not in LAYERS[1:]:
        raise ValueError(f"unknown-class layer must be one of {LAYERS[1:]}, got {unknown!r}")
    table = np.full(256, LAYERS.index(DEFAULT_LAYER), dtype=np.int64)
    for code, layer in LAYER_OF_CLASS.items():
        table[code] = LAYERS.index(layer)
    table[UNKNOWN] = LAYERS.index(unknown)
    return np.asarray(table[np.asarray(classes, dtype=np.uint8)])
