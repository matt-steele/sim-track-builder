"""The biome look a scatter pack gives every track: grass and ground-shader defaults."""

from __future__ import annotations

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
        {"grass": {"blade_colour": "straw"}},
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
