"""The decor items as scatter keep-out (T-274)."""

import numpy as np

from stb_plus.build.decor_keepout import DECOR_SAMPLE_M, decor_points, footprint_points


def _item(**changes):
    """A 4 by 2 m item centred on (10, 5) turned 0 degrees."""
    item = {
        "position": [10.0, 3.0, 5.0],
        "rotationDeg": 0.0,
        "widthM": 4.0,
        "depthM": 2.0,
    }
    return {**item, **changes}


def test_an_unturned_footprint_covers_its_rectangle_edges_included():
    points = footprint_points(_item())
    assert points[:, 0].min() == 8.0
    assert points[:, 0].max() == 12.0
    assert points[:, 1].min() == 4.0
    assert points[:, 1].max() == 6.0
    assert len(points) == 5 * 3


def test_points_are_no_further_apart_than_the_step():
    points = footprint_points(_item(widthM=10.0, depthM=0.1))
    xs = np.unique(np.round(points[:, 0], 6))
    assert np.diff(xs).max() <= DECOR_SAMPLE_M + 1e-9


def test_a_quarter_turn_swaps_the_axes_about_the_centre():
    points = footprint_points(_item(rotationDeg=90.0))
    assert np.allclose([points[:, 0].min(), points[:, 0].max()], [9.0, 11.0])
    assert np.allclose([points[:, 1].min(), points[:, 1].max()], [3.0, 7.0])


def test_a_thin_item_still_gets_points_on_both_faces():
    points = footprint_points(_item(widthM=0.4, depthM=0.4))
    assert len(points) == 4


def test_every_item_joins_and_a_track_without_decor_adds_nothing():
    document = {"decor": [_item(), _item(position=[50.0, 0.0, 50.0])]}
    assert len(decor_points(document)) == 2 * 15
    assert decor_points({}).shape == (0, 2)
    assert decor_points({"decor": []}).shape == (0, 2)
