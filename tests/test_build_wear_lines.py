"""Painted lines in the wear maps (Painted lines slice, T-56; FR-9): drawn, then worn."""

import numpy as np
import pytest

from stb_plus.build.markings import Launch, Markings, Stripe
from stb_plus.build.wear_lines import (
    DETAIL_MEAN,
    PAINT_ALPHA,
    PAINT_RGB,
    paint_stripes,
    paint_texels,
    paint_wear,
    shifts,
    stripe_coverage,
    with_paint,
)
from test_build_wear_paint import TEXEL, block


def layers(b):
    shape = b.x.shape
    return {k: np.zeros(shape) for k in ("marks", "paint", "rubber", "sealant", "dust")}


def test_stripe_coverage_is_full_inside_and_soft_at_its_borders():
    b = block()
    band, cover = stripe_coverage(b, Stripe(5.0, 6.0, 1.0, 1.5), 0.0)
    rows = b.s[band, 0]
    assert rows.min() >= 5.0 - 2 * TEXEL
    assert rows.max() <= 6.0 + 2 * TEXEL
    inside = (np.abs(rows - 5.5) < 0.4)[:, None] & (np.abs(b.x[band] - 1.25) < 0.2)
    assert np.all(cover[inside] == 1.0)
    assert np.all(cover[np.abs(b.x[band] - 3.0) < 1.0] == 0.0)
    assert 0.0 < cover.mean() < 1.0


def test_stripe_coverage_from_the_left_edge_and_to_the_far_edge():
    b = block()  # 10 m wide
    _, left = stripe_coverage(b, Stripe(5.0, 6.0, 0.0, 0.15, from_left=True), 0.0)
    assert left[10, -1] == pytest.approx(1.0)
    assert left[10, 0] == 0.0
    _, across = stripe_coverage(b, Stripe(5.0, 6.0, 0.0, float("inf")), 0.0)
    assert np.all(across[10] == 1.0)


def test_stripe_coverage_breaks_a_dashed_stripe_into_dashes():
    b = block()
    band, cover = stripe_coverage(b, Stripe(2.0, 10.0, 0.0, 0.5, dash=(1.0, 1.0)), 0.0)
    column = cover[:, 2]
    rows = b.s[band, 0]
    assert column[np.argmin(np.abs(rows - 2.5))] == 1.0  # first dash
    assert column[np.argmin(np.abs(rows - 3.5))] == 0.0  # first gap
    assert column[np.argmin(np.abs(rows - 4.5))] == 1.0  # second dash


def test_shifts_repeat_a_stripe_a_lap_either_way_on_a_closed_road():
    assert shifts(0.0) == (0.0,)
    assert shifts(100.0) == (0.0, -100.0, 100.0)


def test_paint_stripes_wrap_round_the_lap_and_lay_launch_rubber():
    b = block()  # s from 0 to 20 m
    out = layers(b)
    lap = 500.0
    # A start line straddling the lap seam shows at the start of the block.
    line = Stripe(lap - 0.2, lap + 0.2, 0.0, float("inf"))
    launch = Launch(Stripe(10.0, 15.0, 3.0, 3.2), 10.0)
    paint_stripes(b, Markings((line,), (launch,), lap), out)
    assert out["paint"][0, 50] == 1.0
    assert out["paint"][20, 50] == 0.0
    marks = out["marks"][:, int(3.1 / TEXEL)]
    rear, far = marks[int(10.2 / TEXEL)], marks[int(14.5 / TEXEL)]
    assert rear > far > 0.0


def test_paint_wear_keeps_fresh_paint_and_removes_it_under_heavy_traffic():
    b = block()
    out = layers(b)
    out["paint"][:] = 1.0
    quiet = paint_wear(b, out)
    assert quiet.mean() > 0.9
    out["rubber"][:] = 1.0
    busy = paint_wear(b, out)
    assert busy.mean() < quiet.mean() - 0.3
    out["rubber"][:] = 0.0
    out["sealant"][:, :20] = 1.0
    sealed = paint_wear(b, out)
    assert np.all(sealed[:, :20] == 0.0)


def test_paint_texels_draw_off_white_and_darken_under_rubber():
    b = block()
    out = layers(b)
    clean = paint_texels(b, out)
    blend = (1.0 - PAINT_ALPHA) * DETAIL_MEAN + PAINT_ALPHA
    # Through the shader's blend, clean paint draws close to PAINT_RGB.
    assert np.mean(clean[..., 0]) * blend == pytest.approx(PAINT_RGB[0], rel=0.03)
    out["rubber"][:] = 1.0
    assert np.mean(paint_texels(b, out)) < 0.5 * np.mean(clean)
    out["rubber"][:] = 0.0
    out["dust"][:] = 1.0
    assert np.mean(paint_texels(b, out)) < np.mean(clean)


def test_with_paint_mixes_by_the_paint_left_and_sets_the_alpha():
    texels = np.full((1, 3, 3), 0.5)
    paint = np.full((1, 3, 3), 0.9)
    out = {"painted": np.array([[0.0, 0.5, 1.0]])}
    mixed, alpha = with_paint(texels, paint, out)
    assert mixed[0, :, 0].tolist() == pytest.approx([0.5, 0.7, 0.9])
    assert alpha[0].tolist() == pytest.approx([0.0, 0.5 * PAINT_ALPHA, PAINT_ALPHA])
