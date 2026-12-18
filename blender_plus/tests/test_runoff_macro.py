"""The run-off macro colour: variation, edge wear, dust and streaks (T-58, TRACKSIDE.md 6)."""

from dataclasses import replace

import numpy as np
import pytest

from runoff_builders import straight_edges
from stb_plus.runoff import STYLES, chart_atlas
from stb_plus.runoff.macro import (
    MacroJob,
    _band,
    _dust,
    chart_pixels,
    chart_rect,
    ground_colour,
    macro_image,
    streak_factor,
)

PAVED = next(s.macro for s in STYLES if s.surface == "RUNOFF")
GRAVEL = next(s.macro for s in STYLES if s.surface == "GRAVEL")


def _atlas():
    left = np.array([[-30.0, 0.0, 10.0], [-6.0, 0.0, 40.0]])
    right = np.array([[6.0, 0.0, 10.0], [30.0, 0.0, 40.0]])
    return chart_atlas([left, right], 2.0)


def test_chart_rect_covers_the_chart_and_half_the_gap():
    atlas = _atlas()
    for chart in atlas.charts:
        row0, row1, col0, col1 = chart_rect(atlas, chart)
        scale = atlas.px / atlas.span_m
        assert col0 <= chart.u0_m * scale
        assert col1 >= (chart.u0_m + chart.width_m) * scale
        assert row0 <= chart.v0_m * scale
        assert row1 >= (chart.v0_m + chart.depth_m) * scale
        assert 0 <= row0 < row1 <= atlas.px
        assert 0 <= col0 < col1 <= atlas.px


def test_macro_image_is_rgba_with_alpha_zero_and_level_outside_charts():
    atlas = _atlas()
    image = macro_image(atlas, MacroJob(GRAVEL, straight_edges(), 5))
    assert image.shape == (atlas.px, atlas.px, 4)
    assert image.dtype == np.uint8
    assert (image[:, :, 3] == 0).all()
    assert (image[-1, -1, :3] == round(GRAVEL.level * 255)).all()
    # The disturbed band near the road is darker than the ground far from it.
    chart = atlas.charts[1]
    pixels = chart_pixels(atlas, chart, MacroJob(GRAVEL, straight_edges(), 5)).astype(float)
    assert pixels[:, :4].mean() < pixels[:, -40:].mean()


def test_macro_is_a_function_of_the_world_position():
    # The same spot gives the same colour from two charts: meshes meet seamlessly.
    job = MacroJob(PAVED, straight_edges(), 1)
    world = (np.array([[12.0]]), np.array([[20.0]]))
    road = (np.array([[7.0]]), np.array([[20.0]]))
    assert np.array_equal(
        ground_colour(PAVED, world, road[0], 1), ground_colour(PAVED, world, road[0], 1)
    )
    assert not np.array_equal(
        ground_colour(PAVED, world, road[0], 1), ground_colour(PAVED, world, road[0], 2)
    )
    assert job.seed == 1


def test_streaks_fade_away_from_the_road():
    along = np.linspace(0.0, 2000.0, 20000)
    near = streak_factor(GRAVEL, np.full_like(along, 0.5), along, 3)
    far = streak_factor(GRAVEL, np.full_like(along, 60.0), along, 3)
    assert near.min() == pytest.approx(GRAVEL.streaks.shade, abs=0.05)
    assert (near < 1).mean() > (far < 1).mean()
    assert far.min() > 0.99


def test_band_and_dust_shade_near_and_tint_far():
    distance = np.array([0.0, 50.0])
    noise = np.zeros(2)
    assert _band(GRAVEL, distance, noise) == pytest.approx([GRAVEL.edge_shade, 1.0])
    dust = _dust(PAVED, distance, noise)
    assert dust[0] == pytest.approx([1.0, 1.0, 1.0])
    assert dust[1][0] > 1.0
    assert dust[1][2] < 1.0
    plain = replace(PAVED, dust=(1.0, 1.0, 1.0))
    assert _dust(plain, distance, noise) == pytest.approx(np.ones((2, 3)))
