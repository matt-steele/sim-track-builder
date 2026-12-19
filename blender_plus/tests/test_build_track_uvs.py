"""Track-space UVs: metres along the lap and signed metres across the road."""

import numpy as np

from stb_plus.build import TRACK_SPACE_UV, chunk_rows, chunk_track_uvs, road_grid
from stb_plus.build.track_uvs import across_metres, track_space_uvs

SPACING = 2.0
COUNT = 201  # 400 m: two 200 m chunks
HALF_LEFT, HALF_RIGHT = 6.0, 4.0


def document(closed=False):
    """A straight road along +X; its left side is -Z (UP x forward)."""
    samples = [
        {
            "s": i * SPACING,
            "p": [i * SPACING, 1.0, 0.0],
            "forward": [1.0, 0.0, 0.0],
            "halfWidthLeft": HALF_LEFT,
            "halfWidthRight": HALF_RIGHT,
        }
        for i in range(COUNT)
    ]
    return {"meta": {"closed": closed}, "centreline": {"samples": samples}}


def test_layer_name_is_stable():
    assert TRACK_SPACE_UV == "track_space"


def test_across_is_signed_metres_from_the_centre_column():
    grid = road_grid(document())
    across = across_metres(grid)
    assert np.allclose(across[:, 0], -HALF_RIGHT)
    assert np.allclose(across[:, -1], HALF_LEFT)
    assert np.allclose(across[:, grid.shape[1] // 2], 0.0)


def test_uvs_pair_distance_along_with_across_in_vertex_order():
    grid = road_grid(document())
    rows = np.arange(3, 6)
    uvs = track_space_uvs(grid, rows)
    columns = grid.shape[1]
    assert uvs.shape == (3 * columns, 2)
    assert np.allclose(uvs[:columns, 0], 3 * SPACING)
    assert np.allclose(uvs[columns : 2 * columns, 1], across_metres(grid)[4])


def test_every_chunk_gets_uvs_and_seams_share_values():
    grid = road_grid(document())
    chunks = chunk_rows(grid.s, grid.closed)
    uvs = chunk_track_uvs(grid)
    assert len(uvs) == len(chunks) >= 2
    columns = grid.shape[1]
    # The seam row is the last of one chunk and the first of the next.
    assert np.allclose(uvs[0][-columns:], uvs[1][:columns])


def test_a_closed_lap_ends_at_its_full_length_not_zero():
    grid = road_grid(document(closed=True))
    last = chunk_track_uvs(grid)[-1]
    columns = grid.shape[1]
    final = last[-columns:, 0]
    assert np.all(final > grid.s[-1])
