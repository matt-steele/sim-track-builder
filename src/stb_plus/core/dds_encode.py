"""A BC1 and BC3 (DXT1, DXT5) DDS encoder with a full mip chain, in numpy only.

KN5-GAPS item 6: this project writes its own textures (the Tier 1 pack, the baked
AO atlas), and AC1 reads DDS. numpy ships inside Blender, so the encoder runs there
and in plain Python alike, with no new dependency.

Each 4 x 4 block's colour endpoints lie on the block's principal axis (the
direction its colours spread most), clipped to the block's extent along it; every
texel then takes the nearest of the four palette entries. Alpha (BC3 only) uses the
block's minimum and maximum with the eight-level palette. That is the classic
"range fit": a little below the best search-based encoders, but quick, fully
vectorised and deterministic. Mip levels are 2 x 2 box averages of the stored values;
for alpha-tested textures (foliage cards) each level's alpha can be rescaled so the
share of texels passing the alpha test stays that of the top level, otherwise cards
thin out and vanish with distance as averaging pulls alpha under the threshold.
"""

from __future__ import annotations

import numpy as np

from stb_plus.core.dds import (
    BLOCK,
    FOURCC,
    alpha_palette,
    colour_palette,
    header,
    mip_sizes,
)

AXIS_ITERATIONS = 8
"""Power-iteration steps for each block's principal colour axis."""
SPREAD_FLOOR = 1e-9
"""Squared spread below which a block counts as one flat colour."""
RGB565_LEVELS = np.array([31.0, 63.0, 31.0])
"""Largest value of each RGB565 channel."""
BATCH_BLOCKS = 8192
"""Blocks encoded per numpy pass, which bounds the temporary arrays (about 10 MB)."""


def encode_dds(
    image: np.ndarray, fmt: str = "BC1", alpha_ref: float | None = None, drop_levels: int = 0
) -> bytes:
    """A DDS file (BC1 or BC3, with every mip level) of `image`.

    `image` is uint8 (height, width, 3 or 4), top row first, with both sides powers
    of two (AC and older GPUs expect that of mipmapped block textures). BC1 drops
    alpha; BC3 keeps it (a missing alpha channel counts as 255). `alpha_ref` (0..1),
    the material's alpha-test threshold, keeps each level's alpha coverage that of the
    top level (`keep_coverage`). `drop_levels` leaves out that many top levels: the
    file is a quarter the size per level dropped, and its levels are exactly the
    remaining levels of the full file (T-71). Raises ValueError for another format,
    shape or size, or when `drop_levels` is negative or leaves no level.
    """
    # Step 1: check the input and make it RGBA.
    if fmt not in FOURCC:
        raise ValueError(f"unknown DDS format {fmt!r}; use one of {sorted(FOURCC)}")
    rgba = _as_rgba(image)
    height, width = rgba.shape[:2]
    # Step 2: every level, top first, encoded block by block.
    sizes = mip_sizes(width, height)
    if not 0 <= drop_levels < len(sizes):
        raise ValueError(f"cannot drop {drop_levels} of {len(sizes)} levels")
    body, level = [], rgba.astype(np.float64)
    coverage = None if alpha_ref is None else float(np.mean(level[:, :, 3] > alpha_ref * 255.0))
    for index, (w, h) in enumerate(sizes):
        if index:
            level = downsample(level, w, h)
        if index and coverage is not None and alpha_ref is not None:
            level = keep_coverage(level, coverage, alpha_ref)
        if index >= drop_levels:
            body.append(encode_level(np.rint(level).astype(np.uint8), fmt))
    top_width, top_height = sizes[drop_levels]
    return header(top_width, top_height, len(sizes) - drop_levels, FOURCC[fmt]) + b"".join(body)


def _as_rgba(image: np.ndarray) -> np.ndarray:
    """`image` as uint8 RGBA (alpha 255 when it has none), after checking its shape."""
    if image.dtype != np.uint8 or image.ndim != 3 or image.shape[2] not in (3, 4):
        raise ValueError(f"need uint8 (height, width, 3 or 4), got {image.dtype} {image.shape}")
    height, width = image.shape[:2]
    for side in (height, width):
        if side < 1 or side & (side - 1):
            raise ValueError(f"texture sides must be powers of two, got {width} x {height}")
    if image.shape[2] == 4:
        return image
    alpha = np.full((height, width, 1), 255, dtype=np.uint8)
    return np.concatenate([image, alpha], axis=2)


def downsample(level: np.ndarray, width: int, height: int) -> np.ndarray:
    """The next mip level (height, width, 4): 2 x 2 box averages, one side may stay 1."""
    h_step = level.shape[0] // height
    w_step = level.shape[1] // width
    blocks = level.reshape(height, h_step, width, w_step, level.shape[2])
    return np.asarray(blocks.mean(axis=(1, 3)))


def keep_coverage(level: np.ndarray, coverage: float, alpha_ref: float) -> np.ndarray:
    """`level` (h, w, 4) with alpha scaled so about `coverage` of texels pass `alpha_ref`.

    The texel at the (1 - coverage) quantile of alpha is moved to the threshold; a level
    already at full or no coverage, or with no alpha to scale, is returned unchanged.
    """
    alpha = level[:, :, 3]
    if coverage <= 0.0 or coverage >= 1.0:
        return level
    pivot = float(np.quantile(alpha, 1.0 - coverage))
    if pivot <= 0.0:
        return level
    scaled = level.copy()
    scaled[:, :, 3] = np.clip(alpha * (alpha_ref * 255.0 / pivot), 0.0, 255.0)
    return scaled


def encode_level(rgba: np.ndarray, fmt: str) -> bytes:
    """The blocks of one level (uint8 RGBA, any size) in row-major block order."""
    blocks = tile(rgba)
    parts = []
    # why: batches keep the per-texel palette distances from growing with the texture.
    for start in range(0, len(blocks), BATCH_BLOCKS):
        batch = blocks[start : start + BATCH_BLOCKS]
        colour = colour_bytes(batch[:, :, :3].astype(np.float64))
        if fmt == "BC3":
            colour = np.concatenate([alpha_bytes(batch[:, :, 3]), colour], axis=1)
        parts.append(colour.tobytes())
    return b"".join(parts)


def tile(image: np.ndarray) -> np.ndarray:
    """Blocks (n, 16, channels) of `image`, padded to whole blocks by repeating edges."""
    height, width, channels = image.shape
    rows, cols = -(-height // BLOCK), -(-width // BLOCK)
    padded = np.pad(
        image, ((0, rows * BLOCK - height), (0, cols * BLOCK - width), (0, 0)), mode="edge"
    )
    grid = padded.reshape(rows, BLOCK, cols, BLOCK, channels).transpose(0, 2, 1, 3, 4)
    return np.ascontiguousarray(grid.reshape(rows * cols, BLOCK * BLOCK, channels))


def principal_axis(blocks: np.ndarray, mean: np.ndarray) -> np.ndarray:
    """Unit direction (n, 3) along which each block's colours spread most.

    Power iteration on each block's covariance, started on its luminance-like
    diagonal; flat blocks get that start direction unchanged.
    """
    centred = blocks - mean[:, None, :]
    covariance = np.einsum("nki,nkj->nij", centred, centred)
    axis = np.broadcast_to(np.array([1.0, 1.0, 1.0]) / np.sqrt(3.0), mean.shape).copy()
    for _ in range(AXIS_ITERATIONS):
        grown = np.einsum("nij,nj->ni", covariance, axis)
        length = np.linalg.norm(grown, axis=1, keepdims=True)
        axis = np.where(length > SPREAD_FLOOR, grown / np.maximum(length, SPREAD_FLOOR), axis)
    return axis


def to_565(rgb: np.ndarray) -> np.ndarray:
    """Float RGB (n, 3) in 0..255 rounded to RGB565 values (n,) as uint16."""
    q = np.rint(np.clip(rgb, 0.0, 255.0) / 255.0 * RGB565_LEVELS).astype(np.uint16)
    return np.asarray((q[:, 0] << 11) | (q[:, 1] << 5) | q[:, 2], dtype=np.uint16)


def colour_bytes(blocks: np.ndarray) -> np.ndarray:
    """BC1 colour blocks (n, 8) as uint8 for float RGB blocks (n, 16, 3).

    Always the four-colour mode (c0 > c1), which BC3 requires and opaque BC1 wants; a
    flat block that rounds to one 565 colour uses index 0 everywhere. Blocks of one
    colour (most of a road atlas's margins and plain areas) skip the axis search:
    their bytes are exactly what it would give (T-72).
    """
    flat = np.all(blocks == blocks[:, :1], axis=(1, 2))
    out = np.zeros((len(blocks), 8), dtype=np.uint8)
    # why: a flat block's axis search ends at both endpoints on its colour, index 0.
    out[flat] = _endpoint_bytes(to_565(blocks[flat, 0]), to_565(blocks[flat, 0]))
    out[~flat] = spread_colour_bytes(blocks[~flat])
    return out


def _endpoint_bytes(c0: np.ndarray, c1: np.ndarray, word: np.ndarray | None = None) -> np.ndarray:
    """BC1 colour blocks (n, 8): endpoints `c0`, `c1` (RGB565) and 2-bit indices `word`.

    No `word` means index 0 for every texel.
    """
    out = np.zeros((len(c0), 8), dtype=np.uint8)
    for byte, value in enumerate((c0, c0 >> 8, c1, c1 >> 8)):
        out[:, byte] = value & 0xFF
    if word is not None:
        for byte in range(4):
            out[:, 4 + byte] = (word >> (8 * byte)) & 0xFF
    return out


def spread_colour_bytes(blocks: np.ndarray) -> np.ndarray:
    """BC1 colour blocks (n, 8) for float RGB blocks (n, 16, 3), by the axis search."""
    # Step 1: endpoints at the block's extremes along its principal axis.
    mean = blocks.mean(axis=1)
    axis = principal_axis(blocks, mean)
    along = np.einsum("nki,ni->nk", blocks - mean[:, None, :], axis)
    high = to_565(mean + axis * along.max(axis=1, keepdims=True))
    low = to_565(mean + axis * along.min(axis=1, keepdims=True))
    # Step 2: four-colour mode needs c0 > c1; swap where needed.
    c0, c1 = np.maximum(high, low), np.minimum(high, low)
    # Step 3: each texel takes its nearest palette entry; flat blocks take entry 0.
    palette = colour_palette(c0, c1, four_colour=True)[:, :, :3]
    distance = np.sum((blocks[:, :, None, :] - palette[:, None, :, :]) ** 2, axis=3)
    indices = np.where((c0 == c1)[:, None], 0, np.argmin(distance, axis=2)).astype(np.uint32)
    # why: each index has its own bits, so the sum is their bitwise OR.
    word = np.sum(indices << (2 * np.arange(16, dtype=np.uint32)), axis=1, dtype=np.uint32)
    return _endpoint_bytes(c0, c1, word)


def alpha_bytes(alpha: np.ndarray) -> np.ndarray:
    """BC3 alpha blocks (n, 8) as uint8 for alpha blocks (n, 16) as uint8.

    Endpoints are the block's maximum and minimum, in the eight-level mode (a0 > a1);
    a flat block stores its value twice and index 0 everywhere.
    """
    a0, a1 = alpha.max(axis=1), alpha.min(axis=1)
    palette = alpha_palette(a0, a1)
    distance = np.abs(alpha.astype(np.float64)[:, :, None] - palette[:, None, :])
    indices = np.where((a0 == a1)[:, None], 0, np.argmin(distance, axis=2)).astype(np.uint64)
    shifts = (3 * np.arange(16)).astype(np.uint64)
    bits = np.sum(indices << shifts, axis=1, dtype=np.uint64)  # disjoint bits: sum is OR
    out = np.zeros((len(alpha), 8), dtype=np.uint8)
    out[:, 0], out[:, 1] = a0, a1
    for byte in range(6):
        out[:, 2 + byte] = (bits >> np.uint64(8 * byte)) & np.uint64(0xFF)
    return out
