"""Own-work generated textures for the library's signs: distance boards, marshal board, hoarding.

Drawn in numpy from code, so they ship under the project's licence with no file to
check, and weathered (soft stains, rain streaks, a dirtier lower edge) because clean
signs are the first thing that looks fake (docs/reference/TRACKSIDE.md section 8).
Hoardings carry fictional, wordless graphics only: no real brand or logo
(`stb_plus.library.hoardings`). Marshal boards and hoardings are atlases, one cell
per post number or design, so a placed prop picks its cell by UVs (T-61) and every
board still shares one material.
"""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass

import numpy as np

from stb_plus.core import encode_dds
from stb_plus.library.glyphs import draw_text, text_width
from stb_plus.library.hoardings import DESIGNS, design_panel

PAINT_WHITE = (222, 220, 212)
"""Weathered white sign paint (never pure white)."""
PAINT_BLACK = (24, 24, 26)
"""Sign black."""
MARSHAL_ORANGE = (222, 108, 34)
"""Marshal post board orange."""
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
BOLD_STROKE = 0.21
"""Braking board digit line width: heavy, to read at speed (T-92)."""
BOLD_HEIGHT = 0.56
"""Braking board digit height: with the heavy stroke, about two thirds of the board."""


@dataclass(frozen=True)
class BoardStyle:
    """How a number board is painted: ground and ink colours, border share, digit stroke.

    `border` is the border band as a share of the shorter side (0 for none);
    `digit_height` the digits' height as a share of the board's, when the width allows.
    """

    ground: tuple[int, int, int]
    ink: tuple[int, int, int]
    border: float = BORDER
    stroke: float = DIGIT_STROKE
    digit_height: float = DIGIT_HEIGHT


MARSHAL_STYLE = BoardStyle(MARSHAL_ORANGE, PAINT_WHITE)
"""Marshal post number boards: white digits in a white border on orange."""
DISTANCE_STYLE = BoardStyle(PAINT_WHITE, PAINT_BLACK, 0.0, BOLD_STROKE, BOLD_HEIGHT)
"""Braking boards as real circuits paint them (T-92): heavy black digits on white, no
border; the digits fill most of the board."""


@dataclass(frozen=True)
class GeneratedTexture:
    """A texture the library draws: its size (width, height), DDS format and drawing.

    `grid` is (columns, rows) of equal atlas cells; (1, 1) for a single image.
    """

    size: tuple[int, int]
    format: str
    draw: Callable[[], np.ndarray]
    grid: tuple[int, int] = (1, 1)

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
    size: tuple[int, int], text: str, style: BoardStyle, seed: int = SEED
) -> np.ndarray:
    """A board (h, w, 3) uint8 painted in `style` with centred digits, weathered by `seed`.

    The digits fill the style's `digit_height` of the height, or less so the string
    spans at most `TEXT_SPAN` of the width.
    """
    width, height = size
    ground, ink = (np.array(c, dtype=np.float64) for c in (style.ground, style.ink))
    # Step 1: the ground, with a border band all round when the style has one.
    image = np.empty((height, width, 3))
    image[:] = ground
    if style.border > 0:
        band = max(1, round(style.border * min(width, height)))
        image[:band], image[-band:], image[:, :band], image[:, -band:] = ink, ink, ink, ink
    # Step 2: the digits as anti-aliased strokes, blended over the ground.
    digit = min(style.digit_height * height, TEXT_SPAN * width / text_width(text))
    coverage = draw_text((height, width), text, (width / 2.0, height / 2.0, digit), style.stroke)
    image = image * (1.0 - coverage[:, :, None]) + ink * coverage[:, :, None]
    return weathered(np.rint(image).astype(np.uint8), seed)


def hoarding_panel(size: tuple[int, int], design: int = 0) -> np.ndarray:
    """Hoarding design number `design` (h, w, 3) uint8, weathered with its own seed."""
    image = design_panel(DESIGNS[design], size)
    return weathered(np.rint(image).astype(np.uint8), SEED + design)


def atlas(cells: list[np.ndarray], grid: tuple[int, int]) -> np.ndarray:
    """`cells` (equal (h, w, 3) images) laid out row by row in a `grid` (columns, rows).

    Raises ValueError when the count does not fill the grid exactly.
    """
    columns, rows = grid
    if len(cells) != columns * rows:
        raise ValueError(f"{len(cells)} cells do not fill a {columns} by {rows} atlas")
    lines = [np.concatenate(cells[r * columns : (r + 1) * columns], axis=1) for r in range(rows)]
    return np.ascontiguousarray(np.concatenate(lines, axis=0))


def marshal_boards() -> np.ndarray:
    """Every marshal post number, 1 up, one weathered orange board per atlas cell."""
    columns, rows = MARSHAL_GRID
    boards = [
        number_board(MARSHAL_SIZE, str(n), MARSHAL_STYLE, SEED + n)
        for n in range(1, columns * rows + 1)
    ]
    return atlas(boards, MARSHAL_GRID)


def hoarding_designs() -> np.ndarray:
    """Every hoarding design, one per atlas row."""
    return atlas([hoarding_panel(HOARDING_SIZE, i) for i in range(len(DESIGNS))], HOARDING_GRID)


def contact_shadow() -> np.ndarray:
    """The contact shadow decal texture (h, w, 4) uint8: dark, clear at every edge (T-60).

    Alpha is `SHADOW_OPACITY` in the middle and falls smoothly to 0 at each edge, the
    product of one falloff across and one down, so a decal mapping its margin from an
    edge (UV 0 or 1) to the middle (0.5) gets the same soft edge on every side.
    """
    # Step 1: 0 at each edge to 1 in the middle, smoothstepped.
    t = (np.arange(CONTACT_SHADOW_PX) + 0.5) / CONTACT_SHADOW_PX
    edge = 1.0 - np.abs(2.0 * t - 1.0)
    falloff = edge * edge * (3.0 - 2.0 * edge)
    # Step 2: alpha as the product across and down; colour flat.
    image = np.empty((CONTACT_SHADOW_PX, CONTACT_SHADOW_PX, 4), dtype=np.uint8)
    image[:, :, :3] = SHADOW_COLOUR
    image[:, :, 3] = np.rint(255.0 * SHADOW_OPACITY * np.outer(falloff, falloff))
    return image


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
    return lambda: number_board(DISTANCE_SIZE, str(metres), DISTANCE_STYLE)


DISTANCES_M = (300, 200, 100, 50)
"""Distance boards drawn, metres before the braking point."""


DISTANCE_SIZE = (512, 256)
"""Distance board texture size (the board is 1.8 by 0.8 m, landscape as on real tracks)."""
MARSHAL_SIZE = (256, 128)
"""Marshal board cell size (the board is 1.2 by 0.6 m)."""
MARSHAL_GRID = (4, 8)
"""Marshal board atlas cells (columns, rows): post numbers 1 to 32."""
HOARDING_SIZE = (1024, 256)
"""Hoarding cell size (stretched over 6 by 1 m)."""
HOARDING_GRID = (1, len(DESIGNS))
"""Hoarding atlas cells: one design per row."""
CONTACT_SHADOW_PX = 64
"""Side of the contact shadow texture: a soft falloff needs few texels."""
SHADOW_COLOUR = (16, 15, 14)
"""Colour of contact shadows: near black, so the alpha sets the darkening."""
SHADOW_OPACITY = 0.6
"""Most a contact shadow darkens the ground (alpha in its middle)."""
GENERATED: dict[str, GeneratedTexture] = {
    **{f"distance_{m}": GeneratedTexture(DISTANCE_SIZE, "BC1", _distance(m)) for m in DISTANCES_M},
    "marshal_post": GeneratedTexture(
        (MARSHAL_SIZE[0] * MARSHAL_GRID[0], MARSHAL_SIZE[1] * MARSHAL_GRID[1]),
        "BC1",
        marshal_boards,
        MARSHAL_GRID,
    ),
    "hoarding": GeneratedTexture(
        (HOARDING_SIZE[0], HOARDING_SIZE[1] * HOARDING_GRID[1]),
        "BC1",
        hoarding_designs,
        HOARDING_GRID,
    ),
    "contact_shadow": GeneratedTexture(
        (CONTACT_SHADOW_PX, CONTACT_SHADOW_PX), "BC3", contact_shadow
    ),
}
"""Every generated texture by name, as catalogue samplers name them (`{"generated": name}`)."""
