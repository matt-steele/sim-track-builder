"""Library pack textures: a CC0 PNG scan turned into the DDS a library pack ships.

Unlike the Tier 1 asphalt, library scans keep their calibrated colour (no brightness
levelling: the photoreal aim wants real albedo, docs/reference/AC1-SHADER-RECIPES.md),
and may be shrunk to a pack's size limit, because normal maps carry less visible detail
than colour and ship at half the diffuse's size. The mean brightness is reported so a
stage that multiplies a detail over a diffuse can level it to its own needs.
"""

from __future__ import annotations

import numpy as np

from stb_plus.core import encode_dds, read_png

LUMA = np.array([0.2126, 0.7152, 0.0722])
"""Rec. 709 weights for the mean brightness reported with each texture."""
ALPHA_FORMAT = "BC3"
"""Format that keeps the source's alpha; every other format drops it."""
OPAQUE = 255
"""Alpha of a pixel with no alpha in its source."""


def shrink_to(pixels: np.ndarray, max_px: int) -> np.ndarray:
    """`pixels` (h, w, c) uint8 halved by 2x2 box averages until no side exceeds `max_px`.

    Sides must stay even while halving (power-of-two textures always do). Raises
    ValueError for an odd side that would need halving or a `max_px` below 1.
    """
    if max_px < 1:
        raise ValueError(f"max_px must be at least 1, not {max_px}")
    level = pixels
    while max(level.shape[0], level.shape[1]) > max_px:
        # Step 1: average each 2x2 block in floating point, then round back to bytes.
        height, width = level.shape[0], level.shape[1]
        if height % 2 or width % 2:
            raise ValueError(f"cannot halve a {width}x{height} image evenly")
        blocks = level.reshape(height // 2, 2, width // 2, 2, -1).astype(np.float64)
        level = np.rint(blocks.mean(axis=(1, 3))).astype(np.uint8)
    return level


def build_library_texture(
    png: bytes, fmt: str, max_px: int, tint: tuple[float, float, float] | None = None
) -> tuple[bytes, float]:
    """(DDS bytes, mean Rec. 709 brightness 0..255) of a PNG scan, at most `max_px` a side.

    BC3 keeps the source's alpha (opaque where it has none); BC1 drops it. `tint`
    multiplies red, green and blue (a grade, for a scan whose season is wrong, such as
    dry grass for a lush set). Raises FormatError (a ValueError) for a PNG `read_png`
    refuses, ValueError as `shrink_to`.
    """
    # Step 1: decode and give every source RGBA, so grey and RGB read alike.
    pixels = read_png(png)
    if pixels.shape[2] == 1:
        pixels = np.repeat(pixels, 3, axis=2)
    if pixels.shape[2] == 3:
        alpha = np.full((*pixels.shape[:2], 1), OPAQUE, dtype=np.uint8)
        pixels = np.concatenate([pixels, alpha], axis=2)
    if fmt != ALPHA_FORMAT:
        pixels[:, :, 3] = OPAQUE
    if tint is not None:
        graded = pixels[:, :, :3].astype(np.float64) * np.asarray(tint)
        pixels[:, :, :3] = np.clip(np.rint(graded), 0, OPAQUE).astype(np.uint8)
    # Step 2: shrink, measure and encode.
    pixels = shrink_to(pixels, max_px)
    luma = float(np.mean(pixels[:, :, :3].astype(np.float64) @ LUMA))
    return encode_dds(np.ascontiguousarray(pixels), fmt), luma
