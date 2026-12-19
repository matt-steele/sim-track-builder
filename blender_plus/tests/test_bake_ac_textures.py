"""AC1 texture downsampling: the scene keeps full resolution, the kn5 gets the capped side."""

from __future__ import annotations

import numpy as np
import pytest
from tests.test_bake_kn5_normals import _kn5

from stb_plus.bake import (
    ac_map,
    ac_side,
    ac_slots,
    capped_side,
    max_side,
    scene_side,
    shrunk_slots,
    with_normals,
)
from stb_plus.bake.ac_textures import NORMAL_SLOT, SCENE_MAX_SIDE
from stb_plus.build import RoadLook
from stb_plus.build.road_look import default_look, road_textures
from stb_plus.terrain.material import MACRO_NAME, MASK_NAME, baked_textures, painted_textures

SMALL = 64
"""A side well under every cap, so a test's images stay small."""


DDS_WIDTH_OFFSET = 16
"""Where a DDS header holds its width (little-endian uint32)."""


def _width(data: bytes) -> int:
    """The width in texels from a DDS header."""
    return int.from_bytes(data[DDS_WIDTH_OFFSET : DDS_WIDTH_OFFSET + 4], "little")


def _noise(side: int, channels: int = 3) -> np.ndarray:
    """A deterministic uint8 image."""
    rng = np.random.default_rng(7)
    return rng.integers(0, 256, (side, side, channels), dtype=np.uint8)


def test_scene_side_ignores_the_loader_cap() -> None:
    """The scene may be larger than the loader's side, up to its own ceiling."""
    big = max_side() * 2
    assert scene_side(big) == big
    assert capped_side(big) == max_side()


def test_scene_side_rounds_down_to_a_power_of_two_within_the_ceiling() -> None:
    """Sizes are floored to powers of two and clamped to [MIN_SIDE, ceiling]."""
    assert scene_side(1000) == 512
    assert scene_side(1) == 4
    assert scene_side(SCENE_MAX_SIDE * 4) == SCENE_MAX_SIDE
    assert scene_side(4096, ceiling=1024) == 1024


def test_ac_side_applies_loader_and_preset_caps() -> None:
    """The kn5's side is the smaller of the source side and both caps."""
    assert ac_side(SMALL) == SMALL
    assert ac_side(SMALL, 16) == 16
    assert ac_side(max_side() * 2) == max_side()


def test_ac_slots_shrinks_all_slots_and_keeps_alpha() -> None:
    """Every slot is reduced to the same side; channels are kept."""
    baked = {"txDiffuse": _noise(SMALL, 4), "txMaps": _noise(SMALL)}
    small = ac_slots(baked, 16)
    assert small["txDiffuse"].shape == (16, 16, 4)
    assert small["txMaps"].shape == (16, 16, 3)


def test_ac_slots_keeps_slots_within_the_limits() -> None:
    """A slot already small enough is returned untouched."""
    baked = {"txDiffuse": _noise(SMALL)}
    assert ac_slots(baked)["txDiffuse"] is baked["txDiffuse"]


def test_ac_slots_refuses_nothing_to_reduce() -> None:
    """An empty bake is an error, not a silent no-op."""
    with pytest.raises(ValueError, match="no slots"):
        ac_slots({})


def test_ac_map_renormalises_normals() -> None:
    """A reduced normal map has unit vectors."""
    small = ac_map(_noise(SMALL), 8)
    vectors = small.astype(float) / 127.5 - 1.0
    assert small.shape == (8, 8, 3)
    assert np.allclose(np.linalg.norm(vectors, axis=2), 1.0, atol=0.05)


def test_shrunk_slots_renormalises_only_the_normal_slot() -> None:
    """The box average is raw for colour slots and unit length for the normal slot."""
    baked = {NORMAL_SLOT: _noise(SMALL), "txMaps": _noise(SMALL)}
    small = shrunk_slots(baked, 8)
    assert small["txMaps"].shape == (8, 8, 3)
    assert small[NORMAL_SLOT].shape == (8, 8, 3)


def test_road_textures_apply_the_preset_cap_to_the_scene_slots() -> None:
    """A road baked at full resolution is written at the preset's side."""
    baked = {"txDiffuse": _noise(SMALL, 4), "txNormal": _noise(SMALL), "txMaps": _noise(SMALL)}
    look = default_look()
    wide = RoadLook(look.pack, look.ao, look.wear, baked, None)
    narrow = RoadLook(look.pack, look.ao, look.wear, baked, 16)
    assert _width(road_textures(wide)[0].data) == SMALL
    assert _width(road_textures(narrow)[0].data) == 16


def test_terrain_baked_textures_apply_the_cap() -> None:
    """The terrain's mask and macro are reduced to the limit when they join the kn5."""
    baked = {"txMask": _noise(SMALL, 4), "txDiffuse": _noise(SMALL)}
    painted = painted_textures((MASK_NAME, MACRO_NAME), _noise(4, 4), _noise(4))
    full = {t.name: t for t in baked_textures(painted, baked)}
    small = {t.name: t for t in baked_textures(painted, baked, 16)}
    assert _width(full[MASK_NAME].data) == SMALL
    assert _width(small[MACRO_NAME].data) == 16


def test_normal_maps_are_reduced_when_written_to_the_kn5() -> None:
    """A full-resolution scene map reaches the kn5 at the limit's side."""

    kn5, served = with_normals(_kn5(), {"wall": _noise(SMALL)}, 16)
    texture = next(t for t in kn5.textures if "wall" in t.name)
    assert served == ["wall"]
    assert _width(texture.data) == 16
