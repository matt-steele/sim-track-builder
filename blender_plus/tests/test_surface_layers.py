"""Surfaces asked in order of preference (`LayeredSurface`)."""

import numpy as np
import pytest

from stb_plus.core import LayeredSurface, SurfaceIndex


def square(height, x0=0.0, x1=10.0):
    """Two triangles over [x0, x1] by [0, 10] at `height`."""
    c = np.array([[x0, height, 0], [x1, height, 0], [x1, height, 10], [x0, height, 10]], float)
    return SurfaceIndex(np.array([c[[0, 1, 2]], c[[0, 2, 3]]]))


def test_the_first_layer_with_a_surface_in_reach_answers():
    road, lane = square(0.0, 0.0, 5.0), square(0.02, 3.0, 10.0)
    layered = LayeredSurface((road, lane), reach_m=2.0)
    x = np.array([4.0, 8.0, 20.0])
    hits = layered.hits(x, np.full(3, 5.0), np.full(3, 0.03))
    # The overlap at x = 4 takes the road, though the lane is nearer the asked height.
    assert hits.height[0] == pytest.approx(0.0)
    assert hits.height[1] == pytest.approx(0.02)
    assert np.isnan(hits.height[2])
    assert hits.found.tolist() == [True, True, False]


def test_a_layer_out_of_reach_gives_way_and_answers_last():
    deck, road = square(8.0), square(0.0, 0.0, 5.0)
    layered = LayeredSurface((deck, road), reach_m=2.0)
    hits = layered.hits(np.array([2.0, 8.0]), np.array([5.0, 5.0]), np.array([0.1, 0.1]))
    # At x = 2 the deck is out of reach and the road answers; at x = 8 only the deck is there.
    assert hits.height.tolist() == pytest.approx([0.0, 8.0])
    no_guess = layered.hits(np.array([2.0]), np.array([5.0]))
    assert no_guess.height[0] == pytest.approx(8.0)


def test_a_layered_surface_needs_a_layer():
    with pytest.raises(ValueError, match="at least one layer"):
        LayeredSurface(())
