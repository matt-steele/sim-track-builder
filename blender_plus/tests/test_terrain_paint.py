"""Terrain UV frame and layer mask (FR-8, FR-9)."""

import numpy as np
import pytest

from stb_plus.terrain import LAYERS, LandCoverMap, MacroFrame, fit_frame, layer_mask
from stb_plus.terrain.paint import box_blur, outside_distance, square_frame
from terrain_builders import artefact

SQUARE = np.array([[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]])  # plan, anticlockwise


def test_frame_maps_its_square_onto_unit_uvs():
    frame = MacroFrame(-100.0, -50.0, 200.0)
    assert frame.uv(np.array([-100.0, 100.0]), np.array([-50.0, 150.0])).tolist() == [
        [0.0, 0.0],
        [1.0, 1.0],
    ]
    x, z = frame.texel_centres(2)
    assert x.tolist() == [[-50.0, 50.0], [-50.0, 50.0]]
    assert z.tolist() == [[0.0, 0.0], [100.0, 100.0]]


def test_fit_recovers_the_editors_frame():
    positions = np.array([[0.0, 5.0, 0.0], [100.0, 1.0, 0.0], [0.0, 2.0, 50.0], [30.0, 0.0, 20.0]])
    uvs = positions[:, [0, 2]] / 4096.0 + [0.42, 0.47]
    frame = fit_frame(positions, uvs)
    assert frame is not None
    assert frame.size_m == pytest.approx(4096.0)
    assert frame.x0 == pytest.approx(-0.42 * 4096.0)
    assert frame.z0 == pytest.approx(-0.47 * 4096.0)


def test_fit_refuses_uvs_that_are_not_one_square():
    positions = np.array([[0.0, 0.0, 0.0], [100.0, 0.0, 0.0], [0.0, 0.0, 50.0], [30.0, 0.0, 20.0]])
    stretched = positions[:, [0, 2]] * [0.01, 0.02]
    assert fit_frame(positions, stretched) is None
    assert fit_frame(positions, np.random.default_rng(1).random((4, 2))) is None
    assert fit_frame(positions[:2], stretched[:2]) is None


def test_square_frame_holds_the_points():
    frame = square_frame(np.array([[-10.0, 5.0], [30.0, 15.0]]))
    assert (frame.x0, frame.z0, frame.size_m) == (-10.0, 5.0, 40.0)
    assert square_frame(np.zeros((2, 2))).size_m == 1.0


def test_outside_distance_is_zero_inside_and_euclidean_outside():
    x = np.array([5.0, 13.0, 13.0, -3.0])
    z = np.array([-5.0, -5.0, -14.0, 4.0])  # plan north = -z
    assert outside_distance(SQUARE, x, z).tolist() == pytest.approx([0.0, 3.0, 5.0, 5.0])


def test_box_blur_keeps_flat_images_and_spreads_a_spike():
    assert np.allclose(box_blur(np.full((4, 4), 2.0)), 2.0)
    spike = np.zeros((5, 5))
    spike[2, 2] = 9.0
    blurred = box_blur(spike)
    assert blurred[1:4, 1:4] == pytest.approx(np.ones((3, 3)))
    assert blurred.sum() == pytest.approx(9.0)


def test_mask_is_editor_at_the_border_and_land_cover_beyond():
    source = artefact(origin=(-500.0, -500.0), spacing=10.0, shape=(101, 101))
    source.land_cover[:, 50:] = 30  # grassland east of plan east 0
    frame = MacroFrame(-400.0, -400.0, 800.0)
    mask = layer_mask(frame, SQUARE, LandCoverMap.from_artefact(source), 64)
    assert mask.dtype == np.uint8
    assert mask.shape == (64, 64, 4)
    sums = mask.astype(int).sum(axis=2)
    assert sums.min() >= 253
    assert sums.max() <= 257
    red, green, alpha = (LAYERS.index(k) for k in ("editor", "grass", "bare"))
    # Texel (row 31, col 32) is centred on kn5 (6.25, -6.25), inside the square.
    assert mask[31, 32, red] == 255
    assert mask[31, 2, alpha] == 255  # far west: bare
    assert mask[31, 61, green] == 255  # far east: grass
