"""Wear paint (Road surface slice; FR-9): features drawn into a strip's texels."""

import numpy as np
import pytest

from stb_plus.build.wear_features import Crack, Mark, Patch
from stb_plus.build.wear_paint import (
    SEALANT_HALF_WIDTH_M,
    Block,
    coverage,
    paint_cracks,
    paint_marks,
    paint_patches,
    paint_seams,
)

TEXEL = 0.05


def block(length=20.0, width=10.0):
    """A 10 m by 20 m block at 5 cm texels, the line 4 m from the right edge."""
    s = ((np.arange(int(length / TEXEL)) + 0.5) * TEXEL)[:, None]
    x = np.broadcast_to((np.arange(int(width / TEXEL)) + 0.5) * TEXEL, (len(s), int(width / TEXEL)))
    return Block(s, x, np.full_like(s, width), np.full_like(s, 4.0), TEXEL)


def layers(b):
    shape = b.x.shape
    out = {k: np.zeros(shape) for k in ("patch", "sealant", "crack", "joint", "marks")}
    out["tone"] = np.ones(shape)
    return out


def test_coverage_is_full_inside_and_fades_over_a_texel():
    d = np.array([0.0, 0.03, 0.05, 0.1])
    assert coverage(d, 0.03, 0.04).tolist() == pytest.approx([1.0, 0.5, 0.0, 0.0])


def test_rows_finds_the_band():
    b = block()
    rows = b.rows(1.0, 2.0)
    assert b.s[rows][0, 0] >= 1.0
    assert b.s[rows][-1, 0] <= 2.0
    assert rows.stop - rows.start == 20


def test_a_patch_tones_its_inside_and_seals_its_border():
    b, out = block(), None
    out = layers(b)
    paint_patches(b, (Patch(5.0, 9.0, 2.0, 6.0, 0.8),), out)
    inside = (b.s > 6) & (b.s < 8) & (b.x > 3) & (b.x < 5)
    assert np.allclose(out["tone"][inside], 0.8)
    assert np.all(out["patch"][inside] == 1.0)
    assert np.all(out["tone"][b.s[:, 0] < 4.0] == 1.0)
    border = (np.abs(b.s - 5.0) < 0.03) & (b.x > 3) & (b.x < 5)
    assert out["sealant"][border].min() > 0.5


def test_cracks_draw_sealed_or_open_lines_within_their_span():
    b = block()
    out = layers(b)
    paint_cracks(b, (Crack(10.0, 2.0, 8.0, True, 1), Crack(15.0, 0.0, 10.0, False, 2)), out)
    sealed_rows = out["sealant"].max(axis=1) > 0
    assert np.abs(b.s[sealed_rows, 0] - 10.0).max() < 0.3 + SEALANT_HALF_WIDTH_M + TEXEL
    assert out["sealant"][:, b.x[0] < 1.9].max() == 0.0
    assert out["crack"].max() > 0
    assert np.abs(b.s[out["crack"].max(axis=1) > 0, 0] - 15.0).max() < 0.35


def test_seams_and_marks():
    b = block()
    out = layers(b)
    paint_seams(b, (3.0,), out)
    assert np.all(out["joint"][np.abs(b.s[:, 0] - 3.0) < 0.01].max(axis=1) > 0)
    paint_marks(b, (Mark(5.0, 15.0, 0.8, 0.8, 1.0), Mark(30.0, 40.0, 0.0, 0.0, 1.0)), out)
    middle = out["marks"][np.abs(b.s[:, 0] - 10.0) < 0.03]
    centre = (middle * b.x[0]).sum(axis=1) / middle.sum(axis=1)
    assert np.allclose(centre, 4.8, atol=TEXEL)
    assert out["marks"][b.s[:, 0] < 5.0].max() == 0.0
