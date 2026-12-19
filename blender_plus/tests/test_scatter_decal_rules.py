"""Decal rules in a scatter pack's manifest: read, checked, and loaded with the pack."""

import pytest

from stb_plus.scatter import RuleError, decals_from, load_scatter_pack
from stb_plus.scatter.pack import DEFAULT_PACK

GOOD = {
    "texture": "decal",
    "columns": 2,
    "rows": 2,
    "seed": 5,
    "chunkM": 60.0,
    "lodOutM": 200.0,
    "cellM": 0.5,
    "liftM": 0.01,
    "maxSlopeDeg": 35.0,
    "segments": 2,
    "inset": 0.03,
    "maxCount": 1000,
    "kinds": [
        {"stamp": "rock", "cells": [0, 3], "perCell": 0.5, "reachM": 1.0, "sizeM": [0.3, 0.6]}
    ],
}


def _manifest(**changes):
    """A manifest holding the good section changed by keyword."""
    return {"scatter": {"decals": {**GOOD, **changes}}}


def test_a_pack_without_decals_has_none():
    assert decals_from({"scatter": {}}) is None


def test_decals_are_read_from_the_manifest():
    settings = decals_from(_manifest())
    assert settings.texture == "decal"
    assert settings.grid == (2, 2)
    assert settings.max_count == 1000
    assert settings.segments == 2
    (kind,) = settings.kinds
    assert kind.stamp == "rock"
    assert kind.cells == (0, 3)
    assert kind.size_m == (0.3, 0.6)


@pytest.mark.parametrize(
    "changes",
    [
        {"texture": 4},
        {"columns": 1.5},
        {"rows": 99},
        {"segments": 0},
        {"inset": 0.6},
        {"kinds": []},
        {"kinds": [{"stamp": "rock"}]},
        {"kinds": ["rock"]},
        {"kinds": [{**GOOD["kinds"][0], "cells": [4]}]},
        {"kinds": [{**GOOD["kinds"][0], "cells": []}]},
        {"kinds": [GOOD["kinds"][0], GOOD["kinds"][0]]},
        {"kinds": [{**GOOD["kinds"][0], "perCell": 99}]},
    ],
)
def test_a_bad_field_is_named_in_the_error(changes):
    with pytest.raises(RuleError):
        decals_from(_manifest(**changes))


def test_a_section_that_is_not_an_object_is_refused():
    with pytest.raises(RuleError):
        decals_from({"scatter": {"decals": [1]}})


@pytest.mark.parametrize("name", ["desert", "temperate"])
def test_the_shipped_packs_carry_decals_with_a_look(name):
    pack = load_scatter_pack(DEFAULT_PACK.parent / f"tier2_scatter_{name}")
    assert pack.decals is not None
    look = pack.looks[pack.decals.texture]
    assert look.shader == "ksPerPixelAT_NM"
    assert not look.shadows
    assert look.normal in pack.style.textures
