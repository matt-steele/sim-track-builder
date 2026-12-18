"""Pockets of a concave border, filled by ear clipping (reviewer's note on #31; FR-18)."""

import numpy as np

from stb_plus.build.terrain_check import inside_loop
from stb_plus.terrain import (
    TerrainOptions,
    TerrainSources,
    build_terrain,
    convex_hull,
    ground_border,
    outside_distance,
)
from stb_plus.terrain.pockets import ear_clip, hull_gap, pocket_triangles
from terrain_builders import sheet

U_LOOP = np.array(
    [[0, 0], [4, 0], [4, 4], [3, 4], [3, 1], [1, 1], [1, 4], [0, 4]], dtype=np.float64
)
"""A U opening north, anticlockwise in plan (east, north)."""


def areas(points, triangles):
    a, b, c = (points[triangles[:, k]] for k in range(3))
    return ((b - a)[:, 0] * (c - a)[:, 1] - (b - a)[:, 1] * (c - a)[:, 0]) / 2.0


def test_hull_gap_is_zero_on_the_hull_and_positive_in_the_bay():
    gap = hull_gap(U_LOOP, convex_hull(U_LOOP))
    assert np.allclose(gap[[0, 1, 2, 3, 6, 7]], 0.0)
    assert np.allclose(gap[[4, 5]], 1.0)  # nearest hull edges are the sides


def test_pockets_fill_the_bay_exactly_and_face_up():
    on = hull_gap(U_LOOP, convex_hull(U_LOOP)) < 1e-6
    triangles = pocket_triangles(U_LOOP, on)
    assert (areas(U_LOOP, triangles) > 0.0).all()
    assert areas(U_LOOP, triangles).sum() == 6.0  # the 2 x 3 bay
    square = U_LOOP[[0, 1, 2, 7]]
    assert pocket_triangles(square, np.ones(4, dtype=bool)).shape == (0, 3)


def test_ear_clip_turns_a_clockwise_polygon_and_fans_what_has_no_ear():
    clockwise = U_LOOP[::-1]
    triangles = ear_clip(clockwise)
    assert len(triangles) == len(U_LOOP) - 2
    assert (areas(clockwise, triangles) > 0.0).all()
    assert areas(clockwise, triangles).sum() == 10.0
    line = np.array([[0.0, 0.0], [1.0, 0.0], [2.0, 0.0], [3.0, 0.0]])
    assert ear_clip(line).tolist() == [[0, 1, 2], [0, 2, 3]]


def test_a_u_shaped_ground_gets_terrain_with_no_folds_or_overlaps():
    positions, triangles = sheet((0.0, 200.0, 0.0, 200.0), 20)
    centres = positions[triangles].mean(axis=1)
    bay = (centres[:, 0] > 40.0) & (centres[:, 0] < 160.0) & (centres[:, 2] < 160.0)
    options, none = TerrainOptions(reach_m=300.0), TerrainSources()
    u_shape = build_terrain([(positions, triangles[~bay])], none, options)
    full = build_terrain([(positions, triangles)], none, options)

    def plan_areas(build):
        a, b, c = (build.positions[build.triangles[:, k]] for k in range(3))
        return np.cross(b - a, c - a)[:, 1] / 2.0

    folded = plan_areas(u_shape)
    assert (folded > 0.0).all()
    # Same ground round it, plus exactly the 120 x 160 m bay: nothing doubled, no gap.
    assert np.isclose(folded.sum() - plan_areas(full).sum(), 120.0 * 160.0)


def test_the_overlap_check_accepts_a_concave_grounds_bay_fill():
    # The export's overlap check (terrain over the ground) on a U-shaped ground: the
    # bay's fill lies inside the hull but outside the ground, so nothing is flagged.
    positions, triangles = sheet((0.0, 60.0, 0.0, 60.0), 6)
    centres = positions[triangles].mean(axis=1)
    bay = (centres[:, 0] > 20.0) & (centres[:, 0] < 40.0) & (centres[:, 2] < 40.0)
    ground = [(positions, triangles[~bay])]
    build = build_terrain(ground, TerrainSources(), TerrainOptions(reach_m=100.0))
    middle = build.positions[build.triangles].mean(axis=1)
    border = ground_border(ground)
    assert not inside_loop(border[:, [0, 2]], middle[:, [0, 2]]).any()
    hull = convex_hull(np.c_[border[:, 0], -border[:, 2]])
    assert (outside_distance(hull, middle[:, 0], middle[:, 2]) == 0.0).sum() > 0  # the bay
    # And a point inside the ground is caught.
    assert inside_loop(border[:, [0, 2]], np.array([[10.0, 10.0], [30.0, 10.0]])).tolist() == [
        True,
        False,
    ]
