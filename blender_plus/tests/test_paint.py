"""Pack texture recipes (T-35; FR-9, NFR-5): paint, chain link, shrink and the manifest form."""

from pathlib import Path

import numpy as np
import pytest

from stb_plus.core import TextureRecipe, build_texture, decode_dds, load_pack, recipe_from
from stb_plus.core.paint import (
    ChainLink,
    Paint,
    apply_paint,
    band_rows,
    chain_link_alpha,
    even_out,
    paint_from,
    renormalise,
    shrink,
)
from test_png import encode

EDGES = Path(__file__).resolve().parents[1] / "assets" / "packs" / "tier2_edges"
RED, WHITE = (200, 30, 20), (230, 230, 230)


def test_band_rows_split_by_share_and_repeat():
    rows = band_rows(8, ((1.0, RED), (1.0, WHITE)), repeat=1)
    assert (rows[:4] == RED).all()
    assert (rows[4:] == WHITE).all()
    rows = band_rows(8, ((1.0, RED), (3.0, WHITE)), repeat=2)
    assert [tuple(r) == RED for r in rows] == [True, False, False, False] * 2


def test_paint_keeps_grain_round_the_band_colour():
    rng = np.random.default_rng(3)
    photo = rng.integers(60, 200, size=(16, 16, 3)).astype(np.uint8)
    painted = apply_paint(photo, Paint(((1.0, RED), (1.0, WHITE)), contrast=0.5))
    assert painted.shape == (16, 16, 3)
    # The mean of each half lands near its colour; the grain still varies.
    assert np.allclose(painted[:8].reshape(-1, 3).mean(axis=0), RED, atol=6)
    assert np.allclose(painted[8:].reshape(-1, 3).mean(axis=0), WHITE, atol=6)
    assert painted[8:, :, 0].std() > 1.0
    flat = apply_paint(photo, Paint(((1.0, RED),), contrast=0.0))
    assert (flat == RED).all()
    with pytest.raises(ValueError, match="black"):
        apply_paint(np.zeros((4, 4, 3), dtype=np.uint8), Paint(((1.0, RED),)))


def test_chain_link_alpha_is_diamond_wire_that_tiles():
    alpha = chain_link_alpha(32, 32, ChainLink(cells=4, wire=0.2))
    assert set(np.unique(alpha)) == {0, 255}
    assert 0.1 < (alpha == 255).mean() < 0.6
    # Tiles: the image repeats when shifted by one cell.
    assert (np.roll(alpha, 8, axis=1) == alpha).all()
    assert (np.roll(alpha, 8, axis=0) == alpha).all()
    meshed = apply_paint(
        np.full((32, 32, 3), 100, np.uint8), Paint(((1.0, WHITE),), mesh=ChainLink(4, 0.2))
    )
    assert meshed.shape == (32, 32, 4)
    assert (meshed[:, :, 3] == alpha).all()


def test_shrink_box_averages_and_refuses_odd_sizes():
    pixels = np.zeros((4, 4, 3), dtype=np.uint8)
    pixels[:2, :2] = 200
    assert (shrink(pixels, 2)[:, :, 0] == [[200, 0], [0, 0]]).all()
    assert shrink(pixels, 1)[0, 0, 0] == 50
    with pytest.raises(ValueError, match="cannot shrink"):
        shrink(pixels, 3)
    with pytest.raises(ValueError, match="cannot shrink"):
        shrink(np.zeros((4, 2, 3), dtype=np.uint8), 2)


def test_recipe_and_paint_read_their_manifest_form():
    entry = {
        "format": "BC3",
        "sidePx": 512,
        "paint": {"bands": [[1, [1, 2, 3]]], "repeat": 2, "chainLink": {"cells": 4, "wire": 0.1}},
    }
    recipe = recipe_from(entry)
    assert recipe == TextureRecipe(
        "BC3", None, 512, Paint(((1.0, (1, 2, 3)),), 2, 1.0, ChainLink(4, 0.1))
    )
    assert recipe_from({"format": "BC1", "meanLuma": 90}) == TextureRecipe("BC1", 90)
    assert recipe_from({"format": "BC1", "evenPx": 32}).even_px == 32
    with pytest.raises(ValueError, match="positive shares"):
        paint_from({"bands": []})
    with pytest.raises(ValueError, match="positive shares"):
        paint_from({"bands": [[0, [1, 2, 3]]]})
    with pytest.raises(ValueError, match="not an RGB"):
        paint_from({"bands": [[1, [1, 2, 300]]]})


def test_build_texture_paints_and_shrinks():
    photo = np.full((8, 8, 3), 120)
    recipe = TextureRecipe("BC3", side=4, paint=Paint(((1.0, WHITE),), mesh=ChainLink(1, 0.5)))
    data, gain = build_texture(encode(photo, [0] * 8), recipe)
    level = decode_dds(data)[0]
    assert gain == 1.0
    assert level.shape == (4, 4, 4)
    assert set(np.unique(level[:, :, 3])) <= {0, 255}


def test_the_edges_pack_has_every_role_it_draws_with():
    pack = load_pack(EDGES)
    assert pack.licence == "CC0-1.0"
    roles = {"kerb", "concrete", "steel", "tyres"}
    drawn = {"crash", "standoff", "crashAd", "urethane"}  # drawn, not downloaded
    assert set(pack.textures) == roles | {f"{r}Normal" for r in roles} | {"fence"} | drawn
    fence = decode_dds(pack.textures["fence"].data)[0]
    assert 0.05 < (fence[:, :, 3] > 127).mean() < 0.5  # mostly holes


def test_even_out_removes_broad_patches_and_keeps_grain():
    # A tile with one broad bright blob and a fine checker of grain.
    rows, cols = np.mgrid[0:64, 0:64]
    blob = 60.0 * np.exp(-((rows - 32.0) ** 2 + (cols - 32.0) ** 2) / 200.0)
    grain = 10.0 * ((rows + cols) % 2)
    photo = np.clip(100.0 + blob + grain, 0, 255).astype(np.uint8)[:, :, None].repeat(3, axis=2)
    even = even_out(photo, 4.0).astype(np.float64)
    # The blob's centre comes down to the mean, while the checker survives.
    assert abs(even[28:36, 28:36].mean() - even.mean()) < 8.0
    assert abs(photo[28:36, 28:36].astype(np.float64).mean() - photo.mean()) > 20.0
    assert even[0::2, 0::2].mean() < even[0::2, 1::2].mean() - 4.0
    with pytest.raises(ValueError, match="positive"):
        even_out(photo, 0.0)
    with pytest.raises(ValueError, match="black"):
        even_out(np.zeros((4, 4, 3), np.uint8), 2.0)


def test_build_texture_evens_out_before_levelling():
    rows, cols = np.mgrid[0:16, 0:16]
    blob = 80.0 * np.exp(-((rows - 8.0) ** 2 + (cols - 8.0) ** 2) / 20.0)
    photo = (80.0 + blob).astype(np.uint8)[:, :, None].repeat(3, axis=2)
    plain, _ = build_texture(encode(photo, [0] * 16), TextureRecipe("BC1", 100))
    even, _ = build_texture(encode(photo, [0] * 16), TextureRecipe("BC1", 100, even_px=2.0))
    spread = [decode_dds(data)[0][:, :, :3].astype(np.float64).std() for data in (plain, even)]
    assert spread[1] < spread[0] / 2.0


def test_renormalise_restores_unit_length_after_a_box_average():
    # T-63: averaging two tilted normals gives a short vector; it comes back unit length.
    tilted = np.array([[[218, 128, 218], [38, 128, 218]]], dtype=np.uint8)
    averaged = shrink(np.repeat(tilted, 2, axis=0), 1)
    fixed = renormalise(averaged).astype(np.float64) / 127.5 - 1.0
    assert np.linalg.norm(fixed[0, 0]) == pytest.approx(1.0, abs=0.02)
    assert np.linalg.norm(averaged[0, 0] / 127.5 - 1.0) < 0.8
    # Mid grey has no direction and becomes straight out of the surface.
    assert renormalise(np.full((1, 1, 3), 127, np.uint8)).tolist() == [[[128, 128, 255]]]
    assert recipe_from({"format": "BC1", "normalMap": True}).normal_map
