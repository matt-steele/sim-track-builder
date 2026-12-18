"""The small relief of bare rock and scree: what a cliff face shows close up.

The working grid steps a cliff into faces and ledges a bed (about 15 m) at a time
(`cliffs`). Real faces are broken much finer, and that detail is what the baked
relief carries (`normal_bake`): the terrain's triangles could never hold it. On the
refined grid, where the rock is bare:

- thin beds: the face steps again every `THIN_BED_M` or so, a narrow ledge under a
  short riser, wandering up and down so the steps never run as even contours;
- fissures: vertical cracks a few metres apart. Noise that changes quickly along the
  face (across its fall line) and slowly up it is ridged into grooves;
- blocks: creased noise that breaks the face into jutting blocks and the nooks
  between them.

Where debris lies, the ground is rubble instead: low, lumpy noise. Every part is
zero where the rock is covered and the scree absent, so soil keeps its own relief.
"""

from __future__ import annotations

import numpy as np

from stb_plus.terrain.noise import fbm, point_noise
from stb_plus.terrain.relief import box_mean

THIN_BED_M = 3.0
"""Height of one thin bed on a face, metres."""
THIN_WARP_M = 1.2
"""How far the thin beds wander up and down along the face, metres."""
THIN_WARP_WAVELENGTHS_M = (24.0, 9.0)
"""Sizes of the thin beds' wanders, metres."""
THIN_BED_POWER = 3.0
"""Power of a thin bed's curve: higher gives a wider ledge under a sheerer riser."""
FISSURE_M = 0.9
"""Depth of a fissure, metres."""
FISSURE_SPACING_M = 4.5
"""Size of the noise the fissures are ridged from, along the face, metres."""
FISSURE_RISE = 6.0
"""How many times slower the fissures' noise changes up the face than along it."""
FISSURE_SHARPNESS = 6.0
"""Power that narrows each ridge of the noise into a groove."""
BLOCK_M = 0.7
"""Height of the blocks and nooks, metres."""
BLOCK_WAVELENGTHS_M = (7.0, 3.2)
"""Sizes of the blocks, metres."""
RUBBLE_M = 0.3
"""Height of the lumps in the scree, metres."""
RUBBLE_WAVELENGTHS_M = (3.0, 1.6)
"""Sizes of the lumps in the scree, metres."""
SEED = 6300
"""Seed offset of the rock's small relief, apart from the other noise."""


def thin_beds(heights: np.ndarray) -> np.ndarray:
    """Height change, metres, that steps `heights` into thin beds; zero on average."""
    within = np.mod(heights, THIN_BED_M) / THIN_BED_M
    mean_drop = 0.5 - 1.0 / (THIN_BED_POWER + 1.0)
    return np.asarray(THIN_BED_M * (within**THIN_BED_POWER - within + mean_drop))


def fissures(heights: np.ndarray, axes: tuple[np.ndarray, np.ndarray], seed: int) -> np.ndarray:
    """Height change, metres (zero or below), of vertical cracks across a face.

    `axes` are the kn5 x of each column and z of each row. The noise is read along
    each cell's contour (across the fall line) and up the face by height.
    """
    texel = float(axes[0][1] - axes[0][0])
    rise_z, rise_x = np.gradient(box_mean(heights, 2), texel)
    length = np.maximum(np.hypot(rise_x, rise_z), 1e-9)
    x, z = np.meshgrid(*axes)
    along = (x * -rise_z + z * rise_x) / length
    noise = point_noise(along, heights / FISSURE_RISE, FISSURE_SPACING_M, seed)
    return np.asarray(-FISSURE_M * (1.0 - np.abs(noise)) ** FISSURE_SHARPNESS)


def rock_detail(
    heights: np.ndarray, rock: np.ndarray, axes: tuple[np.ndarray, np.ndarray], seed: int = 0
) -> np.ndarray:
    """Height change, metres, of the small relief of bare rock and scree on a fine grid.

    `heights` are the fine grid's (rows, cols), `rock` its (2, rows, cols) 0..1 cliff
    and scree, `axes` the kn5 x of each column and z of each row.
    """
    cliff, scree = rock
    blocks = BLOCK_M * (0.5 - np.abs(fbm(*axes, BLOCK_WAVELENGTHS_M, seed + SEED)) * 2.0)
    wander = THIN_WARP_M * fbm(*axes, THIN_WARP_WAVELENGTHS_M, seed + SEED + 3)
    face = thin_beds(heights + wander) + fissures(heights, axes, seed + SEED + 1) + blocks
    rubble = RUBBLE_M * fbm(*axes, RUBBLE_WAVELENGTHS_M, seed + SEED + 2)
    return np.asarray(cliff * face + scree * rubble)
