"""Recipes that turn a downloaded CC0 photo into the texture a style pack ships.

A pack texture is made from one source PNG by a recipe from its `pack.json` entry:
its DDS format, an optional side to shrink to, an optional mean brightness to level
to, and an optional paint step. Painting keeps only the photo's grain (its grey
levels, scaled to a mean of 1, with the contrast softened if asked) and multiplies
it by colour bands down the rows, repeated a set number of times: red and white
kerb blocks, the dark gaps between stacked tyres, or one flat tint. A chain-link
step adds an alpha channel of diamond wire. All of it is plain numpy, so a CC0
photo of concrete or metal can stand in for a texture nobody publishes.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Any

import numpy as np

LUMA = np.array([0.2126, 0.7152, 0.0722])
"""Rec. 709 weights for the brightness of a colour."""
OPAQUE = 255
"""Alpha of a solid texel."""
GRAIN_FLOOR = 1e-6
"""Mean grey below which a photo has no grain to keep."""
NORMAL_FLOOR = 0.02
"""Length below which a normal-map texel has no direction (mid grey is about 0.007)."""


@dataclass(frozen=True)
class ChainLink:
    """Diamond wire: `cells` diamonds across the texture, wire `wire` of a cell wide."""

    cells: int
    wire: float


@dataclass(frozen=True)
class Paint:
    """Colour bands down the rows, each (share of the repeat, RGB 0..255), and the grain.

    `repeat` is how many times the bands run down the texture; `contrast` scales
    the grain's spread round its mean (1 keeps it, 0 flattens it); `mesh` adds alpha.
    """

    bands: tuple[tuple[float, tuple[int, int, int]], ...]
    repeat: int = 1
    contrast: float = 1.0
    mesh: ChainLink | None = None


@dataclass(frozen=True)
class TextureRecipe:
    """How one pack texture is made: DDS format, shrink, levelling, evening out and paint.

    `normal_map` marks a tangent-space normal map, whose texels are made unit length
    again after shrinking (box averages of unit vectors come out short). `even_px`
    (pixels) evens out light and dark patches wider than about that radius, so a tile
    repeated across a hillside shows no grid of blotches (see `even_out`).
    """

    fmt: str
    mean_luma: float | None = None
    side: int | None = None
    paint: Paint | None = None
    normal_map: bool = False
    even_px: float | None = None


def recipe_from(entry: dict[str, Any]) -> TextureRecipe:
    """The recipe of one `pack.json` texture entry. Raises ValueError for a bad paint step."""
    paint = entry.get("paint")
    return TextureRecipe(
        str(entry["format"]),
        entry.get("meanLuma"),
        entry.get("sidePx"),
        None if paint is None else paint_from(paint),
        bool(entry.get("normalMap", False)),
        entry.get("evenPx"),
    )


def paint_from(spec: dict[str, Any]) -> Paint:
    """A paint step from its manifest form. Raises ValueError if its bands are unusable."""
    # Step 1: the bands must be there, with positive shares and RGB colours.
    bands = tuple((float(share), _rgb(colour)) for share, colour in spec.get("bands", []))
    if not bands or any(share <= 0.0 for share, _ in bands):
        raise ValueError(f"paint needs bands with positive shares, got {spec.get('bands')!r}")
    # Step 2: the optional parts.
    mesh = spec.get("chainLink")
    link = None if mesh is None else ChainLink(int(mesh["cells"]), float(mesh["wire"]))
    return Paint(bands, int(spec.get("repeat", 1)), float(spec.get("contrast", 1.0)), link)


def _rgb(colour: list[int]) -> tuple[int, int, int]:
    """An RGB triple of 0..255 integers. Raises ValueError otherwise."""
    if len(colour) != 3 or any(not 0 <= int(c) <= OPAQUE for c in colour):
        raise ValueError(f"not an RGB colour: {colour!r}")
    return (int(colour[0]), int(colour[1]), int(colour[2]))


def shrink(pixels: np.ndarray, side: int) -> np.ndarray:
    """`pixels` (h, w, c) box-averaged down to (side, side, c).

    Raises ValueError unless the image is square and `side` divides its side.
    """
    height, width, channels = pixels.shape
    if height != width or side <= 0 or height % side:
        raise ValueError(f"cannot shrink {width} x {height} to {side} x {side}")
    factor = height // side
    blocks = pixels.reshape(side, factor, side, factor, channels).astype(np.float64)
    return np.asarray(np.rint(blocks.mean(axis=(1, 3))), dtype=np.uint8)


def renormalise(pixels: np.ndarray) -> np.ndarray:
    """A normal map's RGB (h, w, 3) uint8 with every texel's vector at unit length.

    Each channel maps 0..255 to -1..1; a texel with no direction (shorter than
    `NORMAL_FLOOR`, such as mid grey) becomes straight out (0, 0, 1).
    """
    vectors = pixels[:, :, :3].astype(np.float64) / 127.5 - 1.0
    length = np.linalg.norm(vectors, axis=2, keepdims=True)
    flat = np.array([0.0, 0.0, 1.0])
    unit = np.where(length > NORMAL_FLOOR, vectors / np.maximum(length, NORMAL_FLOOR), flat)
    return np.asarray(np.clip(np.rint((unit + 1.0) * 127.5), 0, OPAQUE), dtype=np.uint8)


def apply_paint(pixels: np.ndarray, paint: Paint) -> np.ndarray:
    """RGB (or RGBA with a chain-link step) uint8: the photo's grain times the bands."""
    # Step 1: the grain, grey levels scaled to a mean of 1, contrast softened.
    grey = pixels[:, :, :3].astype(np.float64) @ LUMA
    mean = float(grey.mean())
    if mean < GRAIN_FLOOR:
        raise ValueError("source is black: no grain to paint")
    grain = 1.0 + paint.contrast * (grey / mean - 1.0)
    # Step 2: each row's colour, times the grain.
    colours = band_rows(len(grey), paint.bands, paint.repeat)
    rgb = np.clip(np.rint(colours[:, None, :] * grain[:, :, None]), 0, OPAQUE).astype(np.uint8)
    rgb = np.asarray(rgb, dtype=np.uint8)
    if paint.mesh is None:
        return rgb
    alpha = chain_link_alpha(grey.shape[1], grey.shape[0], paint.mesh)
    return np.concatenate([rgb, alpha[:, :, None]], axis=2)


def band_rows(
    height: int, bands: tuple[tuple[float, tuple[int, int, int]], ...], repeat: int
) -> np.ndarray:
    """Colour of each row (height, 3): the bands, by share, `repeat` times down the rows."""
    shares = np.array([share for share, _ in bands])
    edges = np.cumsum(shares) / shares.sum()
    # why: a row's centre (y + 0.5) decides its band, so equal halves split evenly.
    phase = ((np.arange(height) + 0.5) * repeat / height) % 1.0
    index = np.minimum(np.searchsorted(edges, phase, side="right"), len(bands) - 1)
    palette = np.array([colour for _, colour in bands], dtype=np.float64)
    return np.asarray(palette[index])


def chain_link_alpha(width: int, height: int, link: ChainLink) -> np.ndarray:
    """Alpha (height, width) uint8: diamond wire opaque, the holes clear; tiles seamlessly.

    The wires run along both diagonals; a texel is wire when its centre lies within
    half a wire's width of one, measured along a row or column in cells.
    """
    y, x = np.mgrid[0:height, 0:width].astype(np.float64) + 0.5
    u = x * link.cells / width
    v = y * link.cells / height
    near = []
    for diagonal in (u + v, u - v):
        offset = np.abs(diagonal - np.rint(diagonal))
        near.append(offset <= link.wire / 2.0)
    return np.where(near[0] | near[1], OPAQUE, 0).astype(np.uint8)


def even_out(pixels: np.ndarray, radius_px: float) -> np.ndarray:
    """RGB uint8 `pixels` with colour and brightness patches wider than `radius_px` evened out.

    Each channel is divided by its neighbourhood's mean (a Gaussian of that radius,
    wrapping round the edges as the tile does) and multiplied by its mean over the
    image, so fine grain stays and broad blotches go.
    Raises ValueError for a radius that is not positive or a black image.
    """
    # Step 1: each channel's neighbourhood mean, a periodic Gaussian blur in Fourier space.
    if radius_px <= 0.0:
        raise ValueError(f"evening radius must be positive, got {radius_px}")
    rgb = pixels[:, :, :3].astype(np.float64)
    mean = rgb.mean(axis=(0, 1))
    if float(mean @ LUMA) < GRAIN_FLOOR:
        raise ValueError("source is black: nothing to even out")
    fy = np.fft.fftfreq(rgb.shape[0])[:, None, None]
    fx = np.fft.fftfreq(rgb.shape[1])[None, :, None]
    kernel = np.exp(-2.0 * (np.pi * radius_px) ** 2 * (fx**2 + fy**2))
    local = np.real(np.fft.ifft2(np.fft.fft2(rgb, axes=(0, 1)) * kernel, axes=(0, 1)))
    # Step 2: scale every channel by its mean over its local mean.
    out = np.clip(np.rint(rgb * mean / np.maximum(local, 1.0)), 0, OPAQUE)
    return np.asarray(out, dtype=np.uint8)
