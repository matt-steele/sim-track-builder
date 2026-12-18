"""A terrain layer's `bake` block reads into a checked recipe."""

from __future__ import annotations

import pytest

from stb_plus.litter import Cracks, litter_recipe

BLOCK = {
    "base": "gravelly_sand",
    "sidePx": 256,
    "seed": 4,
    "reliefM": 0.01,
    "scanRepeat": 2,
    "cracks": {"cells": 10, "depthM": 0.01, "widthM": 0.005},
    "pieces": [{"shape": "stone", "perM2": 50, "sizeM": [0.01, 0.03], "colours": [[90, 70, 50]]}],
}


def test_a_block_reads_with_its_defaults() -> None:
    recipe = litter_recipe(BLOCK, 2.0)
    assert (recipe.base, recipe.tile_m, recipe.side_px, recipe.scan_repeat) == (
        "gravelly_sand",
        2.0,
        256,
        2,
    )
    assert recipe.cracks == Cracks(10, 0.01, 0.005)
    piece = recipe.pieces[0]
    assert (piece.shape, piece.size_m, piece.colours, piece.sink) == (
        "stone",
        (0.01, 0.03),
        ((90, 70, 50),),
        0.3,
    )


@pytest.mark.parametrize(
    ("change", "tile"),
    [
        ({"sidePx": 8}, 2.0),
        ({}, 0.0),
        (
            {
                "pieces": [
                    {"shape": "cube", "perM2": 1, "sizeM": [0.1, 0.2], "colours": [[1, 2, 3]]}
                ]
            },
            2.0,
        ),
        (
            {
                "pieces": [
                    {"shape": "stone", "perM2": 0, "sizeM": [0.1, 0.2], "colours": [[1, 2, 3]]}
                ]
            },
            2.0,
        ),
        (
            {
                "pieces": [
                    {"shape": "stone", "perM2": 1, "sizeM": [0.3, 0.2], "colours": [[1, 2, 3]]}
                ]
            },
            2.0,
        ),
        (
            {
                "pieces": [
                    {"shape": "stone", "perM2": 1, "sizeM": [0.1, 0.2], "colours": [[1, 2, 300]]}
                ]
            },
            2.0,
        ),
    ],
)
def test_a_block_that_cannot_be_baked_is_refused(change: dict[str, object], tile: float) -> None:
    with pytest.raises(ValueError, match=r"cannot bake|unknown piece|needs sizes|not an RGB"):
        litter_recipe({**BLOCK, **change}, tile)
