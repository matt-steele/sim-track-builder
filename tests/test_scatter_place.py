"""Rule-based, seed-deterministic placement on the built ground (T-39; FR-8)."""

from dataclasses import replace

import numpy as np
import pytest

from scatter_site import rule, settings, site
from stb_plus.scatter import place
from stb_plus.scatter.place import candidates, footprint, place_rule


def test_the_same_seed_and_inputs_place_the_same_scatter():
    first = place(settings(), site())[0]
    second = place(settings(), site())[0]
    assert len(first.positions) > 100
    np.testing.assert_array_equal(first.positions, second.positions)
    np.testing.assert_array_equal(first.yaw, second.yaw)
    other = place(settings(seed=8), site())[0]
    assert not np.array_equal(first.positions[:10], other.positions[:10])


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


def test_scale_and_variant_draws_stay_in_range():
    placed = place_rule(rule(scale=(0.5, 2.0), variants=3), settings(), site())
    assert placed.scale.min() >= 0.5
    assert placed.scale.max() <= 2.0
    assert set(placed.variant.tolist()) == {0, 1, 2}
    assert (placed.yaw >= 0).all()
    assert (placed.yaw < 2 * np.pi).all()
    assert replace(placed.rule, kind="x").kind == "x"
