"""Own-work generated textures for the library's signs: distance boards, marshal board, hoarding.

Drawn in numpy from code, so they ship under the project's licence with no file to
check, and weathered (soft stains, rain streaks, a dirtier lower edge) because clean
signs are the first thing that looks fake (docs/reference/TRACKSIDE.md section 8).
Hoardings carry fictional, wordless graphics only: no real brand or logo.
"""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass

import numpy as np

from stb_plus.core import encode_dds
from stb_plus.library.glyphs import draw_text, text_width

PAINT_WHITE = (222, 220, 212)
"""Weathered white sign paint (never pure white)."""
PAINT_BLACK = (24, 24, 26)
"""Sign black."""
MARSHAL_ORANGE = (222, 108, 34)
"""Marshal post board orange."""
HOARDING_COLOURS = ((24, 52, 104), (238, 236, 228), (236, 182, 36))
"""Fictional sponsor palette: deep blue ground, white band, yellow blocks."""
SEED = 7
"""Seed of the weathering noise, so every build draws the same pixels."""
STAIN_CELLS = 8
"""Cells across the low-frequency stain noise."""
STAIN_DEPTH = 0.12
"""Darkest a stain gets (share of brightness lost)."""
STREAK_DEPTH = 0.05
"""Darkest a rain streak gets."""
FOOT_DIRT = 0.18
"""Extra darkening at the bottom edge, fading out a third of the way up."""
BORDER = 0.06
"""Border width as a share of the shorter side."""
DIGIT_HEIGHT = 0.66
"""Digit height as a share of the board's height, when the width allows."""
TEXT_SPAN = 0.8
"""Widest a string of digits may be, as a share of the board's width."""
DIGIT_STROKE = 0.17
"""Digit line width as a share of the digit height."""


@dataclass(frozen=True)
class GeneratedTexture:
    """A texture the library draws: its size (width, height), DDS format and drawing."""

    size: tuple[int, int]
    format: str
    draw: Callable[[], np.ndarray]

    def build(self) -> bytes:
        """The DDS bytes of the drawing."""
        return encode_dds(np.ascontiguousarray(self.draw()), self.format)


def weathered(image: np.ndarray, seed: int = SEED) -> np.ndarray:
    """`image` (h, w, 3) uint8 darkened by soft stains, rain streaks and foot dirt."""
    height, width = image.shape[:2]
    rng = np.random.default_rng(seed)
    # Step 1: low-frequency stains: a coarse random grid blown up with smooth steps.
    coarse = rng.random((STAIN_CELLS + 1, STAIN_CELLS + 1))
    ys, xs = np.linspace(0, STAIN_CELLS, height), np.linspace(0, STAIN_CELLS, width)
    stains = _bilinear(coarse, ys, xs)
    # Step 2: vertical streaks (one random value per column, softened) and a dirty foot.
    kernel = np.full(5, 0.2)
    streaks = np.convolve(rng.random(size=int(width)), kernel, mode="same")[None, :]
    foot = np.clip(1.0 - np.linspace(0.0, 3.0, height)[::-1], 0.0, 1.0)[:, None]
    shade = 1.0 - STAIN_DEPTH * stains - STREAK_DEPTH * streaks * np.linspace(0, 1, height)[:, None]
    shade -= FOOT_DIRT * foot
    return np.asarray(np.clip(image * shade[:, :, None], 0, 255).astype(np.uint8))


def number_board(
    size: tuple[int, int], text: str, colours: tuple[tuple[int, int, int], ...]
) -> np.ndarray:
    """A board (h, w, 3) uint8 with a border and centred digits.

    `colours` is (ground, border and digits). The digits fill `DIGIT_HEIGHT` of the
    height, or less so the string spans at most `TEXT_SPAN` of the width.
    """
    width, height = size
    ground, ink = (np.array(c, dtype=np.float64) for c in colours)
    # Step 1: the ground with a border band all round.
    image = np.empty((height, width, 3))
    image[:] = ground
    band = max(1, round(BORDER * min(width, height)))
    image[:band], image[-band:], image[:, :band], image[:, -band:] = ink, ink, ink, ink
    # Step 2: the digits as anti-aliased strokes, blended over the ground.
    digit = min(DIGIT_HEIGHT * height, TEXT_SPAN * width / text_width(text))
    coverage = draw_text((height, width), text, (width / 2.0, height / 2.0, digit), DIGIT_STROKE)
    image = image * (1.0 - coverage[:, :, None]) + ink * coverage[:, :, None]
    return weathered(np.rint(image).astype(np.uint8))


def hoarding_panel(size: tuple[int, int]) -> np.ndarray:
    """A fictional, wordless sponsor panel (h, w, 3) uint8: blue, a white band, blocks."""
    width, height = size
    blue, white, yellow = (np.array(c, dtype=np.float64) for c in HOARDING_COLOURS)
    rows, cols = np.mgrid[0:height, 0:width] + 0.5
    image = np.empty((height, width, 3))
    image[:] = blue
    # Step 1: a band slanting up to the right across the left third, anti-aliased.
    slant = cols - 0.25 * width + (rows - height / 2.0) * 0.6
    band = np.clip(0.06 * width - np.abs(slant) + 0.5, 0.0, 1.0)[:, :, None]
    image = image * (1 - band) + white * band
    # Step 2: three blocks of falling height on the right, like a wordless mark.
    for index, (left, top) in enumerate(((0.52, 0.3), (0.64, 0.4), (0.76, 0.5))):
        inside = (cols > left * width) & (cols < (left + 0.09) * width)
        inside &= (rows > top * height) & (rows < 0.8 * height)
        image[inside] = yellow if index != 1 else white
    return weathered(np.rint(image).astype(np.uint8))


def _bilinear(grid: np.ndarray, ys: np.ndarray, xs: np.ndarray) -> np.ndarray:
    """`grid` sampled at fractional rows `ys` and columns `xs`, smoothstepped between cells."""
    y0 = np.minimum(ys.astype(int), grid.shape[0] - 2)
    x0 = np.minimum(xs.astype(int), grid.shape[1] - 2)
    ty, tx = ys - y0, xs - x0
    ty, tx = ty * ty * (3 - 2 * ty), tx * tx * (3 - 2 * tx)
    top = grid[y0][:, x0] * (1 - tx) + grid[y0][:, x0 + 1] * tx
    bottom = grid[y0 + 1][:, x0] * (1 - tx) + grid[y0 + 1][:, x0 + 1] * tx
    return np.asarray(top * (1 - ty[:, None]) + bottom * ty[:, None])


def _distance(metres: int) -> Callable[[], np.ndarray]:
    """The drawing of the distance board for `metres`."""
    return lambda: number_board(DISTANCE_SIZE, str(metres), (PAINT_WHITE, PAINT_BLACK))


DISTANCES_M = (300, 200, 100, 50)
"""Distance boards drawn, metres before the braking point."""


DISTANCE_SIZE = (256, 256)
"""Distance board texture size (the board is 1.0 by 0.9 m)."""
MARSHAL_SIZE = (256, 128)
"""Marshal board texture size (the board is 1.2 by 0.6 m)."""
HOARDING_SIZE = (1024, 256)
"""Hoarding texture size (stretched over 6 by 1 m)."""
GENERATED: dict[str, GeneratedTexture] = {
    **{f"distance_{m}": GeneratedTexture(DISTANCE_SIZE, "BC1", _distance(m)) for m in DISTANCES_M},
    "marshal_post": GeneratedTexture(
        MARSHAL_SIZE, "BC1", lambda: number_board(MARSHAL_SIZE, "7", (MARSHAL_ORANGE, PAINT_WHITE))
    ),
    "hoarding": GeneratedTexture(HOARDING_SIZE, "BC1", lambda: hoarding_panel(HOARDING_SIZE)),
}
"""Every generated texture by name, as catalogue samplers name them (`{"generated": name}`)."""
