"""A terrain layer bake from litter geometry: colour, cavity shade and the normal convention."""

from __future__ import annotations

from pathlib import Path

import numpy as np

from stb_plus.blender.ground_bake import bake_layer, scan_heights
from stb_plus.core import read_png
from stb_plus.litter import LitterRecipe, Piece, encode_png

SIDE = 64
STONE = Piece("stone", 30.0, (0.05, 0.12), ((40, 40, 40),), flat=0.5, sink=0.2)


def test_a_layer_bakes_pebbles_onto_the_scan(tmp_path: Path) -> None:
    # A pale flat scan with dark stones on it.
    scan = tmp_path / "colour.png"
    scan.write_bytes(encode_png(np.full((16, 16, 3), 220, dtype=np.uint8)))
    height = tmp_path / "height.png"
    height.write_bytes(encode_png(np.full((16, 16, 3), 128, dtype=np.uint8)))
    heights = scan_heights(height)
    assert heights.shape == (16, 16)
    recipe = LitterRecipe("scan", 1.0, SIDE, 3, 0.0, cavity=0.8, ao_m=0.05, pieces=(STONE,))
    bake_layer(recipe, heights, scan, tmp_path / "layer")
    colour = read_png((tmp_path / "layer_colour.png").read_bytes())
    normal = read_png((tmp_path / "layer_normal.png").read_bytes())
    assert colour.shape == (SIDE, SIDE, 3)
    assert normal.shape == (SIDE, SIDE, 3)
    # Bare ground stays pale; the stones are dark; their sides lean the normal.
    assert colour[:, :, 0].max() > 180
    assert colour[:, :, 0].min() < 90
    assert (np.abs(normal[:, :, 0].astype(int) - 128) > 20).any()
    assert np.median(normal[:, :, 2]) > 240
