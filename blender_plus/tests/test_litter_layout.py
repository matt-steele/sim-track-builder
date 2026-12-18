"""The pieces lie on the ground at their density and size, wrap, and repeat by seed."""

from __future__ import annotations

import numpy as np

from stb_plus.litter import LitterRecipe, Piece, Relief, litter_mesh
from stb_plus.litter.layout import Placed, drift, placed, turn_matrix, wrapped

STONE = Piece("stone", 400.0, (0.01, 0.02), ((100, 80, 60), (140, 120, 90)))
FLAKE = Piece("flake", 50.0, (0.02, 0.04), ((150, 120, 80),), patch=0.8)
RECIPE = LitterRecipe("scan", 1.0, 64, 5, 0.0, pieces=(STONE, FLAKE))
FLAT = Relief(np.zeros((8, 8)), 1.0)


def test_pieces_lie_at_their_density_and_size() -> None:
    where = placed(STONE, 2.0, np.random.default_rng(0))
    assert 1400 < len(where.xy) < 1800
    assert where.size.min() >= 0.01
    assert where.size.max() <= 0.02
    assert np.allclose(np.einsum("kij,kil->kjl", where.turn, where.turn), np.eye(3), atol=1e-9)


def test_a_gathered_kind_drifts_where_its_field_is_high() -> None:
    rng = np.random.default_rng(1)
    field = drift(np.random.default_rng(2).random((500, 2)), 1.0, rng)
    assert field.min() >= 0.0
    assert field.max() <= 1.0


def test_a_turn_keeps_lengths_and_lean_tilts_up() -> None:
    turn = turn_matrix(0.5, 0.3, 1.0)
    assert np.allclose(turn @ turn.T, np.eye(3))
    assert abs((turn @ [0, 0, 1])[2] - np.cos(0.3)) < 1e-9


def test_a_piece_near_an_edge_is_copied_to_the_far_side() -> None:
    where = Placed(np.array([[0.01, 0.5]]), np.array([0.02]), np.eye(3)[None], np.array([0]))
    copies = wrapped(where, 1.0)
    assert sorted(copies.xy[:, 0].round(2).tolist()) == [0.01, 1.01]


def test_the_layer_mesh_is_coloured_and_repeats_by_seed() -> None:
    mesh = litter_mesh(RECIPE, FLAT)
    again = litter_mesh(RECIPE, FLAT)
    assert np.array_equal(mesh.corners, again.corners)
    assert mesh.colours.dtype == np.uint8
    assert len(mesh.colours) == len(mesh.corners)
    assert mesh.faces.max() == len(mesh.corners) - 1
    assert mesh.corners[:, 2].min() < 0.0 < mesh.corners[:, 2].max()


def test_a_recipe_with_no_pieces_lays_an_empty_mesh() -> None:
    mesh = litter_mesh(LitterRecipe("scan", 1.0, 64, 5, 0.0), FLAT)
    assert mesh.corners.shape == (0, 3)
    assert mesh.faces.shape == (0, 3)
