"""The biome look a scatter pack gives every track: grass and ground-shader defaults."""

from __future__ import annotations

import json
import shutil
from pathlib import Path

import pytest

from stb_plus.scatter import BiomeLook, RuleError, biome_look_from, load_scatter_pack


def _manifest(look: object) -> dict[str, object]:
    """A pack manifest whose scatter section holds `look`."""
    return {"scatter": {"biomeLook": look}}


def test_a_pack_without_a_biome_look_has_an_empty_one() -> None:
    """No section, no key: both parts are empty."""
    assert biome_look_from({}) == BiomeLook()
    assert biome_look_from({"scatter": {}}) == BiomeLook()


def test_numbers_and_colours_are_read() -> None:
    """Numbers become floats and three-number lists colours; a part may be left out."""
    look = biome_look_from(_manifest({"ground": {"untile": 1, "speckle_colour": [0.2, 0.2, 0.1]}}))
    assert look.ground == {"untile": 1.0, "speckle_colour": (0.2, 0.2, 0.1)}
    assert not look.grass


@pytest.mark.parametrize(
    "bad",
    [
        [],
        {"sky": {}},
        {"ground": []},
        {"ground": {"untile": True}},
        {"ground": {"speckle_colour": [0.1, 0.2]}},
        {"grass": {"blade_colour": {"r": 1}}},
        {"ground": {"shader_classes": []}},
        {"post": []},
    ],
)
def test_bad_looks_are_refused(bad: object) -> None:
    """Wrong shapes, unknown parts, booleans and short colours raise RuleError."""
    with pytest.raises(RuleError):
        biome_look_from(_manifest(bad))


def test_entries_are_json_and_the_tracks_own_ground_keys_win() -> None:
    """Colours come out as lists; the track's own ground keys override the pack's."""
    look = BiomeLook(
        grass={"blade_colour": (0.7, 0.6, 0.3)}, ground={"untile": 1.0, "relief_strength": 0.6}
    )
    assert look.grass_entry() == {"blade_colour": [0.7, 0.6, 0.3]}
    assert look.ground_entry({"relief_strength": 0.2}) == {"untile": 1.0, "relief_strength": 0.2}
    assert look.ground_entry() == {"untile": 1.0, "relief_strength": 0.6}


def test_the_arid_pack_sets_grass_and_ground_defaults() -> None:
    """The desert (Arid) pack carries its look, so every Arid track draws with it."""
    look = load_scatter_pack().biome_look
    assert look.grass["density_gain"] > 1.0
    assert look.ground["relief_strength"] > 0.0
    assert look.ground["untile"] == 1.0


def test_words_and_word_lists_are_read_for_post_and_ground() -> None:
    """Tonemap names and shader class lists pass through; word lists come out as JSON lists."""
    look = biome_look_from(
        _manifest(
            {
                "post": {"tonemap": "agx", "sun_energy": 1.3},
                "ground": {"shader_classes": ["a", "b"]},
            }
        )
    )
    assert look.post == {"tonemap": "agx", "sun_energy": 1.3}
    assert look.ground_entry() == {"shader_classes": ["a", "b"]}
    assert look.post_entry({"sun_energy": 2.0}) == {"tonemap": "agx", "sun_energy": 2.0}


def test_fog_entry_puts_the_tracks_keys_over_the_packs() -> None:
    """The fog block is the pack's keys with the track's own on top."""
    look = BiomeLook(fog={"color": (0.9, 0.8, 0.6)})
    assert look.fog_entry() == {"color": [0.9, 0.8, 0.6]}
    assert look.fog_entry({"color": [1, 1, 1], "density": 0.1}) == {
        "color": [1, 1, 1],
        "density": 0.1,
    }


def test_the_arid_pack_sets_the_sky_grade_and_ground_shader_classes() -> None:
    """Every Arid track gets the approved sky, tonemap, fog colour and ground shader classes."""
    look = load_scatter_pack().biome_look
    assert look.post["tonemap"] == "agx"
    assert look.post["sky_cloud_cover"] > 0.0
    assert look.fog["color"]
    assert "terrain" in look.ground["shader_classes"]


def test_the_temperate_pack_sets_the_ground_shader_classes_and_grade() -> None:
    """The default (temperate) pack gives a plain export the approved ground and post values."""
    look = load_scatter_pack(
        Path(__file__).parents[1] / "assets/packs/tier2_scatter_temperate"
    ).biome_look
    assert "terrain" in look.ground["shader_classes"]
    assert "grass" in look.ground["shader_classes"]
    assert look.post["tonemap"] == "agx"
    assert look.post["saturation"] > 1.0


def test_lawn_water_and_foliage_parts_are_read_and_merged() -> None:
    """The three extra parts load, and each entry puts the track's own keys over the pack's."""
    look = biome_look_from(
        _manifest(
            {
                "lawn": {"seed": 13},
                "water": {"depth_fade_m": 7},
                "foliage": {"albedo_tint": [2, 2.6, 1.2]},
            }
        )
    )
    assert look.lawn_entry({"seed": 5}) == {"seed": 5}
    assert look.lawn_entry() == {"seed": 13.0}
    assert look.water_entry({"level_m": -4}) == {"depth_fade_m": 7.0, "level_m": -4}
    assert look.water_entry(None) == {}
    assert look.foliage_entry({"translucency": 0.5}) == {
        "albedo_tint": [2.0, 2.6, 1.2],
        "translucency": 0.5,
    }
    assert look.foliage_entry() == {"albedo_tint": [2.0, 2.6, 1.2]}


def test_the_forest_and_tropical_packs_share_temperate_assets_with_their_own_look() -> None:
    """A look-only pack is the temperate pack's assets with its own approved look."""
    packs = Path(__file__).parents[1] / "assets/packs"
    temperate = load_scatter_pack(packs / "tier2_scatter_temperate")
    forest = load_scatter_pack(packs / "tier2_scatter_forest")
    tropical = load_scatter_pack(packs / "tier2_scatter_tropical")
    assert forest.style is temperate.style or forest.style.name == temperate.style.name
    assert forest.settings.rules == temperate.settings.rules
    assert forest.biome_look.post["ssao_intensity"] == 0.0
    assert tropical.biome_look.post["saturation"] == 1.3
    assert tropical.biome_look.foliage["albedo_tint"] == (2.0, 2.6, 1.2)
    assert "level_m" not in tropical.biome_look.water


def test_a_look_only_pack_must_extend_a_real_pack_and_only_set_a_look(tmp_path: Path) -> None:
    """A missing base, a chained look-only pack and extra rules are refused."""
    packs = Path(__file__).parents[1] / "assets/packs"

    def pack(name: str, manifest: dict[str, object]) -> Path:
        folder = tmp_path / name
        folder.mkdir()
        (folder / "pack.json").write_text(json.dumps(manifest))
        return folder

    with pytest.raises(RuleError, match="not a pack"):
        load_scatter_pack(pack("a", {"extends": "nowhere"}))
    shutil.copytree(packs / "tier2_scatter_temperate", tmp_path / "base")
    look_only = pack("b", {"extends": "base"})
    with pytest.raises(RuleError, match="itself a look-only"):
        load_scatter_pack(pack("c", {"extends": look_only.name}))
    with pytest.raises(RuleError, match="may only set"):
        load_scatter_pack(pack("d", {"extends": "base", "scatter": {"rules": []}}))
