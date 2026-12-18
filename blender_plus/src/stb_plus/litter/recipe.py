"""The `bake` block of a terrain pack texture: what lies on the ground and how it is baked.

A block reads, for example:

    "bake": {"base": "gravelly_sand", "sidePx": 1024, "seed": 3, "reliefM": 0.012,
             "scanRepeat": 1, "cavity": 0.7, "aoM": 0.04,
             "cracks": {"cells": 30, "depthM": 0.01, "widthM": 0.006},
             "pieces": [{"shape": "stone", "perM2": 300, "sizeM": [0.006, 0.03],
                         "flat": 0.5, "colours": [[96, 70, 52]], "sink": 0.35}]}

`base` is the Poly Haven scan whose colour and height the pieces lie on. Every length
is in metres at the texture's `tileM`, so a pebble bakes at its real size.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Any

from stb_plus.litter.shapes import SHAPES

Rgb = tuple[int, int, int]
"""An sRGB colour, 0..255 per channel."""
MAX_SIDE_PX = 4096
"""Largest bake side accepted: the loader's largest texture side."""
MAX_PIECES_PER_M2 = 20000.0
"""Most pieces per square metre accepted, so a typo cannot ask for millions."""


@dataclass(frozen=True)
class Piece:
    """One kind of piece lying on the ground.

    Attributes:
        shape: one of `SHAPES` (stone, stick, flake, clump).
        per_m2: how many lie on each square metre, on average.
        size_m: (smallest, largest) length of a piece's longest side, metres.
        colours: the sRGB colours a piece is drawn from (each jittered a little).
        flat: height over width for stones and clumps; width over length for sticks
            and flakes.
        sink: share of a piece's height pushed into the ground.
        patch: 0 spreads the pieces evenly; towards 1 gathers them into drifts.
        tilt: largest lean from lying flat, radians.

    """

    shape: str
    per_m2: float
    size_m: tuple[float, float]
    colours: tuple[Rgb, ...]
    flat: float = 0.5
    sink: float = 0.3
    patch: float = 0.0
    tilt: float = 0.25


@dataclass(frozen=True)
class Cracks:
    """Drying cracks cut into the ground: cells per tile, depth and width, metres."""

    cells: int = 0
    depth_m: float = 0.0
    width_m: float = 0.0


@dataclass(frozen=True)
class LitterRecipe:
    """Everything one layer bake needs besides the scan itself.

    Attributes:
        base: the Poly Haven asset whose colour and height are the bare ground.
        tile_m: side of the tile, metres (the texture's `tileM`).
        side_px: side of the baked texture, texels.
        seed: seeds the layout, so a rebuild bakes the same tile.
        relief_m: height of the scan's white over its black, metres.
        scan_repeat: how many times the scan repeats across the tile (a whole number,
            so the tile still wraps).
        cavity: how much the baked ambient occlusion darkens the colour (0 to 1).
        ao_m: how far the occlusion looks for cover, metres.
        cracks: drying cracks cut into the ground.
        pieces: what lies on the ground.

    """

    base: str
    tile_m: float
    side_px: int
    seed: int
    relief_m: float
    scan_repeat: int = 1
    cavity: float = 0.6
    ao_m: float = 0.05
    cracks: Cracks = Cracks()
    pieces: tuple[Piece, ...] = ()


def litter_recipe(block: dict[str, Any], tile_m: float) -> LitterRecipe:
    """The recipe of one `bake` block for a texture tiling every `tile_m` metres.

    Raises ValueError for an unknown shape, a side outside 16..`MAX_SIDE_PX`, a tile
    that is not positive, or a piece count, size or colour that cannot be baked.
    """
    # Step 1: the tile and its side.
    side = int(block["sidePx"])
    if not 16 <= side <= MAX_SIDE_PX or tile_m <= 0.0:
        raise ValueError(f"cannot bake a {side} px tile of {tile_m} m")
    cracks = block.get("cracks", {})
    # Step 2: every piece, checked.
    pieces = tuple(_piece(spec) for spec in block.get("pieces", []))
    return LitterRecipe(
        str(block["base"]), float(tile_m), side, int(block.get("seed", 0)),
        float(block.get("reliefM", 0.0)), max(1, int(block.get("scanRepeat", 1))),
        float(block.get("cavity", 0.6)), float(block.get("aoM", 0.05)),
        Cracks(int(cracks.get("cells", 0)), float(cracks.get("depthM", 0.0)),
               float(cracks.get("widthM", 0.0))),
        pieces,
    )  # fmt: skip


def _piece(spec: dict[str, Any]) -> Piece:
    """One piece from its manifest form. Raises ValueError if it cannot be baked."""
    shape, low, high = str(spec["shape"]), *(float(v) for v in spec["sizeM"])
    per_m2 = float(spec["perM2"])
    colours = tuple(_rgb(colour) for colour in spec["colours"])
    if shape not in SHAPES:
        raise ValueError(f"unknown piece shape {shape!r}; known: {', '.join(SHAPES)}")
    if not 0.0 < low <= high or not 0.0 < per_m2 <= MAX_PIECES_PER_M2 or not colours:
        raise ValueError(f"a {shape} needs sizes, a count and colours, got {spec!r}")
    return Piece(
        shape, per_m2, (low, high), colours, float(spec.get("flat", 0.5)),
        float(spec.get("sink", 0.3)), float(spec.get("patch", 0.0)),
        float(spec.get("tilt", 0.25)),
    )  # fmt: skip


def _rgb(colour: list[int]) -> Rgb:
    """An sRGB triple of 0..255 integers. Raises ValueError otherwise."""
    if len(colour) != 3 or any(not 0 <= int(c) <= 255 for c in colour):
        raise ValueError(f"not an RGB colour: {colour!r}")
    return (int(colour[0]), int(colour[1]), int(colour[2]))
