"""Auto-reduce: an export over its track budget is cut to fit, and says how (T-38, FR-17)."""

from __future__ import annotations

from dataclasses import replace

import numpy as np
import pytest

from stb_plus.budgets import kn5_cost
from stb_plus.build.export import size_report
from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.kn5_runoff import RUNOFF_GROUP
from stb_plus.build.package_compose import finished_models
from stb_plus.build.reduce import DROP_ORDER, counts, fits, reduce_to_fit
from stb_plus.build.reduce_kn5 import (
    LOD_SQUEEZE,
    MAX_JOIN_RADIUS_M,
    compact_materials,
    drop_group,
    merge_meshes,
    tighten_lods,
)
from stb_plus.core import NODE_DUMMY, NODE_MESH, Kn5, Material, Mesh, Node
from stb_plus.core.kn5_writer import MAX_MESH_VERTICES, write_kn5
from stb_plus.presets import Budgets, CarReserve, default_preset

DISTANCE = 100.0
"""Preset draw distance the test meshes were made with, metres."""
RADIUS = 2.0
"""Bounding radius the test meshes start with, metres."""


def _material(name: str, texture: str = "t.dds") -> Material:
    return Material(name, "ksPerPixel", 0, False, 0, {"ksAmbient": 0.5}, {"txDiffuse": texture})


def _mesh(x: float, material: int = 0, vertices: int = 4, distance: float = DISTANCE) -> Mesh:
    verts = np.zeros((vertices, 11), dtype=np.float32)
    verts[:, 0] = x + np.arange(vertices)
    return Mesh(
        cast_shadows=True,
        visible=True,
        transparent=False,
        vertices=verts,
        indices=np.array([0, 1, 2], dtype=np.uint16),
        material_id=material,
        layer=0,
        lod_in=0.0,
        lod_out=distance + RADIUS if distance else 0.0,
        sphere=(x, 0.0, 0.0, RADIUS),
        renderable=True,
    )


def _node(name: str, mesh: Mesh | None = None, children: tuple[Node, ...] = ()) -> Node:
    kind = NODE_MESH if mesh is not None else NODE_DUMMY
    return Node(
        kind, name, True, matrix=None if mesh else np.identity(4), mesh=mesh, children=children
    )


def _kn5(groups: dict[str, list[Node]], materials: tuple[Material, ...]) -> Kn5:
    tops = tuple(_node(name, children=tuple(kids)) for name, kids in groups.items())
    return Kn5(6, 0, (), materials, _node("root", children=tops))


def _drawn(kn5: Kn5) -> list[Node]:
    return [n for n, _ in kn5.root.walk() if n.mesh is not None]


def test_compact_shares_equal_own_materials_and_drops_unused_ones():
    mats = (
        _material("editor"),
        _material("polish_a"),
        _material("polish_b"),
        _material("polish_c", "x"),
    )
    kn5 = _kn5({"polish_g": [_node("m1", _mesh(0, 1)), _node("m2", _mesh(5, 2))]}, mats)
    out = compact_materials(kn5)
    # polish_b equals polish_a and is shared; polish_c is unused and goes; editor stays.
    assert [m.name for m in out.materials] == ["editor", "polish_a"]
    assert [n.mesh.material_id for n in _drawn(out)] == [1, 1]
    assert write_kn5(out)


def test_compact_never_touches_the_editors_own_materials():
    mats = (_material("editor_a"), _material("editor_b"))
    kn5 = _kn5({"road": [_node("m", _mesh(0, 0))]}, mats)
    assert compact_materials(kn5) is kn5


def test_merge_joins_equal_siblings_and_refits_sphere_and_lod():
    kn5 = _kn5(
        {"polish_g": [_node("a", _mesh(0)), _node("b", _mesh(10))]}, (_material("polish_a"),)
    )
    out = merge_meshes(kn5)
    (node,) = _drawn(out)
    assert node.name == "a"
    assert len(node.mesh.vertices) == 8
    assert len(node.mesh.indices) == 6
    assert node.mesh.indices.tolist() == [0, 1, 2, 4, 5, 6]
    # Bounding sphere spans x 0..13; the LOD distance stays DISTANCE past the new radius.
    assert node.mesh.sphere[0] == pytest.approx(6.5)
    assert node.mesh.lod_out == pytest.approx(DISTANCE + node.mesh.sphere[3])
    assert kn5_cost([("a.kn5", out)]).draw_calls == 1


def test_merge_keeps_what_differs_or_must_not_join():
    mats = (_material("polish_a"), _material("polish_b", "x"))
    hidden = replace(_mesh(20), visible=False)
    moved = replace(_node("moved", _mesh(30)), matrix=np.identity(4))
    kids = [
        _node("a", _mesh(0)),
        _node("other_material", _mesh(10, 1)),
        _node("other_lod", _mesh(15, distance=300.0)),
        _node("hidden", hidden),
        moved,
        _node("b", _mesh(40)),
    ]
    kn5 = _kn5({"polish_g": kids}, mats)
    out = merge_meshes(kn5)
    assert [n.name for n in _drawn(out)] == ["a", "other_material", "other_lod", "hidden", "moved"]
    assert len(_drawn(out)[0].mesh.vertices) == 8  # a + b only


def test_merge_leaves_the_editors_groups_and_splits_at_the_vertex_limit():
    big = MAX_MESH_VERTICES - 2
    kids = [_node("a", _mesh(0, vertices=big)), _node("b", _mesh(0, vertices=big))]
    kn5 = _kn5({"editor_g": kids, "polish_g": list(kids)}, (_material("polish_a"),))
    out = merge_meshes(kn5)
    assert len(_drawn(out)) == 4  # editor pair untouched, polish pair too big to join


def test_merge_never_joins_the_run_off_copies():
    """Each run-off copy must keep matching its one hidden physics mesh, so none are joined."""
    kids = [_node("a", _mesh(0)), _node("b", _mesh(1))]
    kn5 = _kn5({RUNOFF_GROUP: kids, "polish_g": list(kids)}, (_material("polish_a"),))
    out = merge_meshes(kn5)
    assert len(_drawn(out)) == 3  # the run-off pair kept, the polish pair joined


def test_merge_keeps_far_apart_tiles_separate():
    near = [_node("a", _mesh(0)), _node("b", _mesh(10))]
    far = [_node("c", _mesh(500)), _node("d", _mesh(510))]
    kn5 = _kn5({"polish_g": near + far}, (_material("polish_a"),))
    out = _drawn(merge_meshes(kn5))
    assert [n.name for n in out] == ["a", "c"]
    assert all(n.mesh.sphere[3] < MAX_JOIN_RADIUS_M for n in out)


def test_merge_descends_into_subgroups():
    inner = _node("inner", children=(_node("a", _mesh(0)), _node("b", _mesh(9))))
    kn5 = _kn5({"polish_g": [inner]}, (_material("polish_a"),))
    assert len(_drawn(merge_meshes(kn5))) == 1


def test_tighten_cuts_distances_and_keeps_always_drawn():
    kn5 = _kn5(
        {"polish_g": [_node("a", _mesh(0)), _node("always", _mesh(5, distance=0.0))],
         "editor_g": [_node("e", _mesh(9))]},
        (_material("polish_a"),),
    )  # fmt: skip
    out = tighten_lods(kn5)
    near, always, editor = _drawn(out)
    assert near.mesh.lod_out == pytest.approx(DISTANCE * LOD_SQUEEZE + RADIUS)
    assert always.mesh.lod_out == 0.0
    assert editor.mesh.lod_out == DISTANCE + RADIUS


def test_drop_group_removes_one_top_level_group_only():
    kn5 = _kn5(
        {"polish_g": [_node("a", _mesh(0))], "keep": [_node("b", _mesh(1))]},
        (_material("polish_a"),),
    )
    assert [n.name for n in _drawn(drop_group(kn5, "polish_g"))] == ["b"]
    assert drop_group(kn5, "missing") is kn5


def _model(groups: dict[str, int], per_group: int = 4) -> PolishedModel:
    """A model whose groups hold `groups[name]` meshes of one shared own material each."""
    mats = tuple(_material(f"polish_{i}", f"{i}.dds") for i, _ in enumerate(groups))
    built = {
        name: [_node(f"{name}_{i:03d}", _mesh(i * 10, index, per_group)) for i in range(count)]
        for index, (name, count) in enumerate(groups.items())
    }
    return PolishedModel("t.kn5", _kn5(built, mats))


def _preset(calls: int, materials: int = 100, triangles: int = 10**9):
    budgets = Budgets(triangles, calls, materials, 10**9, MAX_MESH_VERTICES, 10**9, 10**9)
    return replace(default_preset(), budgets=budgets, car_reserve=CarReserve(0, 0, 0))


def test_a_fitting_export_is_left_alone():
    models = [_model({"polish_scatter_grass": 3})]
    out, cuts = reduce_to_fit(models, _preset(calls=10))
    assert out is models
    assert cuts == ()


def test_merging_alone_fixes_a_draw_call_overrun_and_lods_are_not_touched():
    models = [_model({"polish_scatter_grass": 40, "polish_road": 1})]
    out, cuts = reduce_to_fit(models, _preset(calls=8))
    assert [c.step for c in cuts] == ["merge meshes"]
    assert cuts[0].before["drawCalls"] == 41
    assert cuts[0].after["drawCalls"] == 5  # 4 tiles of grass and the road
    assert fits(kn5_cost([("t.kn5", out[0].kn5)]), _preset(calls=8).track_budgets)


def test_the_car_reserve_is_taken_from_the_cap():
    preset = replace(_preset(calls=20), car_reserve=CarReserve(0, 18, 0))
    models = [_model({"polish_scatter_grass": 10})]
    _, cuts = reduce_to_fit(models, preset)  # 10 meshes against 20 - 18 = 2
    assert cuts
    assert cuts[0].after["drawCalls"] <= 2


def test_over_triangles_drop_groups_least_noticeable_first_and_stop_when_it_fits():
    models = [
        _model({"polish_scatter_tree": 2, "polish_scatter_grass": 2, "polish_scatter_decal": 2}, 4)
    ]
    cost = kn5_cost([("t.kn5", models[0].kn5)])
    # Allow the cost of one merged group less than now: decal and grass go, the tree stays.
    preset = _preset(calls=100, triangles=cost.drawn_triangles - 2)
    out, cuts = reduce_to_fit(models, preset)
    steps = [c.step for c in cuts]
    assert steps[:3] == ["merge meshes", "tighten LODs", "drop polish_scatter_decal"]
    assert "drop polish_scatter_tree" not in steps
    after = kn5_cost([("t.kn5", out[0].kn5)])
    assert after.drawn_triangles <= preset.track_budgets.drawn_triangles
    assert after.materials < cost.materials  # the dropped group's own material went


def test_an_export_that_cannot_fit_keeps_everything_it_must():
    models = [_model({"polish_road": 3, "polish_scatter_grass": 3})]
    out, cuts = reduce_to_fit(models, _preset(calls=0))
    names = {n.name for n, _ in out[0].kn5.root.walk()}
    assert "polish_road" in names
    assert "polish_scatter_grass" not in names
    assert not fits(kn5_cost([("t.kn5", out[0].kn5)]), _preset(calls=0).track_budgets)
    assert counts(kn5_cost([("t.kn5", out[0].kn5)]))["drawCalls"] > 0
    assert cuts[-1].step.startswith("drop ")


def test_a_reduction_serialises_for_the_report():
    _, cuts = reduce_to_fit([_model({"polish_scatter_grass": 4})], _preset(calls=1))
    data = cuts[0].as_dict()
    assert set(data) == {"step", "note", "before", "after"}
    assert set(data["before"]) == {"drawCalls", "materials", "drawnTriangles"}


def test_drop_order_names_only_our_own_groups():
    assert len(set(DROP_ORDER)) == len(DROP_ORDER)
    assert all(name.startswith("polish_") for name in DROP_ORDER)
    assert "polish_road" not in DROP_ORDER
    assert "polish_terrain" not in DROP_ORDER


def test_finished_models_reduces_before_trimming_textures():
    model = _model({"polish_scatter_grass": 6})
    preset = _preset(calls=1)
    models, trimmed, cuts = finished_models([model], preset)
    assert cuts
    assert trimmed >= 0
    assert kn5_cost([("t.kn5", models[0].kn5)]).draw_calls == 1


def test_the_export_report_lists_the_cuts_made():
    _, cuts = reduce_to_fit([_model({"polish_scatter_grass": 4})], _preset(calls=1))
    report = size_report({"t.kn5": b"abc"}, 7, cuts)
    assert report["trimmedTextureBytes"] == 7
    assert report["reduced"] == [cut.as_dict() for cut in cuts]
    assert size_report({}, 0)["reduced"] == []
