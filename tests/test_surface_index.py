"""Height queries on triangles."""

import numpy as np
import pytest

from stb_plus.core.surface_index import SurfaceIndex, triangles_of

SLOPE = np.array(
    [[[0, 0, 0], [10, 1, 0], [10, 1, 10]], [[0, 0, 0], [10, 1, 10], [0, 0, 10]]], float
)


def test_hit_interpolates_height_and_returns_an_up_normal():
    hit = SurfaceIndex(SLOPE).hit(5.0, 5.0)
    assert hit is not None
    assert hit.position[1] == pytest.approx(0.5)
    assert hit.normal[1] > 0
    assert np.linalg.norm(hit.normal) == pytest.approx(1.0)


def test_downward_wound_triangles_still_give_an_up_normal():
    flipped = SLOPE[:, ::-1, :]
    hit = SurfaceIndex(flipped).hit(5.0, 5.0)
    assert hit is not None
    assert hit.normal[1] > 0


def test_miss_outside_and_on_vertical_triangles():
    assert SurfaceIndex(SLOPE).hit(20.0, 5.0) is None
    wall = np.array([[[0, 0, 0], [0, 5, 0], [0, 0, 5]]], float)
    assert SurfaceIndex(wall).hit(0.0, 1.0) is None


def test_overlap_returns_the_highest_surface():
    low = SLOPE.copy()
    high = SLOPE.copy()
    high[:, :, 1] += 5
    hit = SurfaceIndex(np.concatenate([low, high])).hit(2.0, 2.0)
    assert hit is not None
    assert hit.position[1] == pytest.approx(5.2)


def test_overlap_with_an_expected_height_returns_the_nearest_surface():
    # A bridge deck 8.6 m over a road: each query keeps to its own level (T-69).
    high = SLOPE.copy()
    high[:, :, 1] += 8.6
    index = SurfaceIndex(np.concatenate([SLOPE, high]))
    below, above = index.hit(2.0, 2.0, near_y=0.5), index.hit(2.0, 2.0, near_y=8.0)
    assert below is not None
    assert above is not None
    assert below.position[1] == pytest.approx(0.2)
    assert above.position[1] == pytest.approx(8.8)
    assert index.hit(20.0, 2.0, near_y=0.0) is None


def test_triangles_of_gathers_corners_by_index():
    positions = np.array([[0, 0, 0], [1, 0, 0], [1, 0, 1], [0, 0, 1]], float)
    triangles = triangles_of(positions, np.array([0, 1, 2, 0, 2, 3], np.uint16))
    assert triangles.shape == (2, 3, 3)
    assert triangles[1].tolist() == [[0, 0, 0], [1, 0, 1], [0, 0, 1]]


def reference_hit(triangles, x, z, near_y=None):
    """The per-point answer the batch must reproduce: the highest hit (or the nearest
    `near_y`), first among equals."""
    best = None
    for corners in triangles:
        a, b, c = corners
        det = (b[2] - c[2]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[2] - c[2])
        if abs(det) < 1e-12:
            continue
        wa = ((b[2] - c[2]) * (x - c[0]) + (c[0] - b[0]) * (z - c[2])) / det
        wb = ((c[2] - a[2]) * (x - c[0]) + (a[0] - c[0]) * (z - c[2])) / det
        wc = 1.0 - wa - wb
        if min(wa, wb, wc) < -1e-9:
            continue
        point = wa * a + wb * b + wc * c
        if near_y is None:
            better = best is None or point[1] > best[1]
        else:
            better = best is None or abs(point[1] - near_y) < abs(best[1] - near_y)
        if better:
            best = point
    return best


def test_hits_match_the_per_point_answer_exactly(monkeypatch):
    # T-72: the batch gives the same heights, bit for bit, as testing each triangle in
    # turn, including on shared edges and corners and over stacked duplicates.
    rng = np.random.default_rng(7)
    soup = rng.uniform(0, 30, (120, 3, 3))
    soup[:, :, 1] = rng.integers(0, 3, (120, 3))
    triangles = np.concatenate([soup, soup[:20]])
    x = np.r_[rng.uniform(-5, 35, 600), soup[:, :, 0].ravel()]
    z = np.r_[rng.uniform(-5, 35, 600), soup[:, :, 2].ravel()]
    monkeypatch.setattr("stb_plus.core.surface_index.BATCH_POINTS", 97)
    near = rng.uniform(-1, 4, len(x))
    index = SurfaceIndex(triangles)
    for wanted in (None, near):
        hits = index.hits(x, z, wanted)
        for i in range(len(x)):
            expected = reference_hit(triangles, x[i], z[i], None if wanted is None else near[i])
            if expected is None:
                assert not hits.found[i]
            else:
                assert hits.position[i].tolist() == expected.tolist()
                assert hits.height[i] == expected[1]


def test_equal_heights_keep_the_first_triangles_normal():
    tilted = np.array([[[0, 0, 0], [10, 0, 0], [0, 0, 10]]], float)
    raised = tilted.copy()
    raised[0, 1, 1] = 1.0  # same height at (0, 0), different slope
    hits = SurfaceIndex(np.concatenate([tilted, raised])).hits(np.array([0.0]), np.array([0.0]))
    assert hits.normal[0].tolist() == [0.0, 1.0, 0.0]


def test_hits_on_no_triangles_or_no_points():
    empty = SurfaceIndex(np.zeros((0, 3, 3)))
    assert not empty.hits(np.array([1.0]), np.array([1.0])).found.any()
    assert empty.hit(1.0, 1.0) is None
    assert SurfaceIndex(SLOPE).hits(np.zeros(0), np.zeros(0)).position.shape == (0, 3)
