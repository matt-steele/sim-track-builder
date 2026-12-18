"""Rule-based, seed-deterministic placement on the built ground (T-39; FR-8)."""

from dataclasses import replace

import numpy as np
import pytest

from scatter_site import grid_triangles, rule, settings, site
from stb_plus.scatter import BandMix, GroundProbe, place
from stb_plus.scatter.place import candidates, footprint, place_rule


def test_the_same_seed_and_inputs_place_the_same_scatter():
    first = place(settings(), site())[0]
    second = place(settings(), site())[0]
    assert len(first.positions) > 100
    np.testing.assert_array_equal(first.positions, second.positions)
    np.testing.assert_array_equal(first.yaw, second.yaw)
    other = place(settings(seed=8), site())[0]
    assert not np.array_equal(first.positions[:10], other.positions[:10])


def test_a_density_scale_keeps_a_share_of_the_same_placements():
    full = place(settings(), site())[0]
    half = place(settings(), site(), 0.5)[0]
    assert abs(len(half.positions) / len(full.positions) - 0.5) < 0.1
    # Thinning drops placements and never moves one: the half is a subset of the whole.
    kept = {tuple(row) for row in full.positions.tolist()}
    assert all(tuple(row) in kept for row in half.positions.tolist())
    assert len(place_rule(rule(), settings(), site(), 1.0).positions) == len(full.positions)


def test_a_density_scale_thins_a_rule_following_the_bands_too():
    follow = rule(in_bands=True, species=("pine", "broadleaf"), density_per_ha=800.0, variants=2)
    banded = _banded(800.0, [0.5, 0.5, 0.0, 0.0])
    full = len(place_rule(follow, settings(), banded).positions)
    quarter = len(place_rule(follow, settings(), banded, 0.25).positions)
    assert abs(quarter / full - 0.25) < 0.1


def test_candidates_hit_the_rule_density():
    found = candidates(rule(density_per_ha=100.0), settings(), site().edges)
    # Tiles reach ~60 m plus a tile each side of a 200 m road: tens of hectares.
    assert 400 < len(found) < 1200
    assert len(candidates(rule(density_per_ha=0.0), settings(), site().edges)) == 0
    assert len(candidates(rule(), settings(), np.zeros((0, 2)))) == 0
    sparse = candidates(rule(density_per_ha=0.5), settings(), site().edges)
    assert 0 < len(sparse) < 40


def test_a_tile_yields_the_same_candidates_when_the_road_grows():
    edges = site().edges
    short = candidates(rule(), settings(), edges[edges[:, 0] < 0])
    long = candidates(rule(), settings(), edges)
    near_start = short[(short[:, 0] < -60) & (short[:, 0] > -100)]
    assert len(near_start)
    assert {tuple(p) for p in near_start[:, 0:2]} <= {tuple(p) for p in long[:, 0:2]}


def test_nothing_stands_on_the_road_the_run_off_or_too_close_to_the_wall():
    placed = place(settings(), site())[0]
    x, z = placed.positions[:, 0], placed.positions[:, 2]
    assert (np.abs(z) >= 5.0 + 0.5 + 1.0 - 1e-9).all()
    assert not ((x > -1.5) & (x < 21.5) & (z > 3.5) & (z < 16.5)).any()
    assert (np.abs(z - 40.0) >= 1.5 - 0.01).all()  # wall points are 0.2 m apart
    assert not site().keepout.probe(x, z).hit.any()


def test_distance_band_is_kept():
    placed = place_rule(rule(edge_m=(10.0, 20.0)), settings(), site())
    gap = np.abs(placed.positions[:, 2]) - 5.0
    assert gap.min() >= 10.0 - 1e-9
    assert gap.max() <= 20.0 + 1e-9


def test_steep_ground_is_left_bare_and_instances_sit_at_their_lowest_ground():
    placed = place_rule(rule(max_slope_deg=30.0), settings(), site())
    x, z = placed.positions[:, 0], placed.positions[:, 2]
    assert not ((x > 61) & (z > 61)).any()
    steep_ok = place_rule(rule(max_slope_deg=50.0, sink_m=0.0), settings(), site())
    on_bank = (steep_ok.positions[:, 0] > 62) & (steep_ok.positions[:, 2] > 62)
    assert on_bank.any()
    centre = site().ground.probe(steep_ok.positions[:, 0], steep_ok.positions[:, 2]).height
    assert (steep_ok.positions[:, 1] <= centre + 1e-9).all()
    assert (steep_ok.positions[on_bank, 1] < centre[on_bank] - 0.5).all()


def test_land_cover_classes_filter_and_unknown_cover_allows_all():
    def classes_at(x, z):
        return np.where(x < 0, 20, 50).astype(np.uint8)

    shrubland = place_rule(rule(classes=frozenset({20})), settings(), site(classes_at))
    assert (shrubland.positions[:, 0] < 0).all()
    anywhere = place_rule(rule(classes=frozenset({20})), settings(), site())
    assert (anywhere.positions[:, 0] > 0).any()


def test_chunks_follow_the_nearest_edge_and_a_rule_may_set_its_own():
    placed = place_rule(rule(), settings(chunk_m=50.0), site())
    expected = np.floor((placed.positions[:, 0] + 100.0) / 50.0)
    assert (np.abs(placed.chunk - expected) <= 1).all()
    assert set(placed.chunk.tolist()) == {0, 1, 2, 3}
    short = place_rule(rule(chunk_m=25.0), settings(chunk_m=50.0), site())
    assert short.chunk.max() == 7


def test_footprint_needs_ground_everywhere_and_no_keep_out():
    points = np.array([[0.0, 30.0], [0.0, 5.8], [99.8, 30.0]])
    base, allowed = footprint(site(), points, np.array([1.0, 1.0, 1.0]), 30.0)
    assert allowed.tolist() == [True, False, False]
    assert base[0] == pytest.approx(0.0)


def test_a_big_footprint_finds_a_narrow_strip_between_its_old_ring_points():
    # A 2 m strip 2-4 m off a 6 m footprint's centre passes between six ring points
    # (at 0 and +-5.2 m); the spaced rings find it, as a tree must find a service road.
    strip = grid_triangles((-50, 50), (32, 34), 2.0)
    narrow = replace(site(), keepout=GroundProbe(strip))
    points = np.array([[0.0, 30.0], [0.0, 20.0]])
    _, allowed = footprint(narrow, points, np.array([6.0, 6.0]), 30.0)
    assert allowed.tolist() == [False, True]
    _, none = footprint(narrow, np.zeros((0, 2)), np.zeros(0), 30.0)
    assert none.tolist() == []


def test_scale_and_variant_draws_stay_in_range():
    placed = place_rule(rule(scale=(0.5, 2.0), variants=3), settings(), site())
    assert placed.scale.min() >= 0.5
    assert placed.scale.max() <= 2.0
    assert set(placed.variant.tolist()) == {0, 1, 2}
    assert (placed.yaw >= 0).all()
    assert (placed.yaw < 2 * np.pi).all()
    assert replace(placed.rule, kind="x").kind == "x"


def test_class_weights_scale_the_density_on_each_class():
    def classes_at(x, z):
        return np.where(x < 0, 20, 60).astype(np.uint8)

    weights = ((20, 2.0), (60, 0.5))
    weighted = place_rule(rule(class_weights=weights), settings(), site(classes_at))
    west = (weighted.positions[:, 0] < 0).sum()
    east = (weighted.positions[:, 0] >= 0).sum()
    # Four times as dense in the west, give or take the run-off patch in the east.
    assert 3.0 < west / east < 6.0
    # Without land cover the weights do nothing: the plain density everywhere.
    plain = place_rule(rule(), settings(), site())
    unweighted = place_rule(rule(class_weights=weights), settings(), site())
    np.testing.assert_array_equal(plain.positions, unweighted.positions)
    # A class with no weight grows nothing.
    none = place_rule(rule(class_weights=((30, 1.0),)), settings(), site(classes_at))
    assert len(none.positions) == 0


def test_each_variant_keeps_its_own_footprint():
    small, large = 0.1, 150.0
    placed = place_rule(rule(radii=(small, large)), settings(), site())
    # The large variant's 150 m footprint never fits on the 200 m site.
    assert set(placed.variant.tolist()) == {0}
    assert rule(radii=(small, large), radius_m=0.5).radius_of(np.array([0, 1])).tolist() == [
        0.5,
        150.0,
    ]


def test_band_rules_stand_only_in_the_bands_and_nowhere_without_them():
    # A band on the +z side (edge points from index 201 on), 10 to 30 m out, x below 0.
    def in_band(edge, distance):
        return (edge > 200) & (distance >= 10.0) & (distance <= 30.0) & (edge < 301)

    banded = replace(site(), in_band=in_band)
    placed = place_rule(rule(in_bands=True), settings(), banded)
    assert len(placed.positions)
    x, z = placed.positions[:, 0], placed.positions[:, 2]
    assert (z > 0).all()
    assert (x < 0.5).all()
    assert ((z - 5.0 >= 10.0 - 1e-9) & (z - 5.0 <= 30.0 + 1e-9)).all()
    assert len(place_rule(rule(in_bands=True), settings(), site()).positions) == 0
    # Other rules ignore the bands.
    assert (place_rule(rule(), settings(), banded).positions[:, 2] < 0).any()


def _banded(density, mix):
    """The +z side as one band 10 to 30 m out, with `density` and the species `mix`."""

    def in_band(edge, distance):
        return (edge > 200) & (distance >= 10.0) & (distance <= 30.0)

    def band_mix(edge, distance):
        there = in_band(edge, distance)
        return BandMix(np.where(there, density, 0.0), np.where(there[:, None], mix, 0.0))

    return replace(site(), in_band=in_band, band_mix=band_mix)


def test_a_rule_following_the_bands_thins_to_their_density_and_species_share():
    species = ("pine", "broadleaf")
    follow = rule(in_bands=True, species=species, density_per_ha=800.0, variants=2)
    full = _banded(800.0, [0.5, 0.5, 0.0, 0.0])
    half = _banded(400.0, [0.5, 0.5, 0.0, 0.0])
    sparse = _banded(800.0, [0.25, 0.25, 0.0, 0.0])
    many = len(place_rule(follow, settings(), full).positions)
    assert many
    assert abs(len(place_rule(follow, settings(), half).positions) / many - 0.5) < 0.12
    assert abs(len(place_rule(follow, settings(), sparse).positions) / many - 0.5) < 0.12
    # A gain scales the density up to the rule's ceiling.
    gained = replace(follow, band_gain=2.0)
    assert len(place_rule(gained, settings(), half).positions) > len(
        place_rule(follow, settings(), half).positions
    )


def test_a_rule_following_the_bands_picks_variants_by_the_mix():
    follow = rule(in_bands=True, species=("pine", "broadleaf"), density_per_ha=800.0)
    pines = place_rule(follow, settings(), _banded(800.0, [0.0, 1.0, 0.0, 0.0]))
    assert len(pines.variant)
    assert set(pines.variant.tolist()) == {0}
    broad = place_rule(follow, settings(), _banded(800.0, [1.0, 0.0, 0.0, 0.0]))
    assert set(broad.variant.tolist()) == {1}


def test_a_band_denser_than_the_rules_ceiling_is_clamped_to_it():
    follow = rule(in_bands=True, species=("pine", "broadleaf"), density_per_ha=400.0)
    at_ceiling = _banded(400.0, [0.5, 0.5, 0.0, 0.0])
    far_over = _banded(4000.0, [0.5, 0.5, 0.0, 0.0])
    a = len(place_rule(follow, settings(), at_ceiling).positions)
    b = len(place_rule(follow, settings(), far_over).positions)
    assert a > 0
    assert abs(b / a - 1.0) < 0.05
