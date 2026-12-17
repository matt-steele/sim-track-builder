"""Build choices: region, band scheme, preset and stages (T-103, FR-29)."""

import argparse
import json
from pathlib import Path

import pytest

from builders import package_files, write_folder
from stb_plus.build import (
    AUTO,
    STAGES,
    BuildChoices,
    ChoiceError,
    ExportOptions,
    check_choices,
    choice_lists,
    chosen_document,
    export_track,
    planned,
    prepare,
    without_stages,
)
from stb_plus.build import choices as choices_module
from stb_plus.cli_choices import add_choice_arguments, choice_arguments, choices_from
from stb_plus.core import load_package
from stb_plus.core.source import FolderSource
from stb_plus.presets import PresetError, load_presets
from stb_plus.runoff import scheme_for
from stb_plus.scatter import Region, Regions, choose_pack, load_regions, track_tags
from stb_plus.terrain import TerrainSources
from test_build_kn5_export import _document

CHOLLA = (
    Path(__file__).resolve().parents[1]
    / "contract/fixtures/cholla_ridge/cholla_ridge.stb-intermediate.json"
)


def _cholla():
    return json.loads(CHOLLA.read_text(encoding="utf-8"))


def _package(tmp_path):
    return load_package(FolderSource(write_folder(tmp_path / "demo", package_files())))


def test_choice_lists_come_from_the_registries():
    lists = choice_lists()
    assert lists.regions == ("arid", "temperate")
    assert lists.bands == ("green", "blue_red")
    assert lists.presets == ("low", "medium", "high")
    assert lists.default_preset == load_presets().get().name
    assert [stage for stage, _ in lists.stages] == list(STAGES)


def test_auto_leaves_the_document_alone():
    document = _cholla()
    assert chosen_document(document, BuildChoices()) is document


def test_a_chosen_region_overrides_the_tracks_own_tag():
    # Cholla is tagged desert; choosing temperate must pick the temperate pack.
    document = _cholla()
    chosen = chosen_document(document, BuildChoices(region="temperate"))
    regions = load_regions()
    assert choose_pack(regions, track_tags(chosen)).folder.name == "tier2_scatter_temperate"
    assert "desert" not in track_tags(chosen)
    assert {"circuit", "hillside", "original"} <= set(track_tags(chosen))
    # The original is untouched, and still picks the desert pack.
    assert "desert" in track_tags(document)
    assert choose_pack(regions, track_tags(document)).folder.name == "tier2_scatter_desert"
    arid = chosen_document(document, BuildChoices(region="arid"))
    assert track_tags(arid)[0] == "arid"


def test_a_chosen_band_scheme_overrides_and_can_go_back_to_green():
    document = _cholla()
    ricard = chosen_document(document, BuildChoices(bands="blue_red"))
    assert scheme_for(track_tags(ricard)).name == "blue_red"
    back = chosen_document(ricard, BuildChoices(bands="green"))
    assert scheme_for(track_tags(back)).name == "green"
    assert "blue-red-runoff" not in track_tags(back)
    # Region and bands together; a document without details gains them.
    bare = {"meta": {}}
    both = chosen_document(bare, BuildChoices(region="arid", bands="blue_red"))
    assert track_tags(both) == ("arid", "blue-red-runoff")
    assert bare == {"meta": {}}


def test_unknown_choices_are_refused():
    with pytest.raises(ChoiceError, match="no region 'lunar'"):
        check_choices(BuildChoices(region="lunar"))
    with pytest.raises(ChoiceError, match="no band scheme 'pink'"):
        chosen_document({}, BuildChoices(bands="pink"))
    with pytest.raises(ChoiceError, match="no stage lights"):
        check_choices(BuildChoices(skip=frozenset({"lights", "props"})))
    check_choices(BuildChoices(region=AUTO, skip=frozenset(STAGES)))


def test_a_region_whose_tags_all_belong_to_another_cannot_be_chosen(monkeypatch):
    first = Region("first", frozenset({"green"}), frozenset())
    second = Region("second", frozenset({"green"}), frozenset())
    regions = Regions(((Path("a"), first), (Path("b"), second)), Path("a"), 0.5)
    monkeypatch.setattr(choices_module, "load_regions", lambda: regions)
    with pytest.raises(ChoiceError, match="no tag of its own"):
        chosen_document({}, BuildChoices(region="second"))


def test_without_stages_drops_only_the_named_dressing(tmp_path):
    plan = prepare(_document(), _package(tmp_path))
    assert without_stages(plan, frozenset()) is plan
    bare = without_stages(plan, frozenset({"edges", "runoff", "scatter", "props", "terrain"}))
    assert (bare.edges, bare.runoff, bare.scatter, bare.props) == (None, None, None, None)
    assert bare.road == plan.road
    assert bare.markings == plan.markings
    some = without_stages(plan, frozenset({"props"}))
    assert some.props is None
    assert some.edges is plan.edges


def test_planned_applies_preset_terrain_and_stages(tmp_path):
    package = _package(tmp_path)
    plain = planned(_document(), package, BuildChoices())
    assert plain.preset == load_presets().get()
    assert plain.terrain is None
    chosen = BuildChoices(preset="low", skip=frozenset({"scatter"}))
    low = planned(_document(), package, chosen, TerrainSources())
    assert low.preset.name == "low"
    assert low.scatter is None
    assert low.terrain is not None
    no_terrain = BuildChoices(skip=frozenset({"terrain"}))
    assert planned(_document(), package, no_terrain, TerrainSources()).terrain is None
    with pytest.raises(PresetError):
        planned(_document(), package, BuildChoices(preset="ultra"))


def test_command_line_choices_round_trip():
    # The panel shows choice_arguments; parsing them gives the same choices back.
    parser = argparse.ArgumentParser()
    add_choice_arguments(parser)
    assert choices_from(parser.parse_args([])) == BuildChoices()
    assert choice_arguments(BuildChoices()) == []
    chosen = BuildChoices("temperate", "blue_red", "high", frozenset({"props", "edges"}))
    args = choice_arguments(chosen)
    assert args == [
        "--region", "temperate", "--bands", "blue_red", "--preset", "high",
        "--skip", "edges,props",
    ]  # fmt: skip
    assert choices_from(parser.parse_args(args)) == chosen
    spaced = parser.parse_args(["--skip", " props, ", "--skip", "edges"])
    assert choices_from(spaced).skip == {"props", "edges"}
    with pytest.raises(ChoiceError, match="no stage lights"):
        choices_from(parser.parse_args(["--skip", "lights"]))


def test_export_track_uses_the_chosen_preset_and_refuses_an_unknown_one(tmp_path):
    # T-37, T-103: the preset is a build choice; an unknown name writes nothing.
    source = write_folder(tmp_path / "src" / "demo", package_files())
    low_options = ExportOptions(choices=BuildChoices(preset="low"))
    low = export_track(_document(), source, tmp_path / "out", low_options)
    assert low["export"]["preset"] == "low"
    ultra = ExportOptions(choices=BuildChoices(preset="ultra"))
    with pytest.raises(PresetError):
        export_track(_document(), source, tmp_path / "out2", ultra)
    assert not (tmp_path / "out2").exists()
    lunar = ExportOptions(choices=BuildChoices(region="lunar"))
    with pytest.raises(ChoiceError):
        export_track(_document(), source, tmp_path / "out3", lunar)
