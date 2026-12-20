"""The preset config file: loaded, checked, and refused when malformed (T-37, FR-16, FR-17)."""

import copy
import json
from dataclasses import replace

import pytest

from stb_plus.presets import (
    PRESET_NAMES,
    PRESETS_FILE,
    CarReserve,
    PresetError,
    default_preset,
    load_presets,
    parse_presets,
)


@pytest.fixture
def raw():
    """The repository's preset file as parsed JSON (a fresh copy per test)."""
    return copy.deepcopy(json.loads(PRESETS_FILE.read_text(encoding="utf-8")))


def test_repository_file_defines_three_presets_with_measured_unconfirmed_budgets():
    presets = load_presets()
    assert tuple(presets.presets) == PRESET_NAMES == ("low", "medium", "high")
    # NFR-8: no reference GPU yet, so the budgets must say where they come from and stay open.
    assert presets.budgets_confirmed is False
    assert "MEASURED" in presets.note
    assert default_preset() == presets.get() == presets.get(presets.default)


def test_presets_get_cheaper_from_high_to_low():
    # FR-16: Low draws less far and allows less than High, never more.
    low, medium, high = (load_presets().get(name) for name in PRESET_NAMES)
    for cheap, rich in ((low, medium), (medium, high)):
        assert cheap.lod_out_m.keys() == rich.lod_out_m.keys()
        for group, distance in cheap.lod_out_m.items():
            far = rich.lod_out_m[group]
            assert (distance == far == 0) or 0 < distance <= far, group
        for field in ("drawn_triangles", "draw_calls", "materials", "texture_mib"):
            assert getattr(cheap.budgets, field) <= getattr(rich.budgets, field), field
    assert high.budgets.mesh_vertices <= 0xFFFF  # the kn5 v6 index limit
    assert high.budgets.texture_bytes == high.budgets.texture_mib * 1024 * 1024
    assert low.relief_px <= medium.relief_px <= high.relief_px
    # FR-16, NFR-8: every bake is smaller on a cheaper preset; High bakes at AC1's largest.
    assert low.bake_px < medium.bake_px < high.bake_px == 4096
    # TP-122: the scatter differs too, thinner on a cheaper preset; High keeps every placement.
    assert 0 < low.scatter_density < medium.scatter_density < high.scatter_density == 1.0


def test_road_and_terrain_are_always_drawn(raw):
    for preset in load_presets().presets.values():
        assert preset.lod_out_m["polish_road"] == 0
        assert preset.lod_out_m["polish_terrain"] == 0


def test_unknown_preset_name_is_refused():
    with pytest.raises(PresetError, match="no preset named 'ultra'"):
        load_presets().get("ultra")


@pytest.mark.parametrize(
    ("change", "message"),
    [
        (lambda r: r.pop("note"), "presets file: missing note"),
        (lambda r: r.update(extra=1), "presets file: unknown extra"),
        (lambda r: r.update(default="ultra"), "default must be one of"),
        (lambda r: r.update(budgetsConfirmed="no"), "budgetsConfirmed must be true or false"),
        (lambda r: r.update(note=""), "note must say"),
        (lambda r: r["presets"].pop("medium"), "presets: missing medium"),
        (lambda r: r["presets"].update(low=[]), "low must be a JSON object"),
        (lambda r: r["presets"]["low"].update(lodOutM=[]), "low: lodOutM must be a JSON object"),
        (lambda r: r["presets"]["low"]["lodOutM"].update(trees=10), "must start polish_"),
        (lambda r: r["presets"]["low"]["lodOutM"].update(polish_x=-1), "polish_x must be a number"),
        (lambda r: r["presets"]["low"]["lodOutM"].update(polish_x="far"), "must be a number"),
        (lambda r: r["presets"]["low"]["budgets"].pop("drawCalls"), "budgets: missing drawCalls"),
        (lambda r: r["presets"]["low"].pop("lodInM"), "low: missing lodInM"),
        (lambda r: r["presets"]["low"].update(lodInM=3), "low: lodInM must be a JSON object"),
        (
            lambda r: r["presets"]["low"]["lodInM"].update(polish_new=5),
            "polish_new needs a lodOutM",
        ),
        (
            lambda r: r["presets"]["low"]["lodInM"].update(polish_props_lod1=999),
            "polish_props_lod1 needs a lodOutM of 0 or beyond its lodInM",
        ),
        (lambda r: r["presets"]["low"]["budgets"].update(drawCalls=1.5), "a whole number"),
        (lambda r: r["presets"]["low"]["budgets"].update(materials=True), "a whole number"),
        (lambda r: r["presets"]["high"]["budgets"].update(textureMiB=-2), "of 0 or more"),
        (lambda r: r["presets"]["low"].pop("terrainReliefPx"), "low: missing terrainReliefPx"),
        (lambda r: r["presets"]["low"].update(terrainReliefPx=1.5), "a whole number"),
        (lambda r: r["presets"]["low"].update(terrainReliefPx=1000), "a power of two"),
        (lambda r: r["presets"]["low"].update(terrainReliefPx=128), "from 256 to 8192"),
        (lambda r: r["presets"]["low"].pop("bakeSidePx"), "low: missing bakeSidePx"),
        (lambda r: r["presets"]["low"].update(bakeSidePx=3000), "bakeSidePx must be a power"),
        (lambda r: r["presets"]["low"].pop("scatterDensity"), "low: missing scatterDensity"),
        (lambda r: r["presets"]["low"].update(scatterDensity="most"), "a number"),
        (lambda r: r["presets"]["low"].update(scatterDensity=0), "above 0 and at most 1"),
        (lambda r: r["presets"]["low"].update(scatterDensity=1.5), "above 0 and at most 1"),
    ],
)
def test_malformed_files_are_refused(raw, change, message):
    change(raw)
    with pytest.raises(PresetError, match=message):
        parse_presets(raw)


def test_unreadable_json_is_refused(tmp_path):
    path = tmp_path / "presets.json"
    path.write_text("{", encoding="utf-8")
    with pytest.raises(PresetError, match=r"presets\.json"):
        load_presets(path)


def test_non_object_file_is_refused():
    with pytest.raises(PresetError, match="presets file must be a JSON object"):
        parse_presets([])


def test_far_variants_start_where_their_near_groups_stop():
    # T-39, T-118, FR-16: each _lod1 group (props, structures, far tree cards) takes
    # over exactly where its near group stops,
    # and big structures stay drawn (as their low variant) at any distance.
    for preset in load_presets().presets.values():
        assert preset.lod_in_m.keys() == {
            "polish_props_lod1",
            "polish_structures_lod1",
            "polish_scatter_tree_lod1",
        }
        for far, start in preset.lod_in_m.items():
            near = far.removesuffix("_lod1")
            assert start == preset.lod_out_m[near] > 0
        assert preset.lod_out_m["polish_structures_lod1"] == 0


def test_each_preset_holds_back_a_car_reserve_the_track_cannot_use():
    # The reserve grows with the preset, and the track gets the budget less the reserve.
    low, medium, high = (load_presets().get(name) for name in PRESET_NAMES)
    assert 0 < low.car_reserve.drawn_triangles < medium.car_reserve.drawn_triangles
    assert medium.car_reserve.draw_calls < high.car_reserve.draw_calls
    for preset in (low, medium, high):
        budgets, reserve, track = preset.budgets, preset.car_reserve, preset.track_budgets
        assert track.drawn_triangles == budgets.drawn_triangles - reserve.drawn_triangles
        assert track.draw_calls == budgets.draw_calls - reserve.draw_calls
        assert track.materials == budgets.materials - reserve.materials
        assert track.texture_mib == budgets.texture_mib


def test_a_reserve_larger_than_the_budget_leaves_nothing_not_a_negative():
    preset = load_presets().get("low")
    huge = replace(preset, car_reserve=CarReserve(10**9, 10**9, 10**9))
    assert huge.track_budgets.drawn_triangles == 0
    assert replace(preset, car_reserve=CarReserve(0, 0, 0)).track_budgets == preset.budgets


def test_a_car_reserve_must_be_complete_and_whole(raw):
    del raw["presets"]["low"]["carReserve"]["materials"]
    with pytest.raises(PresetError, match="carReserve: missing materials"):
        parse_presets(raw)


def test_a_negative_car_reserve_is_refused(raw):
    raw["presets"]["high"]["carReserve"]["drawCalls"] = -1
    with pytest.raises(PresetError, match="carReserve drawCalls"):
        parse_presets(raw)
