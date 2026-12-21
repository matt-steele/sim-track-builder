"""Build choices: region, preset and stages (T-103, FR-29)."""

import argparse
import json
from pathlib import Path

import pytest

from builders import package_files, write_folder
from stb_plus.build import (
    AUTO,
    MAX_EROSION,
    MAX_SEED,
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
    terrain_options,
    without_stages,
)
from stb_plus.build import choices as choices_module
from stb_plus.build.choices import preset_for, saved_region
from stb_plus.cli_choices import add_choice_arguments, choice_arguments, choices_from
from stb_plus.core import load_package
from stb_plus.core.source import FolderSource
from stb_plus.presets import PresetError, load_presets
from stb_plus.scatter import Region, Regions, choose_pack, load_regions, track_biome, track_tags
from stb_plus.terrain import TerrainOptions, TerrainSources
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
    assert lists.regions == ("arid", "forest", "tropical", "temperate")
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


def test_a_document_without_details_gains_the_chosen_region_tag():
    bare = {"meta": {}}
    chosen = chosen_document(bare, BuildChoices(region="arid"))
    assert track_tags(chosen) == ("arid",)
    assert bare == {"meta": {}}


def _with_biome(document, biome):
    chosen = _cholla()
    chosen["meta"].setdefault("details", {})["biome"] = biome
    return chosen


def test_the_saved_biome_overrides_the_tags_when_the_choice_is_auto():
    # Cholla is tagged desert; a saved Temperate biome wins over the tag.
    regions = load_regions()
    document = _with_biome(_cholla(), "Temperate")
    assert track_biome(document) == "temperate"
    chosen = chosen_document(document, BuildChoices())
    assert choose_pack(regions, track_tags(chosen)).folder.name == "tier2_scatter_temperate"
    # An explicit choice still beats the saved biome.
    arid = chosen_document(document, BuildChoices(region="arid"))
    assert choose_pack(regions, track_tags(arid)).folder.name == "tier2_scatter_desert"


def test_no_saved_biome_or_an_unlisted_one_leaves_the_document_alone():
    assert track_biome({}) == ""
    assert saved_region(_cholla()) == AUTO
    for biome in ("", "arctic", 3):
        document = _with_biome(_cholla(), biome)
        assert saved_region(document) == AUTO
        assert chosen_document(document, BuildChoices()) is document


def test_unknown_choices_are_refused():
    with pytest.raises(ChoiceError, match="no region 'lunar'"):
        check_choices(BuildChoices(region="lunar"))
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


def test_the_presets_scatter_density_reaches_the_placement(tmp_path, monkeypatch):
    package = _package(tmp_path)
    seen = []

    def spy(scatter, density_scale=1.0):
        seen.append(density_scale)
        return scatter

    monkeypatch.setattr(choices_module, "placed", spy)
    for name in ("low", "medium", "high"):
        planned(_document(), package, BuildChoices(preset=name))
    # TP-122: a cheaper preset keeps a smaller share of the scatter, and High keeps all of it.
    assert seen == [load_presets().get(name).scatter_density for name in ("low", "medium", "high")]
    assert 0 < seen[0] < seen[1] < seen[2] == 1.0


def test_the_erosion_choice_reaches_the_terrain(tmp_path):
    # T-116: strength and seed are the terrain stage's exposed parameters.
    assert terrain_options(BuildChoices()) == TerrainOptions()
    assert terrain_options(BuildChoices(preset="low")).relief_px == 1024
    chosen = terrain_options(BuildChoices(erosion=2.0, erosion_seed=7)).erosion
    assert chosen is not None
    assert (chosen.strength, chosen.seed) == (2.0, 7)
    package = _package(tmp_path)
    eroded = planned(_document(), package, BuildChoices(), TerrainSources())
    plain = planned(_document(), package, BuildChoices(erosion=0.0), TerrainSources())
    assert eroded.terrain is not None
    assert plain.terrain is not None
    assert eroded.terrain.build.work is not None
    assert plain.terrain.build.work is None


@pytest.mark.parametrize(
    "choices",
    [
        BuildChoices(erosion=-0.1),
        BuildChoices(erosion=MAX_EROSION + 0.1),
        BuildChoices(erosion=float("nan")),
        BuildChoices(erosion_seed=-1),
        BuildChoices(erosion_seed=MAX_SEED + 1),
    ],
)
def test_erosion_out_of_range_is_refused(choices):
    with pytest.raises(ChoiceError, match="erosion"):
        check_choices(choices)
    check_choices(BuildChoices(erosion=MAX_EROSION, erosion_seed=MAX_SEED))


def test_command_line_choices_round_trip():
    # The panel shows choice_arguments; parsing them gives the same choices back.
    parser = argparse.ArgumentParser()
    add_choice_arguments(parser)
    assert choices_from(parser.parse_args([])) == BuildChoices()
    assert choice_arguments(BuildChoices()) == []
    chosen = BuildChoices("temperate", "high", frozenset({"props", "edges"}), 1.5, 42)
    args = choice_arguments(chosen)
    assert args == [
        "--region", "temperate", "--preset", "high",
        "--skip", "edges,props", "--erosion", "1.5", "--erosion-seed", "42",
    ]  # fmt: skip
    assert choices_from(parser.parse_args(args)) == chosen
    # An erosion with many digits comes back to the bit, not rounded to six.
    exact = BuildChoices(erosion=1.23456789)
    assert choices_from(parser.parse_args(choice_arguments(exact))) == exact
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


def test_preset_for_reads_the_tracks_saved_choice_unless_one_is_picked():
    doc = {
        "meta": {
            "details": {"performancePreset": "low", "performanceOverrides": {"lodScalePct": 200}}
        }
    }
    saved = preset_for(doc, BuildChoices())
    assert saved.name == "low"
    assert (
        saved.lod_out_m["polish_edges"] == 2 * load_presets().get("low").lod_out_m["polish_edges"]
    )
    assert preset_for(doc, BuildChoices(preset="high")).name == "high"
    assert preset_for({}, BuildChoices()) == load_presets().get()
    # The terrain's relief cap follows the resolved preset.
    assert terrain_options(BuildChoices(), saved).relief_px == 1024
