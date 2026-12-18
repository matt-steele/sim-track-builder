"""A chain-link fence texture whose mip levels keep readable wires, in numpy only.

An alpha-tested chain link written as a plain mip chain shimmers down a long straight:
by the third level its wires are under two texels wide, so the 2 x 2 averages of their
alpha sit near the test threshold and each wire flickers in and out as the car moves
(moire between the wire pitch and the screen's pixels). Here every level is drawn
afresh instead: while the wires are wide enough the level is the natural lattice;
below that the lattice keeps wires `MIN_WIRE_PX` wide and drops cells (fewer, coarser
diamonds), and a level too small to hold one cell has no alpha, so the far fence fades
out as a whole rather than sparkling. Colour levels are the usual box averages.
"""

from __future__ import annotations

import numpy as np

from stb_plus.core.dds import FOURCC, header, mip_sizes
from stb_plus.core.dds_encode import downsample, encode_level
from stb_plus.core.paint import ChainLink, chain_link_alpha

MIN_WIRE_PX = 3.0
"""Narrowest wire, along a row, a level may draw: about two texels across the wire."""
MIN_CELL_PX = 12.0
"""Fewest texels a cell keeps while a level can afford it; smaller levels get one cell."""
BLANK_BELOW_PX = 8
"""Levels smaller than this have no alpha: no lattice can be drawn in them."""


def level_link(side: int, link: ChainLink) -> ChainLink | None:
    """The lattice a level of `side` texels draws, or None when it is blank.

    The natural lattice stays while its wires are at least `MIN_WIRE_PX` wide; below
    that cells are halved until they are `MIN_CELL_PX` wide (or only one is left) and
    the wire is widened to `MIN_WIRE_PX` texels.
    """
    if side < BLANK_BELOW_PX:
        return None
    if link.wire * side / link.cells >= MIN_WIRE_PX:
        return link
    cells = link.cells
    while cells > 1 and side / cells < MIN_CELL_PX:
        cells //= 2
    return ChainLink(cells, min(1.0, MIN_WIRE_PX * cells / side))


def level_alpha(side: int, link: ChainLink) -> np.ndarray:
    """Alpha (side, side) uint8 of the level of `side` texels (zeros when blank)."""
    drawn = level_link(side, link)
    if drawn is None:
        return np.zeros((side, side), dtype=np.uint8)
    return chain_link_alpha(side, side, drawn)


def encode_chain_link(rgb: np.ndarray, link: ChainLink) -> bytes:
    """A BC3 DDS of `rgb` (uint8, square, power of two) with `link`'s alpha, every level.

    Raises ValueError for an image that is not a square power of two with 3 channels.
    """
    # Step 1: check the input.
    height, width = rgb.shape[:2]
    if rgb.dtype != np.uint8 or rgb.ndim != 3 or rgb.shape[2] != 3:
        raise ValueError(f"need uint8 (side, side, 3), got {rgb.dtype} {rgb.shape}")
    if height != width or width & (width - 1):
        raise ValueError(f"need a square power-of-two image, got {width} x {height}")
    # Step 2: each level's colour is the box average, its alpha is drawn afresh.
    body, colour = [], rgb.astype(np.float64)
    for index, (side, _) in enumerate(mip_sizes(width, height)):
        if index:
            colour = downsample(colour, side, side)
        alpha = level_alpha(side, link)[:, :, None]
        level = np.concatenate([np.rint(colour).astype(np.uint8), alpha], axis=2)
        body.append(encode_level(level, "BC3"))
    return header(width, height, len(body), FOURCC["BC3"]) + b"".join(body)
