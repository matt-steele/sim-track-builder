"""The draw cost of a package against a preset's budgets (T-38, FR-17)."""

from dataclasses import replace

import numpy as np
import pytest

from builders import package_files, write_folder
from stb_plus.budgets import kn5_cost
from stb_plus.budgets.measure import ROAD_WEAR_TEXTURES
from stb_plus.core import Texture, write_kn5
from stb_plus.budgets import budget_problems, budget_report, budget_rows, draws, package_cost
from stb_plus.build import export_package, prepare
from stb_plus.core import NODE_MESH, Mesh, Node, load_package
from stb_plus.core.source import FolderSource
from stb_plus.presets import Budgets, Preset, default_preset
from test_build_kn5_export import _document

ROOMY = Budgets(10**9, 10**9, 10**9, 10**9, 0xFFFF, 10**9, 10**9)


@pytest.fixture
def demo(tmp_path):
    """(source, package) of the demo track."""
    source = FolderSource(write_folder(tmp_path / "src" / "demo", package_files()))
    return source, load_package(source)


def _mesh(vertices: int, triangles: int, visible: bool = True) -> Mesh:
    return Mesh(
        cast_shadows=True,
        visible=visible,
        transparent=False,
        vertices=np.zeros((vertices, 11), dtype=np.float32),
        indices=np.zeros(triangles * 3, dtype=np.uint16),
        material_id=0,
        layer=0,
        lod_in=0.0,
        lod_out=0.0,
        sphere=(0.0, 0.0, 0.0, 1.0),
        renderable=True,
    )


def test_draws_needs_active_visible_and_renderable():
    mesh = _mesh(3, 1)
    assert draws(Node(NODE_MESH, "a", True, mesh=mesh))
    assert not draws(Node(NODE_MESH, "a", False, mesh=mesh))
    assert not draws(Node(NODE_MESH, "a", True, mesh=replace(mesh, visible=False)))
    assert not draws(Node(NODE_MESH, "a", True, mesh=replace(mesh, renderable=False)))
    assert not draws(Node(NODE_MESH, "a", True))


def test_package_cost_counts_only_what_draws(demo):
    _, package = demo
    cost = package_cost(package)
    drawn = [node for m in package.models for node, _ in m.kn5.root.walk() if draws(node)]
    assert cost.draw_calls == len(drawn) > 0
    assert cost.drawn_triangles == sum(len(n.mesh.indices) // 3 for n in drawn)
    assert cost.materials == sum(len(m.kn5.materials) for m in package.models)
    assert cost.texture_bytes == sum(len(t.data) for m in package.models for t in m.kn5.textures)
    assert cost.mesh_vertices == max(len(n.mesh.vertices) for n in drawn)
    assert cost.largest_mesh.startswith(f"{package.models[0].file}/")


def test_package_cost_measures_kn5_size_and_road_textures(demo):
    _, package = demo
    cost = package_cost(package, 1234)
    assert cost.kn5_bytes == 1234
    wear = [t for m in package.models for t in m.kn5.textures if t.name in ROAD_WEAR_TEXTURES]
    assert cost.road_texture_bytes == sum(len(t.data) for t in wear)


def test_kn5_cost_measures_the_size_on_request(demo):
    _, package = demo
    models = [(m.file, m.kn5) for m in package.models]
    assert kn5_cost(models).kn5_bytes == 0
    assert kn5_cost(models, measure_size=True).kn5_bytes == sum(
        len(write_kn5(kn5)) for _, kn5 in models
    )


def test_road_texture_names_hold_the_macro_normal():
    from stb_plus.build.road_look import TEXTURE_NAMES

    assert TEXTURE_NAMES["txNormal"] == "polish_road_macro_nm.dds"
    assert {TEXTURE_NAMES[k] for k in ("txDiffuse", "txNormal", "txMaps")} == ROAD_WEAR_TEXTURES


def test_package_cost_of_a_package_with_nothing_drawn(demo):
    _, package = demo
    model = package.models[0]
    hidden = replace(model.kn5, root=replace(model.kn5.root, children=()))
    empty = replace(package, models=(replace(model, kn5=hidden),))
    cost = package_cost(empty)
    assert (cost.draw_calls, cost.drawn_triangles, cost.mesh_vertices) == (0, 0, 0)
    assert cost.largest_mesh == ""


def test_every_budget_over_is_named(demo):
    _, package = demo
    cost = package_cost(package, 1024 * 1024)
    tight = Preset("low", {}, Budgets(0, 0, 0, 0, 0, 0, 0))
    problems = budget_problems(cost, tight)
    assert len(problems) == 6
    assert (
        problems[0] == f"budget drawnTriangles: {cost.drawn_triangles:,} over 0 in the low preset"
    )
    assert problems[3].startswith("budget textureBytes: ")
    assert " MiB over 0 MiB in the low preset" in problems[3]
    assert f"({cost.largest_mesh})" in problems[4]
    # The kn5 size and the road's wear maps are named too, in MiB.
    assert problems[5].startswith("budget kn5Bytes: ") and " MiB over 0 MiB" in problems[5]
    # The demo has no road wear maps, so that budget (0) is not exceeded.


def test_road_wear_maps_over_their_budget_are_named(demo):
    _, package = demo
    model = package.models[0]
    wear = Texture(1, "polish_road_ao.dds", b"x" * (2 * 1024 * 1024))
    loaded = replace(model.kn5, textures=(*model.kn5.textures, wear))
    cost = package_cost(replace(package, models=(replace(model, kn5=loaded),)))
    assert cost.road_texture_bytes == len(wear.data)
    preset = Preset("low", {}, replace(ROOMY, road_texture_mib=1))
    assert budget_problems(cost, preset) == [
        "budget roadTextureBytes: 2.0 MiB over 1 MiB in the low preset"
    ]


def test_a_cost_exactly_at_budget_passes(demo):
    _, package = demo
    cost = package_cost(package)
    exact = Budgets(cost.drawn_triangles, cost.draw_calls, cost.materials, 0, cost.mesh_vertices, 10**6, 10**6)
    preset = Preset("x", {}, exact)
    # texture_mib 0 is under any real texture, so only that one fails.
    assert [p.split(":")[0] for p in budget_problems(cost, preset)] == ["budget textureBytes"]
    rows = budget_rows(cost, exact)
    assert [name for name, _, _ in rows] == [
        "drawnTriangles",
        "drawCalls",
        "materials",
        "textureBytes",
        "meshVertices",
        "kn5Bytes",
        "roadTextureBytes",
    ]


def test_budget_report_is_json_ready(demo):
    _, package = demo
    cost = package_cost(package)
    report = budget_report(cost, Preset("high", {}, ROOMY))
    assert report["preset"] == "high"
    assert report["passed"] is True
    assert report["rows"]["drawCalls"] == {"used": cost.draw_calls, "budget": 10**9}
    assert budget_report(cost, Preset("low", {}, Budgets(0, 0, 0, 0, 0, 0, 0)))["passed"] is False


def test_export_fails_over_budget(demo, tmp_path):
    # FR-17: an over-budget package is a build failure, reported by name.
    source, package = demo
    tight = Preset("tight", {}, replace(default_preset().budgets, draw_calls=1))
    plan = replace(prepare(_document(), package), preset=tight)
    report = export_package(plan, package, source, tmp_path / "out")
    assert not report.passed
    used = report.budget["rows"]["drawCalls"]["used"]
    assert [p for p in report.problems if p.startswith("budget ")] == [
        f"budget drawCalls: {used:,} over 1 in the tight preset"
    ]
    assert report.as_dict()["budget"]["passed"] is False


def test_export_within_budget_reports_the_cost(demo, tmp_path):
    source, package = demo
    report = export_package(prepare(_document(), package), package, source, tmp_path / "out")
    assert report.passed, report.problems
    assert report.budget["passed"] is True
    assert report.budget["preset"] == default_preset().name
    # The kn5 row is the bytes written, not a second serialisation.
    assert report.budget["rows"]["kn5Bytes"]["used"] == sum(report.budget["kn5Bytes"].values()) > 0
