"""The run-off chart atlas: plan-view charts on whole tiles (T-58, FR-9)."""

import numpy as np
import pytest

from stb_plus.runoff import chart_atlas
from stb_plus.runoff.charts import MAX_PX, MIN_PX, chart_box, shelves, texture_px


def test_chart_box_snaps_outwards_to_whole_tiles():
    x0, z0, width, depth = chart_box(np.array([1.1, 4.9]), np.array([-0.5, 0.2]), 2.0)
    assert (x0, z0, width, depth) == (0.0, -2.0, 6.0, 4.0)
    assert chart_box(np.array([2.0, 2.0]), np.array([2.0, 2.0]), 2.0)[2:] == (2.0, 2.0)


def test_shelves_place_tallest_first_and_refuse_what_does_not_fit():
    boxes = [(0.0, 0.0, 2.0, 2.0), (0.0, 0.0, 4.0, 6.0)]
    charts = shelves(boxes, 1.0, 20.0)
    assert charts is not None
    assert (charts[1].u0_m, charts[1].v0_m) == (1.0, 1.0)
    assert (charts[0].u0_m, charts[0].v0_m) == (6.0, 1.0)
    assert shelves(boxes, 1.0, 9.0) is not None
    assert shelves(boxes, 1.0, 8.0) is None
    assert shelves(boxes, 1.0, 5.0) is None


def test_the_detail_carries_on_across_charts():
    # Two meshes side by side: the detail's phase depends on the world position only.
    a = np.array([[0.0, 0.0, 0.0], [10.0, 0.0, 7.0]])
    b = np.array([[10.0, 0.0, 0.0], [23.0, 0.0, 9.0]])
    atlas = chart_atlas([a, b], 2.25)
    shared = (np.array([10.0, 10.0]), np.array([3.0, 5.5]))
    phase_a = (atlas.uvs(0, *shared) * atlas.detail_multiplier) % 1.0
    phase_b = (atlas.uvs(1, *shared) * atlas.detail_multiplier) % 1.0
    assert np.allclose(phase_a, phase_b, atol=1e-9) or np.allclose(
        np.abs(phase_a - phase_b), 1.0, atol=1e-9
    )
    assert atlas.metres_per_texel == pytest.approx(atlas.span_m / atlas.px)
    # Every chart lies inside the unit square.
    for index, mesh in enumerate((a, b)):
        uvs = atlas.uvs(index, mesh[:, 0], mesh[:, 2])
        assert ((uvs > 0) & (uvs < 1)).all()


def test_chart_atlas_refuses_nothing_and_growing_past_its_steps(monkeypatch):
    with pytest.raises(ValueError, match="no meshes"):
        chart_atlas([], 1.0)
    monkeypatch.setattr("stb_plus.runoff.charts.MAX_FIT_STEPS", 0)
    with pytest.raises(ValueError, match="do not fit"):
        chart_atlas([np.zeros((2, 3))], 1.0)


def test_texture_px_is_a_clamped_power_of_two():
    assert texture_px(1.0) == MIN_PX
    assert texture_px(60.0) == 512
    assert texture_px(1e6) == MAX_PX
