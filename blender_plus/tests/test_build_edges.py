"""Kerbs and barriers in the plan, the kn5 and the output checks (T-31, T-36; FR-7, FR-6, FR-22)."""

from dataclasses import replace

import numpy as np
import pytest

from barrier_scene import scene_reads, with_scene_barriers
from builders import DummySpec, MeshSpec, kn5_bytes, package_files, sample_tree, write_folder
from stb_plus.build import (
    EDGE_GROUP,
    EdgeBuild,
    build_edges,
    edge_check,
    edge_problems,
    export_package,
    physics_meshes,
    prepare,
    with_barriers,
    with_edges,
    with_kerbs,
)
from stb_plus.build.edge_check import cover_problems
from stb_plus.build.edge_look import (
    default_edge_look,
    edge_licence_files,
    edge_material,
    edge_textures,
    tile_m,
)
from stb_plus.build.edge_mesh import EdgeMesh
from stb_plus.build.edges import covered_kerbs, covered_walls, uncovered_area
from stb_plus.build.kn5_export import PolishedModel
from stb_plus.core import SurfaceIndex, load_package, open_source, read_kn5
from stb_plus.core.source import FolderSource
from test_build_kerbs import with_scene_kerbs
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


def with_scene_edges(plan, package):
    """`plan` with its barriers, then its kerbs, as the scene's node groups build them."""
    return with_scene_kerbs(with_scene_barriers(plan, package), package)


def test_prepare_plans_kerbs_and_barriers_that_only_the_scene_builds(tmp_path):
    edges = prepare(_edge_document(), _package(tmp_path)).edges
    # Frames for the .blend's groups: no mesh and nothing hidden yet; the walls' fit is known.
    assert edges.meshes == []
    assert [f.element for f in edges.kerb_plan.frames] == ["k1"]
    assert [f.element for f in edges.barrier_plan.frames] == ["w1"]
    assert (edges.kerbs, edges.barriers.passed, edges.hidden) == (None, True, ())
    assert with_kerbs(replace(edges, kerb_plan=None), [], []) == replace(edges, kerb_plan=None)
    bare = replace(edges, barrier_plan=None)
    assert with_barriers(bare, [], []) == bare
    # A planned wall the scene did not build fails the edges.
    unbuilt = with_barriers(edges, [], [])
    assert unbuilt.barriers.unread == 1
    assert unbuilt.problems() == [f"barriers do not fit the physics walls: {unbuilt.barriers}"]


def test_prepare_builds_kerbs_and_barriers_and_names_what_they_cover(tmp_path):
    package = _package(tmp_path)
    plan = with_scene_edges(prepare(_edge_document(), package), package)
    edges = plan.edges
    assert [m.name for m in edges.meshes] == ["polish_barrier_w1_0", "polish_kerb_k1_0"]
    assert edges.kerbs.passed
    assert edges.barriers.passed
    # The kerb covers only part of its 10 m physics strip, the wall only part of its own.
    assert edges.hidden == ()
    assert edges.problems() == []
    assert edges.look is not None


def test_physics_the_edges_cover_is_hidden(tmp_path):
    short_kerb = replace(KERB, name="2KERB1")
    short_kerb.positions = [[1, 0, 3.0], [7, 0, 3.0], [7, 0, 1.8], [1, 0, 1.8]]
    package = _package(tmp_path, extra=[short_kerb, _wall_spec("2WALL1", x=(1, 7))])
    plan = with_scene_edges(prepare(_edge_document(), package), package)
    assert plan.edges.hidden == ("2KERB1", "2WALL1")


def test_no_kerbs_or_walls_build_nothing(tmp_path):
    package = _package(tmp_path)
    plan = prepare(_document(), package)
    assert plan.edges.meshes == []
    assert (plan.edges.kerbs, plan.edges.barriers, plan.edges.hidden) == (None, None, ())


def test_kerbs_without_kerb_physics_are_not_built(tmp_path):
    files = package_files()
    files["demo.kn5"] = kn5_bytes(sample_tree(), materials=MATERIALS)
    package = load_package(FolderSource(write_folder(tmp_path / "demo", files)))
    document = _edge_document()
    del document["walls"]
    edges = prepare(document, package).edges
    assert (edges.meshes, edges.kerb_plan, edges.look) == ([], None, None)


def test_failed_fits_are_problems():
    report_kerbs = type("R", (), {"passed": False, "__repr__": lambda self: "kerbs"})()
    report_walls = type("R", (), {"passed": False, "__repr__": lambda self: "walls"})()
    problems = EdgeBuild([], report_kerbs, report_walls, ()).problems()
    assert len(problems) == 2
    assert EdgeBuild([], None, None, ()).licence_files() == {}


def test_uncovered_area_measures_the_triangles_left_bare(tmp_path):
    package = _package(tmp_path)
    plan = with_scene_edges(prepare(_edge_document(), package), package)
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
    plan = with_scene_edges(prepare(document, package), package)
    report = export_package(plan, package, source, tmp_path / "out")
    return report, load_package(open_source(report.folder))


def test_export_adds_the_edge_group_with_the_pack_materials(tmp_path):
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
        "polish_concrete",
        "polish_kerb",
    ]
    # Appended after the editor's materials and the road's, with their four textures.
    assert [m.name for m in kn5.materials[: len(MATERIALS)]] == list(MATERIALS)
    assert {t.name for t in kn5.textures} >= {
        "polish_kerb_diff.dds",
        "polish_kerb_nm.dds",
        "polish_concrete_diff.dds",
        "polish_concrete_nm.dds",
    }
    licence = (report.folder / "LICENSES" / "tier2_edges.txt").read_text(encoding="utf-8")
    assert "CC0" in licence
    # CSP sees the kerb as kerb and the barrier as wall: both take rain as smooth.
    config = (report.folder / "extension" / "ext_config.ini").read_text(encoding="ascii")
    smooth = next(line for line in config.splitlines() if line.startswith("SMOOTH_MATERIALS="))
    assert {"polish_kerb", "polish_concrete"} <= set(smooth.split("=")[1].split(", "))
    hidden = {m.node.name: m.node.mesh for m in physics_meshes(after)}
    assert not hidden["2KERB1"].visible
    assert hidden["1KERB0"].visible


def test_a_catch_fence_only_track_exports_with_fence_and_steel(tmp_path):
    # The export brings its own materials, so no editor wall material is needed (T-36).
    package = _package(tmp_path, materials=("road", "kerb", "wall_catchfence"))
    document = _edge_document()
    document["walls"][0]["kind"] = "catchFence"
    report, after = _written(tmp_path, document, package)
    assert report.passed, report.problems
    kn5 = after.models[0].kn5
    group = kn5.root.children[-1]
    assert {kn5.materials[c.mesh.material_id].name for c in group.children} == {
        "polish_kerb",
        "polish_fence",
        "polish_steel",
    }
    fence = next(m for m in kn5.materials if m.name == "polish_fence")
    assert fence.alpha_tested
    assert fence.properties["ksAlphaRef"] == 0.5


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
    kerb_id = group.children[0].mesh.material_id
    materials[kerb_id] = replace(materials[kerb_id], shader="ksFancy")
    root = replace(kn5.root, children=(*kn5.root.children[:-1], group))
    model = replace(after.models[0], kn5=replace(kn5, root=root, materials=tuple(materials)))
    monkeypatch.setattr(edge_check, "MAX_MESH_VERTICES", 3)
    problems = edge_problems(replace(after, models=[model]), [])
    assert "edge mesh 9KERB9 would be physical" in problems
    assert "edge mesh 9KERB9 uses ksFancy, not stock" in problems
    assert any("vertices" in p for p in problems)


def _edge(material):
    """A one-triangle edge mesh drawn with `material`."""
    positions = np.array([[0.0, 0, 0], [1.0, 0, 0], [0.0, 0, 1.0]])
    return EdgeMesh(
        "polish_kerb_k_0", "k", material, positions, positions[:, :2], np.array([[0, 2, 1]])
    )


def test_with_edges_joins_the_road_model_and_refuses_name_clashes():
    plain = read_kn5(kn5_bytes(DummySpec("root"), materials=("road",)))
    road = read_kn5(
        kn5_bytes(DummySpec("root", children=[DummySpec("polish_road")]), materials=("road",))
    )
    models = [PolishedModel("a.kn5", plain), PolishedModel("b.kn5", road)]
    assert [m.file for m in with_edges(models, [], ())] == ["a.kn5", "b.kn5"]
    out = with_edges(models, [_edge("polish_steel")], ())
    assert out[0].kn5.materials == plain.materials
    assert out[0].kn5.root.children == ()
    assert [m.name for m in out[1].kn5.materials] == ["road", "polish_steel"]
    assert out[1].kn5.root.children[-1].name == EDGE_GROUP
    # No road anywhere: the first model takes them.
    alone = with_edges([PolishedModel("a.kn5", plain)], [_edge("polish_steel")], ())
    assert alone[0].kn5.root.children[-1].name == EDGE_GROUP
    taken = read_kn5(kn5_bytes(DummySpec("root"), materials=("polish_steel",)))
    with pytest.raises(ValueError, match="already has"):
        with_edges(
            [PolishedModel("a.kn5", taken)], [_edge("polish_steel")], (), default_edge_look()
        )


def test_edge_textures_load_once_per_role_and_licence_is_named():
    look = default_edge_look()
    names = [t.name for t in edge_textures(look, ["polish_steel", "polish_fence", "polish_steel"])]
    assert names == ["polish_steel_diff.dds", "polish_steel_nm.dds", "polish_fence_diff.dds"]
    assert list(edge_licence_files(look)) == ["LICENSES/tier2_edges.txt"]
    assert tile_m(look, "polish_fence") == pytest.approx(0.5)  # the groups' UV repeat
    material = edge_material(look, "polish_kerb")
    assert material.shader == "ksPerPixelNM"
    assert material.sampler_slots == {"txDiffuse": 0, "txNormal": 1}


def test_build_edges_alone_hides_nothing_until_the_scene_builds(tmp_path):
    package = _package(tmp_path, extra=[_wall_spec("2WALL1", x=(1, 7))])
    plan = prepare(_edge_document(), package)
    meshes = physics_meshes(package)
    edges = build_edges(_edge_document(), plan.grid, meshes, 0.02)
    assert edges.hidden == ()
    built = with_barriers(edges, scene_reads(edges.barrier_plan), meshes)
    assert built.hidden == ("2WALL1",)
