"""The road's material and textures (T-20, T-21; FR-9, FR-10, FR-13)."""

import numpy as np
import pytest

from stb_plus.build import ATLAS_PX, STOCK_SHADERS, default_look, licence_files, road_textures
from stb_plus.build.road_atlas import RoadAtlas
from stb_plus.build.road_look import (
    FLAT_MAPS,
    FLAT_NORMAL,
    SAMPLER_ORDER,
    TEXTURE_NAMES,
    RoadLook,
    ao_texture,
    flat_texture,
    road_material,
)
from stb_plus.core import decode_dds


def test_unbaked_ao_is_one_white_block_with_alpha_zero():
    (top, *_) = decode_dds(ao_texture(None))
    assert top.shape == (4, 4, 4)
    assert (top[:, :, :3] == 255).all()
    assert (top[:, :, 3] == 0).all()  # alpha 0: the detail texture shows in full


def test_baked_ao_keeps_its_layout_and_refuses_the_wrong_shape():
    ao = np.full((ATLAS_PX, ATLAS_PX), 255, dtype=np.uint8)
    ao[: ATLAS_PX // 2] = 64  # top half dark
    (top, *_) = decode_dds(ao_texture(ao))
    assert top.shape == (ATLAS_PX, ATLAS_PX, 4)
    assert abs(int(top[0, 0, 0]) - 64) <= 4
    assert top[-1, -1, 0] == 255
    assert (top[:, :, 3] == 0).all()
    with pytest.raises(ValueError, match="AO must be"):
        ao_texture(np.zeros((16, 16), dtype=np.uint8))


def test_flat_textures_are_one_block():
    for colour in (FLAT_NORMAL, FLAT_MAPS):
        levels = decode_dds(flat_texture(colour))
        assert levels[0].shape == (4, 4, 4)
        assert np.abs(levels[0][0, 0, :3].astype(int) - colour).max() <= 4


def test_road_textures_and_material_use_a_stock_shader_and_the_pack():
    look = default_look()
    textures = road_textures(look)
    assert [t.name for t in textures] == [TEXTURE_NAMES[s] for s in SAMPLER_ORDER]
    assert textures[3].data == look.pack.textures["detail"].data
    assert textures[4].data == look.pack.textures["detailNormal"].data
    atlas = RoadAtlas(span_m=300.0, tile_m=2.0, strips=(), uvs=())
    material = road_material(atlas)
    assert material.shader in STOCK_SHADERS
    assert material.properties["detailUVMultiplier"] == 150.0
    assert material.sampler_slots == {s: i for i, s in enumerate(SAMPLER_ORDER)}


def test_licence_files_carry_the_pack_licence():
    look = RoadLook(default_look().pack)
    ((path, data),) = licence_files(look).items()
    assert path == "LICENSES/tier1_asphalt.txt"
    assert b"CC0" in data
