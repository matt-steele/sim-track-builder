"""The road's material and textures (T-20, T-21; FR-9, FR-10, FR-13)."""

import numpy as np
import pytest

from builders import ai_bytes
from stb_plus.build import (
    ATLAS_PX,
    STOCK_SHADERS,
    WearExtras,
    default_look,
    licence_files,
    road_textures,
    worn_look,
)
from stb_plus.build.road_atlas import RoadAtlas
from stb_plus.build.road_look import (
    FAST_LANE,
    FLAT_MAPS,
    FLAT_NORMAL,
    SAMPLER_ORDER,
    TEXTURE_NAMES,
    RoadLook,
    ao_texture,
    flat_texture,
    road_material,
    upsample,
    wear_diffuse,
    wear_report,
)
from stb_plus.build.wear_loads import LoadField
from stb_plus.core import decode_dds
from stb_plus.surface import NEUTRAL, WearMaps
from wear_builders import circle_grid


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


def test_worn_road_draws_wear_maps_and_lifts_its_lighting():
    # Road surface slice: diffuse = wear colour x AO; normal and maps carry the wear.
    look = default_look()
    side = 8
    colour = np.full((side, side, 3), 204, dtype=np.uint8)
    colour[0, 0] = (100, 120, 140)
    normal = np.full((side, side, 3), (140, 128, 250), dtype=np.uint8)
    maps = np.full((side, side, 3), (200, 150, 0), dtype=np.uint8)
    alpha = np.zeros((side, side), dtype=np.uint8)
    alpha[4:, 4:] = 217
    worn = RoadLook(look.pack, None, WearMaps(colour, normal, maps, alpha))
    textures = {t.name: decode_dds(t.data)[0] for t in road_textures(worn)}
    diffuse = textures[TEXTURE_NAMES["txDiffuse"]]
    assert diffuse.shape == (side, side, 4)
    assert np.abs(diffuse[1:, 1:, :3].astype(int) - 204).max() <= 4
    # The paint goes in the alpha; elsewhere the detail shows in full.
    assert (diffuse[:4, :4, 3] == 0).all()
    assert np.abs(diffuse[4:, 4:, 3].astype(int) - 217).max() <= 2
    assert (
        np.abs(textures[TEXTURE_NAMES["txNormal"]][2, 2, :3].astype(int) - (140, 128, 250)).max()
        <= 4
    )
    assert (
        np.abs(textures[TEXTURE_NAMES["txMaps"]][2, 2, :3].astype(int) - (200, 150, 0)).max() <= 4
    )
    atlas = RoadAtlas(span_m=300.0, tile_m=2.0, strips=(), uvs=())
    lit = road_material(atlas, worn=True).properties
    assert lit["ksAmbient"] == pytest.approx(0.6 / NEUTRAL)
    assert lit["ksDiffuse"] == pytest.approx(0.6 / NEUTRAL)
    assert lit["ksSpecular"] == road_material(atlas).properties["ksSpecular"]


def test_wear_diffuse_scales_the_ao_up_between_texel_centres():
    grey = np.array([[0, 255], [0, 255]], dtype=np.uint8)
    colour = np.full((4, 4, 3), 200, dtype=np.uint8)
    shaded = wear_diffuse(grey, colour)[0, :, 0]
    assert shaded.tolist() == [0, 50, 150, 200]
    assert upsample(np.array([[1.0], [3.0]]), 4)[:, 0].tolist() == [1.0, 1.5, 2.5, 3.0]


def test_worn_look_reads_the_racing_line_when_the_package_has_one():
    grid = circle_grid()
    files = {FAST_LANE: b""}

    class Source:
        def paths(self):
            return list(files)

        def read(self, relative):
            return files[relative]

    files[FAST_LANE] = ai_bytes(
        [[60.0, 1.0, 0.0], [59.0, 1.0, -10.0], [57.0, 1.0, -20.0]], speed=30
    )
    with_line = worn_look(default_look(), grid, Source())
    del files[FAST_LANE]
    without = worn_look(default_look(), grid, Source())
    assert with_line.wear is not None
    assert without.wear is not None
    assert not np.array_equal(with_line.wear.colour, without.wear.colour)
    # The report says what drove the rubber; no line at all falls back to the curvature.
    assert wear_report(with_line)["loads"] == "aiLine"
    assert wear_report(with_line)["hardCornerRows"] >= 0
    assert wear_report(without)["loads"] == "curvature"
    assert wear_report(default_look()) == {}


def test_worn_look_uses_measured_loads_instead_of_the_estimate():
    class Source:
        def paths(self):
            return []

    s = np.linspace(0.0, 300.0, 40, endpoint=False)
    hard = LoadField(s, np.full(40, 1.1), np.full(40, -0.9), np.full(40, 30.0))
    soft = LoadField(s, np.zeros(40), np.zeros(40), np.full(40, 30.0))
    grid = circle_grid()
    on = worn_look(default_look(), grid, Source(), WearExtras(None, hard)).wear
    off = worn_look(default_look(), grid, Source(), WearExtras(None, soft)).wear
    assert not np.array_equal(on.colour, off.colour)


def test_baked_slots_become_the_road_textures_when_present():
    look = default_look()
    side = 8
    baked = {
        "txDiffuse": np.full((side, side, 4), (90, 100, 110, 217), dtype=np.uint8),
        "txNormal": np.full((side, side, 3), (140, 128, 250), dtype=np.uint8),
        "txMaps": np.full((side, side, 3), (200, 150, 0), dtype=np.uint8),
    }
    # An unworn road takes the baked diffuse and keeps its one-block normal and maps.
    unworn = {
        t.name: decode_dds(t.data)[0] for t in road_textures(RoadLook(look.pack, baked=baked))
    }
    assert (
        np.abs(unworn[TEXTURE_NAMES["txDiffuse"]][0, 0].astype(int) - (90, 100, 110, 217)).max()
        <= 4
    )
    assert unworn[TEXTURE_NAMES["txNormal"]].shape[0] == 4
    # A worn road takes all three from the bake, not from the wear maps.
    blank = np.zeros((side, side, 3), dtype=np.uint8)
    wear = WearMaps(blank, blank, blank, blank[:, :, 0])
    worn = {
        t.name: decode_dds(t.data)[0] for t in road_textures(RoadLook(look.pack, None, wear, baked))
    }
    assert np.abs(worn[TEXTURE_NAMES["txMaps"]][2, 2, :3].astype(int) - (200, 150, 0)).max() <= 4
    assert (
        np.abs(worn[TEXTURE_NAMES["txDiffuse"]][3, 3, :3].astype(int) - (90, 100, 110)).max() <= 4
    )
    assert worn[TEXTURE_NAMES["txNormal"]][0, 0, 2] > 240
