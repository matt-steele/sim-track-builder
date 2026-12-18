"""The editor's tree bands and tree cards on arid tracks (T-77; FR-8, FR-22)."""

from dataclasses import replace
from types import SimpleNamespace

import numpy as np

from builders import MeshSpec, kn5_bytes, package_files, sample_tree, write_folder
from stb_plus.build import RoadGrid, export_package, prepare, shown_visuals
from stb_plus.build.editor_trees import (
    band_lookup,
    band_mix_lookup,
    hidden_drawn_problems,
    hidden_trees,
)
from stb_plus.core import load_package, open_source, read_kn5
from stb_plus.core.source import FolderSource
from test_build_kn5_export import _document

S = np.arange(0.0, 100.0, 10.0)
"""Lap distance of each of the grid's ten rows (a 100 m lap)."""


def _grid():
    positions = np.zeros((len(S), 3, 3))
    return RoadGrid(positions, np.zeros((len(S), 3, 2)), S, True)


def _band(side, s_range, near=10.0, depth=20.0):
    return {"side": side, "sRange": s_range, "fromRoadM": near, "depthM": depth}


def test_band_lookup_takes_side_stretch_and_distance_from_the_edge():
    lookup = band_lookup({"scenery": [_band("left", [20.0, 40.0])]}, _grid())
    # Edge points 0-9 are the right edges of rows 0-9, 10-19 the left edges.
    edge = np.array([12, 13, 14, 2, 15, 13, 13])
    distance = np.array([15.0, 10.0, 30.0, 15.0, 15.0, 9.0, 31.0])
    assert lookup(edge, distance).tolist() == [True, True, True, False, False, False, False]


def test_a_band_running_backwards_wraps_past_the_start_line():
    lookup = band_lookup({"scenery": [_band("right", [80.0, 10.0])]}, _grid())
    edge = np.array([9, 0, 1, 5])
    assert lookup(edge, np.full(4, 15.0)).tolist() == [True, True, True, False]


def test_no_bands_means_no_lookup():
    assert band_lookup({}, _grid()) is None
    assert band_lookup({"scenery": [_band("middle", [0, 1]), "x"]}, _grid()) is None


def test_band_mix_gives_each_point_its_bands_density_and_normalised_mix():
    near = {**_band("left", [20.0, 40.0]), "densityPerHa": 300.0, "mix": {"pine": 3, "shrub": 1}}
    far = {**_band("left", [20.0, 40.0], near=40.0), "densityPerHa": 100.0, "mix": {}}
    lookup = band_mix_lookup({"scenery": [near, far, "x"]}, _grid())
    found = lookup(np.array([12, 2, 12, 12]), np.array([15.0, 15.0, 50.0, 5.0]))
    assert found.density_per_ha.tolist() == [300.0, 0.0, 100.0, 0.0]
    assert found.mix[0].tolist() == [0.0, 0.75, 0.0, 0.25]
    assert found.mix[2].tolist() == [0.0] * 4
    assert found.mix[1].tolist() == [0.0] * 4


def test_no_bands_means_no_mix_lookup():
    assert band_mix_lookup({}, _grid()) is None


def _scatter(replaces, bands=True):
    site = SimpleNamespace(in_band=(lambda edge, distance: edge) if bands else None)
    return SimpleNamespace(pack=SimpleNamespace(replaces_trees=replaces), site=site)


def _package(tmp_path):
    return load_package(FolderSource(write_folder(tmp_path / "demo", package_files())))


def test_the_editor_trees_are_hidden_only_when_the_pack_replaces_them(tmp_path):
    package = _package(tmp_path)
    assert hidden_trees(_scatter(True), package) == ["TREES_0"]
    assert hidden_trees(_scatter(False), package) == []
    assert hidden_trees(None, package) == []
    # With no tree bands the pack's trees have nowhere to stand: the editor's stay.
    assert hidden_trees(_scatter(True, bands=False), package) == []


def test_a_hidden_tree_that_still_draws_is_a_problem():
    root = read_kn5(kn5_bytes(sample_tree())).root
    nodes = [node for node, _ in root.walk()]
    problems = hidden_drawn_problems(nodes, frozenset({"TREES_0", "1ROAD0"}))
    assert problems == ["editor tree mesh TREES_0 is hidden but still drawn"]
    assert hidden_drawn_problems(nodes, frozenset()) == []


def _desert(bands=True):
    document = _document()
    document["meta"]["details"] = {"tags": ["desert"]}
    if bands:
        document["scenery"] = [_band("left", [0.0, 50.0])]
    return document


def test_the_blend_draws_no_editor_trees_on_an_arid_track(tmp_path):
    package = _package(tmp_path)
    arid = prepare(_desert(), package)
    assert "TREES_0" in [v.name for v in arid.visual]
    assert "TREES_0" not in [v.name for v in shown_visuals(arid)]
    # A green track with no tree bands keeps the editor's trees, as does an arid one.
    green = prepare(_document(), package)
    assert shown_visuals(green) == green.visual
    bare = prepare(_desert(bands=False), package)
    assert shown_visuals(bare) == bare.visual
    assert shown_visuals(replace(green, scatter=None)) == green.visual


def test_an_arid_export_hides_the_editor_trees_and_passes(tmp_path):
    files = package_files()
    tree = sample_tree()
    grass = MeshSpec(
        "1GRASS0", [[-40, 0, -40], [50, 0, -40], [50, 0, 50], [-40, 0, 50]], [0, 2, 1, 0, 3, 2], 1
    )
    tree.children.append(grass)
    files["demo.kn5"] = kn5_bytes(tree, materials=("road", "grass"))
    source = FolderSource(write_folder(tmp_path / "demo", files))
    package = load_package(source)
    report = export_package(prepare(_desert(), package), package, source, tmp_path / "out")
    assert report.passed, report.problems
    assert "TREES_0" in report.hidden
    after = load_package(open_source(report.folder))
    trees = next(n for n, _ in after.models[0].kn5.root.walk() if n.name == "TREES_0")
    assert (trees.mesh.visible, trees.mesh.renderable) == (False, False)
