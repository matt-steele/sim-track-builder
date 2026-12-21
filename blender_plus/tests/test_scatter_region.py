"""Scatter packs picked by region: tags, then land cover, then the default (T-70; FR-8)."""

import json
from dataclasses import replace

import numpy as np
import pytest

from stb_plus.scatter import (
    BY_DEFAULT,
    BY_LAND_COVER,
    BY_TAGS,
    PackChoice,
    Region,
    RuleError,
    choose_pack,
    load_regions,
    region_from,
    track_tags,
)

BARE, SHRUB, GRASS, TREES, CROPS = 60, 20, 30, 10, 40


def test_the_registry_lists_four_packs_with_temperate_the_default():
    regions = load_regions()
    names = [(folder.name, region.name) for folder, region in regions.packs]
    assert names == [
        ("tier2_scatter_desert", "arid"),
        ("tier2_scatter_forest", "forest"),
        ("tier2_scatter_tropical", "tropical"),
        ("tier2_scatter_temperate", "temperate"),
    ]
    assert regions.default.name == "tier2_scatter_temperate"
    assert 0 < regions.min_share <= 1


def test_cholla_s_desert_tag_picks_the_desert_pack_whatever_its_land_cover():
    green = np.full(50, GRASS)
    choice = choose_pack(load_regions(), ["circuit", "hillside", "Desert"], green)
    assert (choice.folder.name, choice.region, choice.reason) == (
        "tier2_scatter_desert",
        "arid",
        BY_TAGS,
    )
    assert choice.tags == ("circuit", "hillside", "desert")


def test_aurelia_s_coastal_tag_picks_the_temperate_pack():
    choice = choose_pack(load_regions(), ["circuit", "coastal", "original", "bridge"])
    assert (choice.folder.name, choice.reason) == ("tier2_scatter_temperate", BY_TAGS)


def test_the_first_pack_in_registry_order_wins_when_tags_ask_for_two():
    choice = choose_pack(load_regions(), ["coastal", "desert"])
    assert choice.region == "arid"


def test_untagged_tracks_follow_the_land_cover_round_the_road():
    regions = load_regions()
    # Cholla's artefact is 91% bare: arid.
    bare = np.r_[np.full(91, BARE), np.full(9, GRASS)]
    assert choose_pack(regions, [], bare).region == "arid"
    assert choose_pack(regions, [], bare).reason == BY_LAND_COVER
    green = np.r_[np.full(40, TREES), np.full(30, CROPS), np.full(30, BARE)]
    assert choose_pack(regions, ["circuit"], green).region == "temperate"


def test_no_data_samples_are_ignored_and_a_split_below_the_share_falls_to_the_default():
    regions = load_regions()
    # Mostly no data, the rest bare: the known samples decide.
    assert choose_pack(regions, [], np.r_[np.zeros(90), np.full(10, BARE)]).region == "arid"
    # All no data, no land cover at all, or no region with enough: the default.
    for classes in (np.zeros(20), None, np.array([], dtype=np.uint8)):
        choice = choose_pack(regions, [], classes)
        assert (choice.region, choice.reason) == ("temperate", BY_DEFAULT)
    thin = replace(regions, min_share=0.8)
    assert choose_pack(thin, [], np.r_[np.full(6, BARE), np.full(4, GRASS)]).reason == BY_DEFAULT


def test_a_land_cover_tie_goes_to_the_earlier_pack():
    regions = load_regions()
    assert choose_pack(regions, [], np.r_[np.full(5, BARE), np.full(5, GRASS)]).region == "arid"


def test_the_choice_summarises_for_the_report():
    choice = PackChoice(load_regions().default, "temperate", BY_DEFAULT)
    assert choice.summary() == {
        "pack": "tier2_scatter_temperate",
        "region": "temperate",
        "reason": "default",
    }


def test_track_tags_come_from_the_document_details():
    document = {"meta": {"details": {"tags": ["circuit", "desert", 3, ""]}}}
    assert track_tags(document) == ("circuit", "desert")
    for empty in ({}, {"meta": []}, {"meta": {"details": "x"}}, {"meta": {"details": {}}}):
        assert track_tags(empty) == ()


def test_region_reads_name_tags_and_land_cover():
    manifest = {"region": {"name": "arid", "tags": ["Desert"], "landCover": [60, 20]}}
    assert region_from(manifest) == Region("arid", frozenset({"desert"}), frozenset({20, 60}))
    manifest["region"]["editorTrees"] = "replace"
    assert region_from(manifest).replaces_trees is True


@pytest.mark.parametrize(
    "region",
    [
        None,
        {"name": "", "tags": [], "landCover": []},
        {"name": "arid", "tags": "desert", "landCover": []},
        {"name": "arid", "tags": [""], "landCover": []},
        {"name": "arid", "tags": [], "landCover": [0]},
        {"name": "arid", "tags": [], "landCover": [256]},
        {"name": "arid", "tags": [], "landCover": [True]},
        {"name": "arid", "tags": [], "landCover": "60"},
        {"name": "arid", "tags": [], "landCover": [60], "editorTrees": "hide"},
    ],
)
def test_a_bad_region_is_refused(region):
    with pytest.raises(RuleError):
        region_from({} if region is None else {"region": region})


def _registry(tmp_path, **change):
    for name, region in (("a", "arid"), ("b", "green")):
        (tmp_path / name).mkdir()
        manifest = {"region": {"name": region, "tags": [region], "landCover": [60]}}
        (tmp_path / name / "pack.json").write_text(json.dumps(manifest))
    registry = {"packs": ["a", "b"], "default": "b", "minLandCoverShare": 0.5} | change
    path = tmp_path / "scatter_regions.json"
    path.write_text(json.dumps(registry))
    return path


def test_a_registry_loads_its_packs_regions(tmp_path):
    regions = load_regions(_registry(tmp_path))
    assert [r.name for _, r in regions.packs] == ["arid", "green"]
    assert regions.default == tmp_path / "b"


@pytest.mark.parametrize(
    "change",
    [
        {"packs": []},
        {"packs": ["a", "a"]},
        {"packs": "a"},
        {"default": "c"},
        {"minLandCoverShare": 0},
        {"minLandCoverShare": 1.5},
        {"minLandCoverShare": True},
        {"minLandCoverShare": "half"},
    ],
)
def test_a_bad_registry_is_refused(tmp_path, change):
    with pytest.raises(RuleError):
        load_regions(_registry(tmp_path, **change))
