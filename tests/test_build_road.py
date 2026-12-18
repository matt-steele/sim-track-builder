"""Road grid, chunks and faces built from centreline samples."""

import copy

import numpy as np
import pytest

from stb_plus.build import chunk_rows, grid_faces, road_grid
from stb_plus.build.road import UV_TILE_M, lateral_steps, left_vector, profile_heights


def straight_document(count=5, spacing=2.0, closed=False, **extra):
    """Samples along +X at y = 1, side +Z... as UP x forward gives."""
    samples = [
        {
            "s": i * spacing,
            "p": [i * spacing, 1.0, 0.0],
            "forward": [1.0, 0.0, 0.0],
            "halfWidthLeft": 6.0,
            "halfWidthRight": 4.0,
            **extra,
        }
        for i in range(count)
    ]
    return {"meta": {"closed": closed}, "centreline": {"samples": samples}}


def test_lateral_steps_span_right_to_left():
    steps = lateral_steps(5)
    assert steps.tolist() == [-1.0, -0.5, 0.0, 0.5, 1.0]


def test_left_vector_uses_side_or_up_cross_forward_and_stays_level():
    assert np.allclose(left_vector({"forward": [1, 0, 0]}), [0, 0, -1])
    assert np.allclose(left_vector({"forward": [1, 0, 0], "side": [0, 0.2, 2]}), [0, 0, 1])


@pytest.mark.parametrize("side", [[0, 0, 0], [0, 1, 0], [0, -3, 0]])
def test_a_side_with_no_level_length_falls_back_to_up_cross_forward(side):
    left = left_vector({"forward": [1, 0.3, 0], "side": side})
    assert np.all(np.isfinite(left))
    assert np.allclose(left, [0, 0, -1])


def test_a_sample_with_no_level_direction_fails_naming_its_distance():
    with pytest.raises(ValueError, match=r"s=12\.5"):
        left_vector({"s": 12.5, "forward": [0, 1, 0], "side": [0, 0, 0]})


def test_profile_heights_interpolate_and_default_to_flat():
    u = np.array([-1.0, 0.0, 0.5])
    assert profile_heights({}, u).tolist() == [0, 0, 0]
    profile = [{"u": 1.0, "h": 0.1}, {"u": -1.0, "h": -0.1}, {"u": 0.0, "h": 0.0}]
    assert profile_heights({"profile": profile}, u) == pytest.approx([-0.1, 0.0, 0.05])


def test_grid_rows_follow_widths_banking_and_profile():
    document = straight_document(crossSlope=0.02)
    grid = road_grid(document, columns=5)
    assert grid.shape == (5, 5)
    row = grid.positions[0]
    # Left is UP x forward = -Z here; the right edge is 4 m, the left edge 6 m.
    assert row[0].tolist() == pytest.approx([0.0, 1.0 - 0.08, 4.0])
    assert row[-1].tolist() == pytest.approx([0.0, 1.0 + 0.12, -6.0])
    assert grid.s.tolist() == [0, 2, 4, 6, 8]
    assert not grid.closed


def test_uvs_run_across_from_the_right_edge_and_along_by_distance():
    grid = road_grid(straight_document(), columns=3)
    assert grid.uvs[2, 0].tolist() == pytest.approx([0.0, 4.0 / UV_TILE_M])
    assert grid.uvs[2, 2].tolist() == pytest.approx([10.0 / UV_TILE_M, 4.0 / UV_TILE_M])


def test_faces_point_up_in_the_kn5_frame():
    grid = road_grid(straight_document(), columns=3)
    points = grid.positions.reshape(-1, 3)
    a, b, c, _ = grid_faces(5, 3, wrap=False)[0]
    normal = np.cross(points[b] - points[a], points[c] - points[b])
    assert normal[1] > 0


def test_faces_wrap_the_last_row_to_the_first_when_asked():
    open_faces = grid_faces(3, 2, wrap=False)
    closed_faces = grid_faces(3, 2, wrap=True)
    assert open_faces.tolist() == [[0, 2, 3, 1], [2, 4, 5, 3]]
    assert closed_faces[-1].tolist() == [4, 0, 1, 5]


def test_chunks_share_seams_and_close_the_lap():
    s = np.arange(0.0, 1001.0, 10.0)
    closed = chunk_rows(s, closed=True)
    assert [(c[0], c[-1]) for c in closed] == [(0, 20), (20, 40), (40, 60), (60, 80), (80, 0)]
    opened = chunk_rows(s, closed=False)
    assert opened[-1][-1] == 100
    assert chunk_rows(np.array([0.0, 5.0, 10.0]), closed=True)[0].tolist() == [0, 1, 2, 0]


def test_the_document_is_not_changed():
    document = straight_document()
    before = copy.deepcopy(document)
    road_grid(document)
    assert document == before
