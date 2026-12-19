"""The decal atlas: pieces drawn into cells, lit, averaged down, with a matching normal map."""

import json

import numpy as np
import pytest

from stb_plus.decals import render_atlas
from stb_plus.decals.atlas import averaged, lay_cell, lit, normal_map
from stb_plus.decals.pieces import PIECES, Size, distance_to_line, patch, turned
from stb_plus.scatter.pack import DEFAULT_PACK

SIZE = Size(24.0, 3.0, 4.0)


def _recipe(pieces=("pebble", "twig", "flake", "blade")):
    """A small recipe: a 2 x 2 atlas of 32 px cells, one piece kind per cell."""
    cells = [
        {
            "piece": kind,
            "count": 3,
            "size": [0.3, 0.5],
            "width": [0.05, 0.08],
            "height": 0.1,
            "colours": [[200, 100, 50], [100, 100, 100]],
        }
        for kind in pieces
    ]
    return {
        "cellPx": 32,
        "supersample": 2,
        "seed": 1,
        "light": [-0.5, -0.5, 0.7],
        "ambient": 0.8,
        "cavity": 0.3,
        "cavityHeight": 0.05,
        "normalStrength": 2.0,
        "cells": cells,
    }


@pytest.mark.parametrize("kind", sorted(PIECES))
def test_every_piece_is_a_raised_blob_inside_its_square_patch(kind):
    shape = PIECES[kind](np.random.default_rng(2), SIZE)
    side, _, _ = patch(SIZE.length)
    assert shape.shape == (side, side)
    assert 0.0 < shape.max() <= SIZE.height + 1e-9
    assert shape.min() >= 0.0
    assert (shape > 0).sum() > 4
    assert shape[0].max() == 0.0
    assert shape[:, 0].max() == 0.0


def test_turned_rotates_and_distance_to_line_measures_along_a_polyline():
    x, y = turned(np.array([1.0]), np.array([0.0]), np.pi / 2)
    assert np.allclose([x[0], y[0]], [0.0, -1.0])
    px, py = np.meshgrid([0.0, 5.0, 10.0], [3.0], indexing="xy")
    distance, along = distance_to_line(px, py, np.array([[0.0, 0.0], [10.0, 0.0]]))
    assert np.allclose(distance, 3.0)
    assert np.allclose(along, [[0.0, 0.5, 1.0]])


def test_a_cell_holds_pieces_with_their_colours_where_the_height_is_up():
    spec = _recipe()["cells"][0]
    height, colour = lay_cell(spec, 64, np.random.default_rng(3))
    assert (height > 0).any()
    assert ((colour.sum(axis=2) > 0) == (height > 0)).all()


def test_lit_shades_by_slope_and_darkens_the_feet():
    height = np.zeros((16, 16))
    height[4:12, 4:12] = 2.0
    colour = np.ones((16, 16, 3))
    shaded = lit(height, colour, _recipe())
    assert shaded.shape == colour.shape
    flat_top = shaded[8, 8, 0]
    assert flat_top == pytest.approx(1.0)
    # Light from the upper left: the up-left slope is lit, the down-right one is not.
    assert shaded[4, 8, 0] > flat_top > shaded[11, 8, 0]
    assert shaded[0, 0, 0] < flat_top  # the bare ground's cavity shade


def test_averaged_takes_block_means_and_the_normal_map_is_flat_where_the_height_is():
    block = np.arange(16.0).reshape(4, 4)
    assert np.allclose(averaged(block, 2), [[2.5, 4.5], [10.5, 12.5]])
    flat = normal_map(np.zeros((4, 4)), 2.0)
    assert (flat == [128, 128, 255]).all() or (
        np.abs(flat.astype(int) - [128, 128, 255]).max() <= 1
    )
    ramp = normal_map(np.tile(np.arange(8.0), (8, 1)), 1.0)
    assert (
        ramp[4, 4, 0] < 128
    )  # rising to the right tilts the normal left (DirectX: red below half)


def test_the_atlas_is_rgba_and_normals_with_soft_alpha_and_no_dark_halo():
    atlas = render_atlas(_recipe(), 2, 2)
    assert atlas.colour.shape == (64, 64, 4)
    assert atlas.normal.shape == (64, 64, 3)
    alpha = atlas.colour[..., 3]
    assert 0 < (alpha > 0).mean() < 1
    assert ((alpha > 0) & (alpha < 255)).any()
    bare = atlas.colour[alpha == 0][:, :3]
    assert bare.min() > 0  # empty texels carry the mean colour, not black
    assert np.array_equal(atlas.colour, render_atlas(_recipe(), 2, 2).colour)


def test_a_recipe_with_the_wrong_cell_count_is_refused():
    with pytest.raises(ValueError, match="cells"):
        render_atlas(_recipe(("pebble",)), 2, 2)


@pytest.mark.parametrize("name", ["desert", "temperate"])
def test_the_shipped_recipes_fill_their_atlas_grid(name):
    manifest = json.loads((DEFAULT_PACK.parent / f"tier2_scatter_{name}/pack.json").read_text())
    rules = manifest["scatter"]["decals"]
    assert len(manifest["decalAtlas"]["cells"]) == rules["columns"] * rules["rows"]
