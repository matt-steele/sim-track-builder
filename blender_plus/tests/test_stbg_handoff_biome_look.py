"""The pack's ground, sky and fog defaults go under a track's own look keys in the handoff."""

from __future__ import annotations

from typing import Any

from stb_plus.scatter import BiomeLook
from stb_plus.stbg.handoff import _apply_biome_look


def _biome(post: dict[str, Any], fog: dict[str, Any]) -> Any:
    """A biome look with the given post and fog defaults."""
    return BiomeLook(post=post, fog=fog)


def test_biome_sky_fills_in_what_the_track_does_not_set() -> None:
    """The pack's post, exposure and fog colour apply to a track with no look of its own."""
    lighting: dict[str, Any] = {"exposure_ev": 0.0, "fog": {"density": 0.1, "color": [1, 1, 1]}}
    biome = _biome({"exposure_ev": -0.4, "tonemap": "agx"}, {"color": (0.9, 0.8, 0.6)})
    _apply_biome_look(lighting, biome, {})
    assert lighting["exposure_ev"] == -0.4
    assert lighting["post"] == {"tonemap": "agx"}
    assert lighting["fog"] == {"density": 0.1, "color": [0.9, 0.8, 0.6]}


def test_the_tracks_own_look_beats_the_biome_sky() -> None:
    """A track's own look.post exposure, post keys and look.fog keys win over the pack's."""
    document = {"look": {"post": {"exposure_ev": 0.5}, "fog": {"color": [0.1, 0.1, 0.1]}}}
    lighting: dict[str, Any] = {
        "exposure_ev": 0.5,
        "post": {"tonemap": "filmic"},
        "fog": {"density": 0.1, "color": [0.1, 0.1, 0.1]},
    }
    biome = _biome({"exposure_ev": -0.4, "tonemap": "agx", "sun_energy": 1.3}, {"color": (9, 9, 9)})
    _apply_biome_look(lighting, biome, document)
    assert lighting["exposure_ev"] == 0.5
    assert lighting["post"] == {"tonemap": "filmic", "sun_energy": 1.3}
    assert lighting["fog"]["color"] == [0.1, 0.1, 0.1]


def test_a_biome_without_sky_leaves_the_lighting_alone() -> None:
    """No pack post or fog: nothing is added."""
    lighting: dict[str, Any] = {"exposure_ev": 0.0, "fog": {"density": 0.1}}
    _apply_biome_look(lighting, _biome({}, {}), {})
    assert lighting == {"exposure_ev": 0.0, "fog": {"density": 0.1}}


def test_biome_water_styles_only_a_track_that_has_water() -> None:
    """The pack's water styling fills in a track's own water, and adds none to a dry track."""
    biome = BiomeLook(water={"depth_fade_m": 7.0, "wave_height_m": 0.4})
    wet: dict[str, Any] = {"fog": {}, "water": {"level_m": -2.0, "wave_height_m": 1.0}}
    _apply_biome_look(wet, biome, {})
    assert wet["water"] == {"depth_fade_m": 7.0, "wave_height_m": 1.0, "level_m": -2.0}
    dry: dict[str, Any] = {"fog": {}}
    _apply_biome_look(dry, biome, {})
    assert "water" not in dry


def test_biome_foliage_applies_under_the_tracks_own_foliage() -> None:
    """The pack's leaf look reaches the manifest; a track's own foliage keys win."""
    biome = BiomeLook(foliage={"translucency": 0.5, "lower_crown_shade": 0.2})
    lighting: dict[str, Any] = {"fog": {}}
    _apply_biome_look(lighting, biome, {"look": {"foliage": {"translucency": 0.9}}})
    assert lighting["foliage"] == {"translucency": 0.9, "lower_crown_shade": 0.2}
