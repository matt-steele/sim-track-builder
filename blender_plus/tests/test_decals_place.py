"""Where decals lie: round footprints, on open level ground, deterministic, capped."""

import numpy as np

from decal_builders import PEBBLES, decal_settings, footprints
from scatter_site import site
from stb_plus.decals import place_decals
from stb_plus.decals.place import empty_placement, footprint_cells, on_open_ground
from stb_plus.scatter import DecalKind


def test_footprint_cells_are_the_distinct_cell_centres_sorted():
    points = np.array([[0.1, 0.1], [0.2, 0.3], [1.2, 0.1]])
    assert np.allclose(footprint_cells(points, 0.5), [[0.25, 0.25], [1.25, 0.25]])
    assert footprint_cells(np.zeros((0, 2)), 0.5).shape == (0, 2)


def test_decals_lie_within_reach_of_the_footprints_and_draw_their_rules_cells():
    settings = decal_settings()
    placed = place_decals(settings, footprints(), site())
    assert len(placed) > 20
    centres = footprint_cells(footprints()["rock"], settings.cell_m)
    nearest = np.linalg.norm(placed.positions[:, None] - centres[None], axis=2).min(axis=1)
    assert nearest.max() <= PEBBLES.reach_m + 1e-9
    assert set(placed.cell) <= set(PEBBLES.cells)
    assert set(placed.stamp) == {0}
    assert placed.size.min() >= PEBBLES.size_m[0]
    assert placed.size.max() <= PEBBLES.size_m[1]


def test_the_same_seed_gives_the_same_decals_and_density_thins_them():
    a = place_decals(decal_settings(), footprints(), site())
    b = place_decals(decal_settings(), footprints(), site())
    assert np.array_equal(a.positions, b.positions)
    half = place_decals(decal_settings(), footprints(), site(), density_scale=0.5)
    assert 0 < len(half) < len(a)
    assert len(place_decals(decal_settings(), footprints(), site(), density_scale=0.0)) == 0


def test_kinds_without_footprints_place_nothing():
    other = DecalKind("shrub", (0,), 4.0, 1.0, (0.3, 0.5))
    assert len(place_decals(decal_settings(other), footprints(), site())) == 0


def test_nothing_lies_on_the_road_off_the_ground_or_on_a_steep_bank():
    # On the road (z within 5 m of 0), off the ground (x past 100), on the 45 degree bank.
    for x, z in ((0.0, 0.0), (150.0, 30.0), (80.0, 80.0)):
        assert len(place_decals(decal_settings(), footprints(x, z), site())) == 0
    on_road = place_decals(decal_settings(), footprints(0.0, 8.0), site())
    assert len(on_road) > 0
    assert (np.abs(on_road.positions[:, 1]) > 5.0).all()


def test_over_the_cap_an_even_share_is_kept():
    capped = place_decals(decal_settings(max_count=10), footprints(), site())
    assert len(capped) == 10


def test_on_open_ground_marks_decals_by_ground_slope_and_keepout():
    placed = place_decals(decal_settings(), footprints(), site())
    flat = on_open_ground(placed, site().ground, site().keepout, 35.0)
    assert flat.all()
    assert len(empty_placement()) == 0
