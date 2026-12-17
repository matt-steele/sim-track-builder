"""The kerb's diffuse: the editor's own kerb texture, worn and marked with rubber.

The colours of a kerb are the editor's (its `kerb.dds` in the AC export), never ours.
This module takes that picture and lays what a used kerb has over it: grit and
brightness variation, a chipped, scuffed edge on the road side where wheels bite, and
dark tyre rubber streaked along and across it. The result replaces the pack's kerb
diffuse for the build, at the same size and tile (2 m), so every kerb mesh, in the
kn5 and in the `.blend`, keeps its UVs. All noise is built from whole-number sine
frequencies, so the texture repeats without a seam along both axes.
"""

from __future__ import annotations

from dataclasses import replace
from typing import TYPE_CHECKING

import numpy as np

from stb_plus.build.edge_look import EdgeLook
from stb_plus.build.edges import EdgeBuild
from stb_plus.core import FormatError, decode_dds, encode_dds

if TYPE_CHECKING:
    from stb_plus.core import TrackPackage

EDITOR_KERB = "kerb.dds"
"""Name of the kerb texture in the editor's kn5."""
KERB_ROLE = "kerb"
"""Role of the kerb diffuse in the edges pack."""
SIZE_PX = 1024
"""Side of the composite, as the pack's kerb texture."""
TILE_M = 2.0
"""Metres per repeat of the kerb texture, both ways (u from the road edge, v along)."""
MAX_BYTE = 255
"""Largest 8-bit channel value."""
WAVES = 24
"""Sine terms in one noise field."""
GRIT = 0.07
"""Amplitude of the fine brightness variation (share of the colour)."""
GRIT_CYCLES = (24, 160)
"""Range of whole cycles per tile of the grit."""
EDGE_M = 0.35
"""How far from the road edge (u = 0) the chipping and scuffing reach."""
CHIP_CYCLES = (40, 200)
"""Range of whole cycles per tile of the chip pattern."""
CHIP_LEVEL = 0.62
"""Noise value (0 to 1) above which an edge texel is chipped."""
CHIP_SPAN = 0.08
"""Noise range over which a chip's border softens."""
CHIPPED = np.array([150.0, 148.0, 142.0])
"""Colour of the concrete showing through a chip (a dusty grey)."""
RUBBER_CYCLES = (2, 6)
"""Range of whole cycles per tile of the rubber along v (low: long streaks)."""
RUBBER_ACROSS = (8, 36)
"""Range of whole cycles per tile of the rubber across u (high: narrow streaks)."""
RUBBER_STRENGTH = 0.55
"""Largest darkening by rubber (share of the colour taken away)."""
RUBBER_START = 0.55
"""Noise value (0 to 1) above which rubber starts to show."""
RUBBER_SPAN = 0.3
"""Noise range over which rubber grows from none to full."""
RUBBER_REACH_M = 0.9
"""How far across (from the road edge) the rubber streaks fade out."""
SCUFF = 0.18
"""Largest lightening of the colour at the road edge by scuffing."""


def periodic_noise(
    shape: tuple[int, int],
    cycles: tuple[int, int],
    seed: int,
    across: tuple[int, int] | None = None,
) -> np.ndarray:
    """A seamless noise field (rows, columns) in 0..1 with `cycles` whole waves per tile.

    A sum of sines with whole-number frequencies and random phases, so both axes
    repeat exactly; `cycles` bounds the frequency of each term along v and `across`
    (default: the same) along u, so a narrow `cycles` and wide `across` streaks along v.
    """
    # Step 1: random whole-number frequencies and phases for each axis.
    rng = np.random.default_rng(seed)
    rows, columns = shape
    fv = rng.integers(*cycles, size=WAVES)
    fu = rng.integers(*(across or cycles), size=WAVES)
    phase = rng.uniform(0.0, 2.0 * np.pi, size=(WAVES, 2))
    v = np.arange(rows)[:, None] / rows
    u = np.arange(columns)[None, :] / columns
    # Step 2: the sum, scaled into 0..1 by its likely spread (a few standard deviations).
    total = np.zeros(shape)
    for k in range(WAVES):
        total += np.sin(2.0 * np.pi * fv[k] * v * rng.choice((-1, 1)) + phase[k, 0]) * np.sin(
            2.0 * np.pi * fu[k] * u + phase[k, 1]
        )
    return np.asarray(np.clip(0.5 + total / (2.0 * np.sqrt(WAVES / 2.0) * 1.2), 0.0, 1.0))


def resized(image: np.ndarray, size: int) -> np.ndarray:
    """`image` (rows, columns, 3 or 4) as float RGB (size, size, 3) by bilinear sampling."""
    rows, columns = image.shape[:2]
    y = (np.arange(size) + 0.5) * rows / size - 0.5
    x = (np.arange(size) + 0.5) * columns / size - 0.5
    y0, x0 = np.floor(y).astype(int), np.floor(x).astype(int)
    fy, fx = (y - y0)[:, None, None], (x - x0)[None, :, None]
    # why: wrap, as the texture repeats.
    r0, r1 = y0 % rows, (y0 + 1) % rows
    c0, c1 = x0 % columns, (x0 + 1) % columns
    rgb = image[:, :, :3].astype(np.float64)
    top = rgb[r0][:, c0] * (1 - fx) + rgb[r0][:, c1] * fx
    bottom = rgb[r1][:, c0] * (1 - fx) + rgb[r1][:, c1] * fx
    return np.asarray(top * (1 - fy) + bottom * fy)


def edge_share(size: int) -> np.ndarray:
    """Share (0 to 1, rows, columns) of the road-edge wear: 1 at u = 0, 0 at `EDGE_M` out."""
    u_m = (np.arange(size) + 0.5) * TILE_M / size
    t = np.clip(1.0 - u_m / EDGE_M, 0.0, 1.0)
    return np.broadcast_to((t * t * (3.0 - 2.0 * t))[None, :], (size, size))


def worn(rgb: np.ndarray, seed: int) -> np.ndarray:
    """`rgb` (size, size, 3, 0..255) with grit, a scuffed and chipped road edge and rubber."""
    size = rgb.shape[0]
    shape = (size, size)
    # Step 1: grit, a fine brightness variation over the editor's colours.
    out = rgb * (1.0 + GRIT * (2.0 * periodic_noise(shape, GRIT_CYCLES, seed) - 1.0))[..., None]
    # Step 2: the road edge is scuffed lighter, and chipped to the concrete in patches.
    edge = edge_share(size)
    out = out * (1.0 + SCUFF * edge)[..., None]
    chips = periodic_noise(shape, CHIP_CYCLES, seed + 1)
    chip = np.clip((chips - CHIP_LEVEL) / CHIP_SPAN, 0.0, 1.0) * edge
    out = out + (CHIPPED - out) * chip[..., None]
    # Step 3: rubber, streaks along v that thin out across the kerb.
    streaks = periodic_noise(shape, RUBBER_CYCLES, seed + 2, RUBBER_ACROSS)
    reach = np.clip(1.0 - (np.arange(size) + 0.5) * TILE_M / size / RUBBER_REACH_M, 0.0, 1.0)
    on = np.clip((streaks - RUBBER_START) / RUBBER_SPAN, 0.0, 1.0) * reach[None, :]
    return np.asarray(out * (1.0 - RUBBER_STRENGTH * on)[..., None])


def composite_kerb(editor: np.ndarray, seed: int = 0) -> np.ndarray:
    """The worn kerb diffuse (SIZE_PX, SIZE_PX, 3) uint8 from the editor's kerb `editor` image."""
    rgb = worn(resized(editor, SIZE_PX), seed)
    return np.asarray(np.round(np.clip(rgb, 0.0, MAX_BYTE)), dtype=np.uint8)


def editor_kerb(package: TrackPackage) -> np.ndarray | None:
    """The editor's kerb texture (top level, RGBA) from the package's kn5s; None if it has none
    or cannot be read.
    """
    for model in package.models:
        for texture in model.kn5.textures:
            if texture.name == EDITOR_KERB:
                try:
                    return decode_dds(texture.data)[0]
                except FormatError:
                    # why: a layout we cannot read falls back to the pack's kerb, not a failed build.
                    return None
    return None


def editor_kerb_look(look: EdgeLook, package: TrackPackage) -> EdgeLook:
    """`look` with its kerb diffuse made from the editor's kerb texture (`composite_kerb`).

    A package with no readable kerb texture keeps the pack's own.
    """
    source = editor_kerb(package)
    if source is None:
        return look
    pack_texture = look.pack.textures[KERB_ROLE]
    data = encode_dds(composite_kerb(source), "BC1")
    textures = {**look.pack.textures, KERB_ROLE: replace(pack_texture, data=data)}
    return replace(look, pack=replace(look.pack, textures=textures))


def with_editor_kerbs(edges: EdgeBuild, package: TrackPackage) -> EdgeBuild:
    """`edges` drawn with the editor's kerb texture (`editor_kerb_look`); same UVs and tile."""
    if edges.look is None:
        return edges
    return replace(edges, look=editor_kerb_look(edges.look, package))
