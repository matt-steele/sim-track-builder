"""Kerbs and barriers in the plan, the kn5 and the output checks (T-31; FR-7, FR-6, FR-22)."""

from dataclasses import replace

import numpy as np
import pytest

from builders import DummySpec, MeshSpec, kn5_bytes, package_files, sample_tree, write_folder
from stb_plus.build import (
    EDGE_GROUP,
    EdgeBuild,
    build_edges,
    edge_check,
    edge_objects,
    edge_problems,
    export_package,
    physics_meshes,
    prepare,
    with_edges,
)
from stb_plus.build.edge_check import cover_problems
from stb_plus.build.edges import covered_kerbs, covered_walls, uncovered_area
from stb_plus.build.kn5_export import PolishedModel
from stb_plus.core import SurfaceIndex, load_package, open_source, read_kn5
from stb_plus.core.source import FolderSource
from test_build_kn5_export import _document

MATERIALS = ("road", "kerb", "wall_concrete")

# The demo road runs along +x at z = 5 with 2 m half widths: its left edge is z = 3.
KERB = MeshSpec(
    "1KERB0",
    [[0, 0, 3.0], [10, 0, 3.0], [10, 0, 1.8], [0, 0, 1.8]],
    [0, 1, 2, 0, 2, 3],
    material_id=1,
)


def _wall_spec(name="1WALL0", z=1.0, x=(0, 9)):
    """An editor-style wall strip along x at `z`, 1 m stations, top 1 and foot -0.3."""
    positions, indices = [], []
    for value in range(x[0], x[1] + 1):
        positions += [[float(value), 1.0, z], [float(value), -0.3, z]]
    for i in range(x[1] - x[0]):
        a, b, c, d = 2 * i, 2 * i + 1, 2 * i + 2, 2 * i + 3
        indices += [a, b, d, a, d, c]
    return MeshSpec(name, positions, indices, material_id=2)


def _package(tmp_path, extra=(), materials=MATERIALS):
    files = package_files()
    tree = sample_tree()
    tree.children += [KERB, _wall_spec(), *extra]
    files["demo.kn5"] = kn5_bytes(tree, materials=materials)
    return load_package(FolderSource(write_folder(tmp_path / "demo", files)))


def _edge_document():
    document = _document()
    document["meta"]["lapLengthM"] = 6.0
    document["kerbs"] = [
        {"id": "k1", "side": "left", "profile": "flat", "widthM": 1.2, "heightM": 0.0}
        | {"sRange": [0.0, 6.0]}
    ]
    document["walls"] = [
        {"id": "w1", "side": "left", "kind": "concrete", "offsetM": 2.0, "heightM": 1.0}
        | {"sRange": [0.0, 6.0]}
    ]
    return document


def test_prepare_builds_kerbs_and_barriers_and_names_what_they_cover(tmp_path):
    plan = prepare(_edge_document(), _package(tmp_path))
    edges = plan.edges
    assert [m.name for m in edges.meshes] == ["polish_kerb_k1_0", "polish_barrier_w1_0"]
    assert edges.kerbs.passed
    assert edges.barriers.passed
    # The kerb covers only part of its 10 m physics strip, the wall only part of its own.
    assert edges.hidden == ()
    assert edges.problems() == []
    objects = edge_objects(plan)
    assert [o.tags["stb_material"] for o in objects] == ["kerb", "wall_concrete"]
    assert objects[0].vertices[:, 2].max() == pytest.approx(0.0, abs=1e-9)  # Blender z up


def test_physics_the_edges_cover_is_hidden(tmp_path):
    short_kerb = replace(KERB, name="2KERB1")
    short_kerb.positions = [[1, 0, 3.0], [7, 0, 3.0], [7, 0, 1.8], [1, 0, 1.8]]
    package = _package(tmp_path, extra=[short_kerb, _wall_spec("2WALL1", x=(1, 7))])
    plan = prepare(_edge_document(), package)
    assert plan.edges.hidden == ("2KERB1", "2WALL1")


def test_no_kerbs_or_walls_build_nothing(tmp_path):
    package = _package(tmp_path)
    plan = prepare(_document(), package)
    assert plan.edges.meshes == []
    assert (plan.edges.kerbs, plan.edges.barriers, plan.edges.hidden) == (None, None, ())
    assert edge_objects(replace(plan, edges=None)) == []


def test_kerbs_without_kerb_physics_are_not_built(tmp_path):
    files = package_files()
    files["demo.kn5"] = kn5_bytes(sample_tree(), materials=MATERIALS)
    package = load_package(FolderSource(write_folder(tmp_path / "demo", files)))
    document = _edge_document()
    del document["walls"]
    assert prepare(document, package).edges.meshes == []


def test_failed_fits_are_problems():
    report_kerbs = type("R", (), {"passed": False, "__repr__": lambda self: "kerbs"})()
    report_walls = type("R", (), {"passed": False, "__repr__": lambda self: "walls"})()
    problems = EdgeBuild([], report_kerbs, report_walls, ()).problems()
    assert len(problems) == 2


def test_uncovered_area_measures_the_triangles_left_bare(tmp_path):
    package = _package(tmp_path)
    plan = prepare(_edge_document(), package)
    (kerb,) = [m for m in physics_meshes(package) if m.surface == "KERB"]
    kerbs = [m for m in plan.edges.meshes if m.name.startswith("polish_kerb_")]
    assert covered_kerbs(kerbs, [kerb]) == []
    assert covered_kerbs([], [kerb]) == []
    assert covered_walls([], physics_meshes(package)) == []
    index = SurfaceIndex(np.concatenate([m.positions[m.triangles] for m in kerbs]), 1.0)
    # One physics triangle's centre (x 3.3) is under the kerb; the other's (x 6.7, where
    # the kerb has tapered to 0.2 m) is not: 6 m2 left bare.
    assert uncovered_area(kerb, index) == pytest.approx(6.0)


def _written(tmp_path, document, package):
    source = FolderSource(tmp_path / "demo")
    report = export_package(prepare(document, package), package, source, tmp_path / "out")
    return report, load_package(open_source(report.folder))


def test_export_adds_the_edge_group_with_the_editor_materials(tmp_path):
    short_kerb = replace(KERB, name="2KERB1")
    short_kerb.positions = [[1, 0, 3.0], [7, 0, 3.0], [7, 0, 1.8], [1, 0, 1.8]]
    package = _package(tmp_path, extra=[short_kerb, _wall_spec("2WALL1", x=(1, 7))])
    report, after = _written(tmp_path, _edge_document(), package)
    assert report.passed, report.problems
    assert report.edge_meshes == 2
    assert report.hidden == ["1ROAD0", "2KERB1", "2WALL1"]
    kn5 = after.models[0].kn5
    group = kn5.root.children[-1]
    assert group.name == EDGE_GROUP
    assert [kn5.materials[c.mesh.material_id].name for c in group.children] == [
        "kerb",
        "wall_concrete",
    ]
    hidden = {m.node.name: m.node.mesh for m in physics_meshes(after)}
    assert not hidden["2KERB1"].visible
    assert hidden["1KERB0"].visible


def test_a_catch_fence_only_track_exports_without_other_wall_materials(tmp_path):
    # The editor writes no wall_armco when no wall is armco: fence posts must not need it.
    package = _package(tmp_path, materials=("road", "kerb", "wall_catchfence"))
    document = _edge_document()
    document["walls"][0]["kind"] = "catchFence"
    report, after = _written(tmp_path, document, package)
    assert report.passed, report.problems
    kn5 = after.models[0].kn5
    group = kn5.root.children[-1]
    assert {kn5.materials[c.mesh.material_id].name for c in group.children} == {
        "kerb",
        "wall_catchfence",
    }


def test_edge_check_flags_uncovered_hidden_meshes_and_a_missing_group(tmp_path):
    package = _package(tmp_path)
    _, after = _written(tmp_path, _edge_document(), package)
    meshes = physics_meshes(after)
    long_kerb = [m for m in meshes if m.node.name == "1KERB0"]
    wall = [m for m in meshes if m.node.name == "1WALL0"]
    assert edge_problems(after, long_kerb + wall) == [
        "physics mesh 1KERB0 is hidden but not covered (kerbs: 0.05 m2 slack, walls: 0.5 m)",
        "physics mesh 1WALL0 is hidden but not covered (kerbs: 0.05 m2 slack, walls: 0.5 m)",
    ]
    bare = load_package(FolderSource(tmp_path / "demo"))
    assert edge_problems(bare, long_kerb) == [
        f"physics meshes hidden but no {EDGE_GROUP} group in the output"
    ]
    assert cover_problems([], []) == []


def test_edge_check_flags_size_naming_and_shader(tmp_path, monkeypatch):
    package = _package(tmp_path)
    _, after = _written(tmp_path, _edge_document(), package)
    kn5 = after.models[0].kn5
    group = kn5.root.children[-1]
    renamed = replace(group.children[0], name="9KERB9")
    group = replace(group, children=(renamed, *group.children[1:]))
    materials = list(kn5.materials)
    materials[1] = replace(materials[1], shader="ksFancy")
    root = replace(kn5.root, children=(*kn5.root.children[:-1], group))
    model = replace(after.models[0], kn5=replace(kn5, root=root, materials=tuple(materials)))
    monkeypatch.setattr(edge_check, "MAX_MESH_VERTICES", 3)
    problems = edge_problems(replace(after, models=[model]), [])
    assert "edge mesh 9KERB9 would be physical" in problems
    assert "edge mesh 9KERB9 uses ksFancy, not stock" in problems
    assert any("vertices" in p for p in problems)


def test_with_edges_needs_a_model_with_the_materials():
    kn5 = read_kn5(kn5_bytes(DummySpec("root"), materials=("road",)))
    models = [PolishedModel("demo.kn5", kn5)]
    assert [m.file for m in with_edges(models, [], ())] == ["demo.kn5"]
    edge = type("E", (), {"material": "kerb"})()
    with pytest.raises(ValueError, match="no model has the edge materials"):
        with_edges(models, [edge], ())


def test_build_edges_alone_reports_hidden_sorted(tmp_path):
    package = _package(tmp_path, extra=[_wall_spec("2WALL1", x=(1, 7))])
    plan = prepare(_edge_document(), package)
    edges = build_edges(_edge_document(), plan.grid, physics_meshes(package), 0.02)
    assert edges.hidden == ("2WALL1",)
