"""A track's saved performance preset and overrides, read from the document's details."""

import pytest

from stb_plus.presets import (
    Overrides,
    PresetError,
    load_presets,
    parse_overrides,
    resolve_preset,
    with_overrides,
)
from stb_plus.presets.overrides import OVERRIDES_KEY, PRESET_KEY, RANGES


def document(**details):
    """A minimal document whose `meta.details` is `details`."""
    return {"meta": {"details": details}}


def test_the_saved_preset_is_used_when_none_is_picked():
    presets = load_presets()
    assert resolve_preset(presets, document(**{PRESET_KEY: "low"}), None).name == "low"
    # An explicit pick beats the saved one.
    assert resolve_preset(presets, document(**{PRESET_KEY: "low"}), "medium").name == "medium"


def test_an_older_document_without_details_gets_the_default():
    presets = load_presets()
    for doc in ({}, {"meta": {}}, {"meta": {"details": None}}, {"meta": 3}, document(x=1)):
        assert resolve_preset(presets, doc, None) == presets.get()
    assert resolve_preset(presets, document(**{PRESET_KEY: ""}), None) == presets.get()


def test_a_saved_name_that_is_not_a_preset_is_refused():
    with pytest.raises(PresetError, match="ultra"):
        resolve_preset(load_presets(), document(**{PRESET_KEY: "ultra"}), None)


def test_no_overrides_leave_the_preset_as_it_is():
    preset = load_presets().get("medium")
    assert with_overrides(preset, Overrides()) == preset
    assert parse_overrides(None) == Overrides()


def test_caps_density_and_lod_scale_are_applied():
    preset = load_presets().get("high")
    table = {
        "maxTriangles": 1_000_000,
        "maxDrawCalls": 900,
        "maxMaterials": 70,
        "scatterDensityPct": 40,
        "lodScalePct": 50,
    }
    out = resolve_preset(load_presets(), document(**{OVERRIDES_KEY: table}), "high")
    assert (out.budgets.drawn_triangles, out.budgets.draw_calls, out.budgets.materials) == (
        1_000_000,
        900,
        70,
    )
    # The texture and vertex caps are not overridable.
    assert out.budgets.texture_mib == preset.budgets.texture_mib
    assert out.scatter_density == pytest.approx(0.4)
    assert out.lod_out_m["polish_edges"] == preset.lod_out_m["polish_edges"] / 2
    assert out.lod_in_m["polish_props_lod1"] == preset.lod_in_m["polish_props_lod1"] / 2
    # Always-drawn groups stay always drawn, and the reserve is still taken from the cap.
    assert out.lod_out_m["polish_road"] == 0
    assert out.track_budgets.drawn_triangles == 1_000_000 - preset.car_reserve.drawn_triangles


@pytest.mark.parametrize(
    "raw",
    [
        [],
        {"carScale": 100},
        {"maxDrawCalls": 5},
        {"maxDrawCalls": "900"},
        {"maxDrawCalls": True},
        {"lodScalePct": 401},
        {"scatterDensityPct": 0},
    ],
)
def test_a_bad_override_is_refused(raw):
    with pytest.raises(PresetError):
        parse_overrides(raw)


def test_the_override_names_are_the_editors():
    assert set(RANGES) == {
        "maxTriangles",
        "maxDrawCalls",
        "maxMaterials",
        "scatterDensityPct",
        "lodScalePct",
    }


@pytest.mark.parametrize(
    ("name", "reserve"),
    [("maxTriangles", 400_000), ("maxDrawCalls", 200), ("maxMaterials", 16)],
)
def test_a_cap_at_or_below_the_car_reserve_is_refused_naming_it(name, reserve):
    for cap in (reserve, reserve - 1):
        doc = document(**{OVERRIDES_KEY: {name: cap}})
        with pytest.raises(PresetError, match=f"holds back {reserve:,}"):
            resolve_preset(load_presets(), doc, "high")
    # One above the reserve leaves the track a budget of 1.
    ok = resolve_preset(load_presets(), document(**{OVERRIDES_KEY: {name: reserve + 1}}), "high")
    assert 1 in (
        ok.track_budgets.drawn_triangles,
        ok.track_budgets.draw_calls,
        ok.track_budgets.materials,
    )
