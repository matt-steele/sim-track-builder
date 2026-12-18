"""Draws the lap's one-off features (`wear_features`) into one atlas strip's texels.

A `Block` is a rectangle of atlas texels covering one road chunk, with the road place
(s along, x across) of every texel. Each feature touches only the rows whose `s` it
spans, found by a binary search, so the cost grows with the features' area, not with
the number of features times the atlas. Thin lines (cracks, joints, seams, marks) are
drawn with coverage antialiasing: a line narrower than a texel draws fainter, not
jagged.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.build.wear_features import Crack, Mark, Patch
from stb_plus.build.wear_noise import NoiseSpec, fbm, value_noise

CRACK_MEANDER_M = 0.22
"""How far a transverse crack wanders along the road either side of its place."""
CRACK_MEANDER_CELL_M = 1.6
"""Wavelength scale of a crack's wander, across the road."""
SEALANT_HALF_WIDTH_M = 0.035
"""Half the width of a sealant overband (7 cm band, as crack sealing machines lay)."""
OPEN_CRACK_HALF_WIDTH_M = 0.01
"""Half the width of an unsealed crack."""
PATCH_EDGE_M = 0.03
"""Width of the soft edge of a patch, and half the width of its sealed border."""
SEAM_HALF_WIDTH_M = 0.012
"""Half the width of a paving seam or lane joint line."""
MARK_HALF_WIDTH_M = 0.11
"""Half the width of a tyre mark (a 22 cm tread)."""
MARK_FADE = 0.2
"""Share of a mark's length over which it fades in at the start and out at the end."""
MARK_BREAKUP_CELL_M = 0.5
"""Cell size of the noise that makes tyre marks patchy rather than painted."""


@dataclass(frozen=True)
class Block:
    """Texels of one strip: their road places and the line, all shaped (rows, cols).

    `s` and the row values broadcast from (rows, 1); `x` is clamped to the road.
    `texel_m` is the size of one texel on the road.
    """

    s: np.ndarray
    x: np.ndarray
    width: np.ndarray
    line: np.ndarray
    texel_m: float

    def rows(self, start: float, end: float) -> slice:
        """The block rows whose `s` lies in [start, end]."""
        s = self.s[:, 0]
        return slice(int(np.searchsorted(s, start)), int(np.searchsorted(s, end, side="right")))


def coverage(distance: np.ndarray, half_width: float | np.ndarray, texel_m: float) -> np.ndarray:
    """How much of a texel a line of `half_width` covers at `distance` from its middle."""
    return np.asarray(np.clip((half_width + texel_m / 2.0 - distance) / texel_m, 0.0, 1.0))


def paint_patches(block: Block, patches: tuple[Patch, ...], out: dict[str, np.ndarray]) -> None:
    """Patches into `out`: their tone into "tone", their sealed border into "sealant".

    Inside a patch, "patch" becomes 1 (it carries a fresh surface: flatter, less rubber).
    """
    for patch in patches:
        band = block.rows(patch.s0 - PATCH_EDGE_M, patch.s1 + PATCH_EDGE_M)
        s, x = block.s[band], block.x[band]
        # Signed distance outside the rectangle (negative inside), per texel.
        ds = np.maximum(patch.s0 - s, s - patch.s1)
        dx = np.maximum(patch.x0 - x, x - patch.x1)
        outside = np.maximum(ds, dx)
        inside = np.clip(0.5 - outside / PATCH_EDGE_M, 0.0, 1.0)
        out["tone"][band] *= 1.0 + (patch.tone - 1.0) * inside
        out["patch"][band] = np.maximum(out["patch"][band], inside)
        border = coverage(np.abs(outside), PATCH_EDGE_M, block.texel_m)
        out["sealant"][band] = np.maximum(out["sealant"][band], border)


def paint_cracks(block: Block, cracks: tuple[Crack, ...], out: dict[str, np.ndarray]) -> None:
    """Transverse cracks into "sealant" (sealed) or "crack" (open), each a meandering line."""
    reach = CRACK_MEANDER_M + SEALANT_HALF_WIDTH_M + block.texel_m
    for crack in cracks:
        band = block.rows(crack.s - reach, crack.s + reach)
        s, x = block.s[band], block.x[band]
        # The crack's line: s as a function of x, wandering by low-frequency noise.
        spec = NoiseSpec(CRACK_MEANDER_CELL_M, crack.seed, octaves=3)
        centre = crack.s + CRACK_MEANDER_M * fbm(np.zeros_like(x), x, spec)
        ends = np.clip(np.minimum(x - crack.x0, crack.x1 - x) / PATCH_EDGE_M, 0.0, 1.0)
        layer, half = ("sealant", SEALANT_HALF_WIDTH_M) if crack.sealed else (
            "crack", OPEN_CRACK_HALF_WIDTH_M)  # fmt: skip
        line = coverage(np.abs(s - centre), half, block.texel_m) * ends
        out[layer][band] = np.maximum(out[layer][band], line)


def paint_seams(block: Block, seams: tuple[float, ...], out: dict[str, np.ndarray]) -> None:
    """Straight transverse paving seams into "joint"."""
    for seam in seams:
        band = block.rows(seam - block.texel_m * 2, seam + block.texel_m * 2)
        line = coverage(np.abs(block.s[band] - seam), SEAM_HALF_WIDTH_M, block.texel_m)
        out["joint"][band] = np.maximum(
            out["joint"][band], np.broadcast_to(line, out["joint"][band].shape)
        )


def paint_marks(block: Block, marks: tuple[Mark, ...], out: dict[str, np.ndarray]) -> None:
    """Tyre marks into "marks": a tread-wide line following the racing line, faded at the ends."""
    for number, mark in enumerate(marks):
        band = block.rows(mark.s0, mark.s1)
        s, x = block.s[band], block.x[band]
        if not s.size:
            continue
        t = np.clip((s - mark.s0) / max(mark.s1 - mark.s0, 1e-6), 0.0, 1.0)
        centre = block.line[band] + mark.offset0 + (mark.offset1 - mark.offset0) * t
        fade = np.clip(np.minimum(t, 1.0 - t) / MARK_FADE, 0.0, 1.0)
        breakup = 0.65 + 0.35 * value_noise(s, x, NoiseSpec(MARK_BREAKUP_CELL_M, 900 + number))
        line = coverage(np.abs(x - centre), MARK_HALF_WIDTH_M, block.texel_m)
        out["marks"][band] = np.maximum(out["marks"][band], line * fade * breakup * mark.strength)
