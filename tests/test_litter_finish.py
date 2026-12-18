"""Finishing a bake: cavity shade, the build's normal convention, and PNG bytes."""

from __future__ import annotations

import numpy as np

from stb_plus.core import read_png
from stb_plus.litter import dx_normal, encode_png, with_cavity


def test_cover_darkens_by_the_strength() -> None:
    colour = np.full((2, 2, 3), 200, dtype=np.uint8)
    occlusion = np.array([[1.0, 0.5], [0.0, 2.0]])
    shaded = with_cavity(colour, occlusion, 0.5)
    assert shaded[:, :, 0].tolist() == [[200, 150], [100, 200]]


def test_a_blender_normal_turns_over_and_its_green_turns_round() -> None:
    bake = np.zeros((2, 1, 3), dtype=np.uint8)
    bake[0, 0] = (10, 200, 250)
    bake[1, 0] = (20, 100, 240)
    out = dx_normal(bake)
    assert out[0, 0].tolist() == [20, 155, 240]
    assert out[1, 0].tolist() == [10, 55, 250]


def test_png_bytes_read_back() -> None:
    rgb = np.random.default_rng(0).integers(0, 256, (5, 7, 3), dtype=np.uint8)
    assert np.array_equal(read_png(encode_png(rgb)), rgb)
