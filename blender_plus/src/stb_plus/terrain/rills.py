"""Erosion rills: the fine grooves rain cuts straight down every bare hillside.

From the driver's seat a smooth hill reads as a sand dune because nothing on its
face shows which way is down. Real slopes, desert ones most of all, are combed by
rills and small gullies a few metres apart running down the fall line, dark in
their grooves. They are painted into the macro colour here, as thin dark lines
stretched along each texel's downslope direction and faded in with the slope, so
flats stay plain and steep faces carry them most.

Noise cannot simply be laid in coordinates turned to each texel's own downslope
direction: where that direction changes, the turned coordinates swirl. Instead the
grooves are drawn in a few fixed orientations, each one field over the whole plan,
and each texel blends the orientations nearest its fall line.
"""

from __future__ import annotations

import numpy as np

from stb_plus.terrain.heights import smoothstep
from stb_plus.terrain.landform import Landform
from stb_plus.terrain.noise import point_noise
from stb_plus.terrain.paint import MacroFrame

ORIENTATIONS = 4
"""Fixed groove orientations over half a turn (grooves have no front or back)."""
BLEND_POWER = 8
"""Power on each orientation's alignment weight: higher keeps one orientation per texel
(no cross-hatching where two blend)."""
ACROSS_WAVELENGTHS_M = (24.0, 10.0)
"""Spacing of the grooves across the slope, coarsest first, metres (at least four macro
texels, or they alias into hair)."""
STRETCH = 5.0
"""How many times longer each groove runs down the slope than its spacing across."""
GROOVE_SHARPNESS = 1.5
"""Power on how near the noise is to zero: higher makes grooves narrower. At 1.5 they are
broad furrows (about half the ground reads as groove), which is what still shows from
the driver's seat; thin lines (4) vanished into the detail texture."""
FINE_SHARE = 0.4
"""Share of the groove depth in the finer spacing."""
SLOPE_FROM = 0.08
"""Slope (rise over run) at which rills start to show."""
SLOPE_SPAN = 0.4
"""Slope range over which rills grow to full depth."""
RILL_SEED = 6000
"""Seed offset of the rills, apart from the other noise."""


def grooves(along: np.ndarray, across: np.ndarray, seed: int) -> np.ndarray:
    """0..1 groove depth at points in one orientation's (along, across) metres."""
    out = np.zeros(np.shape(along))
    for octave, wavelength in enumerate(ACROSS_WAVELENGTHS_M):
        n = point_noise(across, along / STRETCH, wavelength, seed + octave)
        share = FINE_SHARE if octave else 1.0 - FINE_SHARE
        out += share * (1.0 - np.abs(n)) ** GROOVE_SHARPNESS
    return out


def rills(landform: Landform, frame: MacroFrame, side: int, seed: int = 0) -> np.ndarray:
    """(side, side) 0..1 rill depth over `frame`: grooves down the fall line, faded by slope."""
    x, z = frame.texel_centres(side)
    rise_x, rise_z = landform.at("rise_x", x, z), landform.at("rise_z", x, z)
    slope = np.hypot(rise_x, rise_z)
    fall = np.arctan2(rise_z, rise_x)
    total, weights = np.zeros((side, side)), np.zeros((side, side))
    for k in range(ORIENTATIONS):
        # Step 1: this orientation's weight, highest where it lies along the fall line.
        angle = np.pi * k / ORIENTATIONS
        weight = np.maximum(np.cos(2.0 * (fall - angle)), 0.0) ** BLEND_POWER
        # Step 2: its grooves, laid in plan coordinates turned to it.
        along = x * np.cos(angle) + z * np.sin(angle)
        across = -x * np.sin(angle) + z * np.cos(angle)
        total += weight * grooves(along, across, seed + RILL_SEED + 10 * k)
        weights += weight
    depth = total / np.maximum(weights, 1e-9)
    return np.asarray(depth * smoothstep((slope - SLOPE_FROM) / SLOPE_SPAN))
