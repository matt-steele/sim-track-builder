"""The parametric land (relief, points, curves) as the next-best height source."""

from __future__ import annotations

import numpy as np
import pytest

from stb_plus.terrain import GridField, TerrainShape, terrain_shape
from stb_plus.terrain.shape import (
    FAR_FEATURE_M,
    Ridge,
    chosen_heights,
    falloff,
    field_spacing,
    hill_heights,
    relief_heights,
    relief_octaves,
    ridge_heights,
    shape_field,
)

TERRAIN = {
    "relief": {"heightM": 8.0, "featureM": 160.0, "roughness": 0.5, "seed": 3},
    "points": [{"id": "t1", "x": 100.0, "z": -50.0, "heightM": 30.0, "radiusM": 200.0}],
    "curves": [
        {
            "id": "c1",
            "topWidthM": 20.0,
            "falloffM": 50.0,
            "points": [
                {"x": 0.0, "z": 300.0, "heightM": 10.0},
                {"x": 400.0, "z": 300.0, "heightM": 20.0},
            ],
        }
    ],
}
XZ = np.array([[-600.0, -600.0], [600.0, 600.0]])


def test_terrain_shape_reads_relief_points_and_curves() -> None:
    shape = terrain_shape(TERRAIN)
    assert shape is not None
    assert not shape.empty
    assert shape.relief == (8.0, 160.0, 0.5, 3)
    assert shape.hills.tolist() == [[100.0, -50.0, 30.0, 200.0]]
    assert shape.ridges[0].points.tolist() == [[0.0, 10.0, 300.0], [400.0, 20.0, 300.0]]
    assert (shape.ridges[0].top_width_m, shape.ridges[0].falloff_m) == (20.0, 50.0)


@pytest.mark.parametrize(
    "terrain",
    [None, {}, {"source": {"kind": "none"}}, {"relief": {"heightM": 0.0, "featureM": 50.0}},
     {"points": [], "curves": [{"id": "c", "points": []}]}],
)  # fmt: skip
def test_a_terrain_that_shapes_nothing_gives_no_shape(terrain: dict | None) -> None:
    assert terrain_shape(terrain) is None


def test_a_curve_without_shape_numbers_takes_the_defaults() -> None:
    shape = terrain_shape({"curves": [{"id": "c", "points": [{"x": 0, "z": 0, "heightM": 2}]}]})
    assert shape is not None
    assert (shape.ridges[0].top_width_m, shape.ridges[0].falloff_m) == (0.0, 60.0)
    assert TerrainShape().empty


def test_falloff_is_one_at_the_centre_and_zero_from_the_rim() -> None:
    assert falloff(np.array([0.0, 0.5, 1.0, 3.0])).tolist() == [1.0, 0.5, 0.0, 0.0]


def test_a_hill_is_its_height_at_the_point_and_gone_at_its_radius() -> None:
    hills = np.array([[100.0, -50.0, 30.0, 200.0], [100.0, -50.0, -10.0, 100.0]])
    x, z = np.array([100.0, 200.0, 300.0, 400.0]), np.full(4, -50.0)
    heights = hill_heights(hills, x, z)
    assert heights[0] == pytest.approx(20.0)  # hill and hollow add
    assert heights[1] == pytest.approx(15.0)
    assert heights[2] == 0.0
    assert heights[3] == 0.0


def test_a_ridge_holds_its_top_follows_its_heights_and_falls_off() -> None:
    ridge = Ridge(np.array([[0.0, 10.0, 0.0], [400.0, 20.0, 0.0]]), 20.0, 50.0)
    x = np.array([0.0, 200.0, 200.0, 200.0, 200.0, 500.0])
    z = np.array([0.0, 0.0, 10.0, 35.0, 60.0, 0.0])
    heights = ridge_heights(ridge, x, z)
    assert heights[:3].tolist() == pytest.approx([10.0, 15.0, 15.0])
    assert heights[3] == pytest.approx(7.5)
    assert heights[4] == 0.0
    assert heights[5] == 0.0
    spot = ridge_heights(Ridge(np.array([[0.0, 4.0, 0.0]]), 0.0, 10.0), np.zeros(1), np.zeros(1))
    assert spot[0] == pytest.approx(4.0)


def test_relief_octaves_halve_down_to_the_finest() -> None:
    assert relief_octaves(160.0, 20.0) == [160.0, 80.0, 40.0, 20.0]
    assert relief_octaves(160.0, FAR_FEATURE_M) == [160.0]
    assert len(relief_octaves(1e6, 1.0)) == 8


def test_relief_stays_within_its_height_and_follows_its_seed() -> None:
    axes = (np.arange(0.0, 800.0, 10.0), np.arange(0.0, 800.0, 10.0))
    first = relief_heights((8.0, 160.0, 0.5, 3), axes, 20.0)
    other = relief_heights((8.0, 160.0, 0.5, 4), axes, 20.0)
    assert first.shape == (80, 80)
    assert np.abs(first).max() <= 8.0
    assert np.ptp(first) > 4.0
    assert not np.array_equal(first, other)
    # Rougher relief has more fine detail: steeper from node to node.
    rough = relief_heights((8.0, 160.0, 0.9, 3), axes, 20.0)
    assert np.abs(np.diff(rough, axis=1)).mean() > np.abs(np.diff(first, axis=1)).mean()


def test_the_shape_field_covers_the_points_and_sums_every_part() -> None:
    shape = terrain_shape(TERRAIN | {"relief": {}})
    assert shape is not None
    field = shape_field(shape, XZ)
    assert field.origin_m[0] <= -600.0
    assert field.origin_m[1] <= -600.0
    at = field.bilinear(np.array([100.0, 200.0, -500.0]), np.array([-50.0, 300.0, -500.0]))
    assert at[0] == pytest.approx(30.0, abs=0.5)
    assert at[1] == pytest.approx(15.0, abs=0.5)
    assert at[2] == 0.0
    with_relief = shape_field(terrain_shape(TERRAIN), XZ)  # type: ignore[arg-type]
    assert np.abs(with_relief.values - field.values).max() > 2.0


def test_the_best_sources_present_are_chosen_and_named() -> None:
    shape = terrain_shape(TERRAIN)
    grid = GridField((0.0, 0.0), 10.0, np.zeros((3, 3)))
    assert chosen_heights((grid, grid), shape, XZ) == (grid, grid, ("heightmap", "open data"))
    assert chosen_heights((None, None), None, XZ) == (None, None, ("border heights", "flat"))
    near, far, names = chosen_heights((None, None), shape, XZ)
    assert names == ("relief, points and curves", "relief, points and curves")
    assert near is not None
    assert far is not None
    # Far out the fine relief is left out: the far field is the smoother of the two.
    assert np.abs(np.diff(far.values, axis=1)).mean() < np.abs(np.diff(near.values, axis=1)).mean()
    near, far, names = chosen_heights((grid, None), shape, XZ)
    assert near is grid
    assert far is not None
    assert names[0] == "heightmap"
    assert chosen_heights((None, None), shape, np.zeros((0, 2)))[:2] == (None, None)


def test_roughness_is_kept_within_zero_and_one() -> None:
    # Reviewer's note on PR 1: a roughness of -1 or less summed the octave weights to nothing.
    for given, kept in ((-1.0, 0.0), (5.0, 1.0), (0.3, 0.3)):
        shape = terrain_shape({"relief": TERRAIN["relief"] | {"roughness": given}})
        assert shape is not None
        assert shape.relief is not None
        assert shape.relief[2] == kept
        assert np.isfinite(shape_field(shape, XZ).values).all()


def test_points_and_curves_that_are_not_numbers_are_left_out() -> None:
    nan = float("nan")
    for key in ("heightM", "featureM", "roughness"):
        assert terrain_shape({"relief": TERRAIN["relief"] | {key: nan}}) is None
    bad_point = TERRAIN["points"][0] | {"heightM": nan}
    bad_curve = TERRAIN["curves"][0] | {"points": [{"x": 0.0, "z": float("inf"), "heightM": 1.0}]}
    shape = terrain_shape(
        {"points": [*TERRAIN["points"], bad_point], "curves": [*TERRAIN["curves"], bad_curve]}
    )
    assert shape is not None
    assert (len(shape.hills), len(shape.ridges)) == (1, 1)
    assert terrain_shape({"points": [bad_point], "curves": [bad_curve]}) is None


def test_a_very_long_track_gets_a_coarser_field_not_a_bigger_one() -> None:
    # A 40 km point-to-point: 10 m nodes would be 16 million; the field stays in bounds.
    assert field_spacing(XZ) == 10.0
    long_xz = np.array([[0.0, 0.0], [40_000.0, 40_000.0]])
    spacing = field_spacing(long_xz)
    assert spacing > 10.0
    field = shape_field(TerrainShape(hills=np.array([[0.0, 0.0, 5.0, 500.0]])), long_xz)
    assert field.values.size <= 4_100_000
    assert field.spacing_m == spacing
    assert field.bilinear(np.array([0.0]), np.array([0.0]))[0] == pytest.approx(5.0, abs=0.5)


def test_a_coarse_field_leaves_out_the_octaves_its_nodes_cannot_carry(monkeypatch) -> None:
    # Fewer nodes allowed, so the field over XZ is coarser than 10 m.
    monkeypatch.setattr("stb_plus.terrain.shape.MAX_FIELD_NODES", 2_000)
    shape = terrain_shape({"relief": TERRAIN["relief"]})
    assert shape is not None
    field = shape_field(shape, XZ)
    assert field.spacing_m > 10.0
    # The relief is what the octaves of at least two nodes give, not the 20 m ones aliased.
    rows, cols = field.values.shape
    xs = field.origin_m[0] + field.spacing_m * np.arange(cols)
    zs = -(field.origin_m[1] + field.spacing_m * np.arange(rows))
    relief = shape.relief
    assert relief is not None
    kept = relief_heights(relief, (xs, zs), 2.0 * field.spacing_m)
    np.testing.assert_allclose(field.values, kept)
    assert not np.allclose(field.values, relief_heights(relief, (xs, zs), 20.0))
