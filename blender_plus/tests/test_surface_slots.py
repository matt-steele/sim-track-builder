"""The road's baked slots shrunk to a preset's side by area (thin paint survives)."""

import numpy as np
import pytest

from stb_plus.surface import shrunk_slots


def test_a_line_thinner_than_the_small_texel_keeps_its_share_of_paint():
    diffuse = np.zeros((16, 16, 4), dtype=np.uint8)
    diffuse[:, 5, 3] = 216  # a one-texel line: a middle sample at side 4 would miss it
    normal = np.full((16, 16, 3), (128, 128, 255), dtype=np.uint8)
    normal[:, :8] = (200, 128, 200)
    maps = np.full((16, 16, 3), 90, dtype=np.uint8)
    small = shrunk_slots({"txDiffuse": diffuse, "txNormal": normal, "txMaps": maps}, 4)
    assert small["txDiffuse"].shape == (4, 4, 4)
    assert (small["txDiffuse"][:, 1, 3] == 54).all()  # a quarter of the block is line
    assert (small["txDiffuse"][:, [0, 2, 3], 3] == 0).all()
    vectors = small["txNormal"].astype(float) / 127.5 - 1.0
    assert np.allclose(np.linalg.norm(vectors, axis=2), 1.0, atol=0.02)
    assert (small["txMaps"] == 90).all()


def test_slots_at_the_side_already_are_kept_and_odd_sides_refused():
    maps = np.zeros((8, 8, 3), dtype=np.uint8)
    assert shrunk_slots({"txMaps": maps}, 8)["txMaps"] is maps
    with pytest.raises(ValueError, match="cannot shrink"):
        shrunk_slots({"txMaps": maps}, 3)
