"""Painted bands on paved run-off: the coloured strip right behind the kerbs (T-64).

Modern circuits paint the asphalt run-off behind their kerbs green, or in blue and
red abrasive bands (TRACKSIDE.md, section 3: Paul Ricard, and the green strips of
the newer GP tracks). The paint goes into the paved run-off's macro texture, not
into new geometry: the macro is already the diffuse that the asphalt scan
multiplies, just as the library's `runoff_paint_*` recipes multiply their flat paint
colour by an asphalt grain. So the band costs no mesh, material or draw call, and
the physics stays as it is.

Which run-off is behind a kerb is read from the kerbs themselves: a texel is painted
when it lies within the band's width of the nearest point on a KERB physics mesh's
outline (`kerb_outline`). Paint keeps the ground's patchy brightness, dust and edge
wear, wears back to the asphalt in patches, and the rubber streaks cross it.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.library import LibraryMaterial
from stb_plus.runoff.field import TrackEdges
from stb_plus.runoff.noise import fbm
from stb_plus.runoff.style import PaintBand

MAX_BYTE = 255
"""Largest 8-bit channel value (factor 1)."""
PAINT_SAMPLER = "txDiffuse"
"""The recipe sampler whose flat colour is the paint."""
WEAR_OCTAVES = 3
"""Octaves of the wear patch noise."""
WEAR_START = 0.15
"""Noise value (about -1 to 1) above which the paint starts to wear."""
WEAR_SPAN = 0.5
"""Noise range over which the wear grows from none to `wear`."""
WEAR_SEED = 60
"""Seed offset of the wear noise, added to the surface's own seed."""
OUTLINE_STEP_M = 0.25
"""Spacing of the points laid along each kerb triangle's edges: the band's edge error
is at most half of it."""


@dataclass(frozen=True)
class Paint:
    """What a band is painted from: its style, each stripe's colour and the kerbs' outline."""

    band: PaintBand
    colours: tuple[tuple[float, float, float], ...]
    kerbs: TrackEdges


@dataclass(frozen=True)
class BandSite:
    """Where bands go and which: the kerbs' outline and the track's band (None: the style's own)."""

    kerbs: TrackEdges
    band: PaintBand | None = None


def paint_colour(material: LibraryMaterial) -> tuple[float, float, float]:
    """The paint colour factors (0 to 1) of a `runoff_paint_*` recipe: its flat diffuse.

    Raises ValueError when the recipe's diffuse is not a flat colour.
    """
    flat = material.samplers[PAINT_SAMPLER].flat
    if flat is None:
        raise ValueError(f"{material.id}: {PAINT_SAMPLER} is not a flat paint colour")
    red, green, blue = (value / MAX_BYTE for value in flat[:3])
    return red, green, blue


def kerb_outline(triangles: np.ndarray, step_m: float = OUTLINE_STEP_M) -> TrackEdges:
    """Plan points every `step_m` or closer along every edge of kerb `triangles` (n, 3, 3).

    Every outline edge is a triangle edge, so the nearest of these points is the
    kerb's nearest edge to within half a step. `s` is unused by the band and left 0.
    """
    if not len(triangles):
        return TrackEdges(np.zeros((0, 2)), np.zeros(0))
    # Step 1: each edge of each triangle, in plan.
    starts = triangles[:, :, [0, 2]].reshape(-1, 2)
    ends = triangles[:, [1, 2, 0]][:, :, [0, 2]].reshape(-1, 2)
    steps = np.maximum(1, np.ceil(np.linalg.norm(ends - starts, axis=1) / step_m)).astype(int)
    # Step 2: points along each edge, then one per half-step cell (shared edges repeat).
    counts = steps + 1
    edge = np.repeat(np.arange(len(starts)), counts)
    index = np.arange(len(edge)) - np.repeat(np.cumsum(counts) - counts, counts)
    t = index / np.repeat(steps, counts)
    points = starts[edge] + (ends[edge] - starts[edge]) * t[:, None]
    _, first = np.unique(np.round(points / (step_m / 2.0)), axis=0, return_index=True)
    kept = points[np.sort(first)]
    return TrackEdges(kept, np.zeros(len(kept)))


def band_cover(
    band: PaintBand, distance: np.ndarray, world: tuple[np.ndarray, np.ndarray], seed: int
) -> np.ndarray:
    """Share of paint (0 to 1) at world points (x, z) `distance` from the nearest kerb.

    Full inside the band, fading over `edge_m` at its border, less where it has worn.
    """
    # Step 1: the band's soft border, centred on its width.
    t = np.clip((distance - band.width_m) / band.edge_m + 0.5, 0.0, 1.0)
    inside = 1.0 - t * t * (3.0 - 2.0 * t)
    # Step 2: patches where the paint has worn back toward the asphalt.
    x, z = world
    noise = fbm(x / band.wear_m, z / band.wear_m, seed + WEAR_SEED, WEAR_OCTAVES)
    worn = band.wear * np.clip((noise - WEAR_START) / WEAR_SPAN, 0.0, 1.0)
    return np.asarray(inside * (1.0 - worn))


def stripe_colour(paint: Paint, distance: np.ndarray) -> np.ndarray:
    """Paint colour factors (..., 3) at points `distance` from the nearest kerb.

    Each stripe's colour holds across its width; at each seam the next colour takes
    over with the same soft step as the band's border (`edge_m`).
    """
    colours = np.asarray(paint.colours, dtype=np.float64)
    out = np.broadcast_to(colours[0], (*distance.shape, 3)).copy()
    seam = 0.0
    for stripe, colour in zip(paint.band.stripes[:-1], colours[1:], strict=True):
        seam += stripe.width_m
        t = np.clip((distance - seam) / paint.band.edge_m + 0.5, 0.0, 1.0)
        out += (colour - out) * (t * t * (3.0 - 2.0 * t))[..., None]
    return out


def painted(rgb: np.ndarray, cover: np.ndarray, colour: np.ndarray, level: float) -> np.ndarray:
    """Ground colour factors `rgb` (..., 3) with paint `colour` (..., 3) laid over by `cover`.

    The paint takes the ground's variation, edge wear and dust relative to its mean
    `level`, so a painted band is as patchy and dusty as the asphalt round it.
    """
    paint = colour * (rgb / level)
    return np.asarray(rgb + (paint - rgb) * cover[..., None])
