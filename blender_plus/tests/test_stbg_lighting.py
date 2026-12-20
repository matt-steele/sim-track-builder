"""The look settings that reach the manifest's lighting block (`stbg.lap.lighting`)."""

import pytest

from stb_plus.stbg import lap


def test_lighting_takes_exposure_and_post_from_the_look_settings() -> None:
    """`look.post.exposure_ev` becomes the lighting exposure; the rest passes through as `post`."""
    lit = lap.lighting({"look": {"post": {"exposure_ev": -2.0, "tonemap": "agx"}}})
    assert lit["exposure_ev"] == -2.0
    assert lit["post"] == {"tonemap": "agx"}
    # Without look settings there is no post block and no exposure change.
    plain = lap.lighting({})
    assert plain["exposure_ev"] == 0.0
    assert "post" not in plain


def test_lighting_passes_water_from_the_look_settings() -> None:
    """`look.water` becomes the lighting block's `water`; none means no key."""
    assert lap.lighting({"look": {"water": {"level_m": 1.0}}})["water"] == {"level_m": 1.0}
    assert "water" not in lap.lighting({"look": {}})


def test_lighting_fog_takes_the_look_override() -> None:
    """`look.fog` replaces the colour and density the haze gives; none keeps them."""
    fog = lap.lighting({"sky": {"haze": 0.2}, "look": {"fog": {"color": [0.9, 0.7, 0.5]}}})["fog"]
    assert fog["color"] == [0.9, 0.7, 0.5]
    assert fog["density"] == pytest.approx(0.2 * lap.HAZE_TO_FOG_DENSITY)
    assert lap.lighting({"look": {}})["fog"]["color"] == lap.FOG_COLOR


def test_lighting_carries_the_look_ground_block() -> None:
    """`look.ground` reaches the manifest's lighting block; none leaves it out."""
    ground = {"tint": [1.0, 0.9, 0.6]}
    assert lap.lighting({"look": {"ground": ground}})["ground"] == ground
    assert "ground" not in lap.lighting({"look": {}})
