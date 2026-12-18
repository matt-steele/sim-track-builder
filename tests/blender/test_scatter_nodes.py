"""The scatter in Geometry Nodes: point clouds, the group's contract and the kn5 read back (T-118).

Runs in the pinned headless Blender only (`scripts/blender/test.sh`).
"""

from __future__ import annotations

from dataclasses import replace

import bpy
import numpy as np
import pytest

from stb_plus.blender.scatter import MODELS_COLLECTION, add_scatter, point_cloud
from stb_plus.blender.scatter_nodes import group_inputs, instances_group, set_input
from stb_plus.blender.scatter_read import read_mesh, read_scatter
from stb_plus.build import prepare
from stb_plus.scatter import NODE_GROUP, nearest, node_contract_problems
from test_build_kn5_export import _document
from test_build_scatter import _package


@pytest.fixture(autouse=True)
def _empty_scene() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)


def _plan(tmp_path):
    plan = prepare(_document(), _package(tmp_path))
    assert plan.scatter is not None
    assert plan.scatter.meshes
    return plan


def test_the_group_has_the_contract_s_inputs():
    tree = instances_group()
    assert tree.name == NODE_GROUP
    assert node_contract_problems(group_inputs(tree)) == []
    assert instances_group() is tree


def test_an_untouched_scene_gives_back_the_plan_s_meshes_to_the_bit(tmp_path):
    plan = _plan(tmp_path)
    objects = add_scatter(plan)
    assert [o.name for o in objects] == [m.name for m in plan.scatter.meshes]
    assert all(
        o["stb_role"] == "scatter" and o.modifiers[0].node_group.name == NODE_GROUP for o in objects
    )
    models = bpy.data.collections[MODELS_COLLECTION].children
    assert models
    assert all(obj.hide_render for c in models for obj in c.objects)
    read = read_scatter(plan)
    assert all(a is b for a, b in zip(read.scatter.meshes, plan.scatter.meshes, strict=True))


def test_the_realised_mesh_matches_the_plan_within_a_millimetre(tmp_path):
    plan = _plan(tmp_path)
    add_scatter(plan)
    mesh = plan.scatter.meshes[0]
    got = read_mesh(
        bpy.data.objects[mesh.name].evaluated_get(bpy.context.evaluated_depsgraph_get())
    )
    assert got.instances == mesh.instances
    np.testing.assert_array_equal(got.triangles, mesh.triangles)
    np.testing.assert_allclose(got.positions, mesh.positions, atol=1e-3)
    np.testing.assert_allclose(got.uvs, mesh.uvs, atol=1e-5)
    if mesh.normals is not None:
        np.testing.assert_allclose(got.normals, mesh.normals, atol=1e-3)


def test_a_thinned_or_deleted_scatter_object_changes_what_ships(tmp_path):
    plan = _plan(tmp_path)
    objects = add_scatter(plan)
    order = np.argsort([m.instances for m in plan.scatter.meshes])
    thin, gone = (
        int(order[-1] if plan.scatter.meshes[order[0]].instances < 4 else order[0]),
        int(order[1]),
    )
    first, second = plan.scatter.meshes[thin], plan.scatter.meshes[gone]
    set_input(objects[thin].modifiers[0], "Density", 0.5)
    bpy.data.objects.remove(objects[gone])
    read = read_scatter(plan)
    names = [m.name for m in read.scatter.meshes]
    assert second.name not in names
    thinned = read.scatter.meshes[names.index(first.name)]
    assert 0 < thinned.instances < first.instances
    assert len(thinned.positions) < len(first.positions)
    assert thinned.layout is None
    # Every vertex that ships is one the plan placed (within Blender's float precision).
    gaps, _ = nearest(thinned.positions[:, [0, 2]], first.positions[:, [0, 2]])
    assert gaps.max() < 1e-3
    set_input(objects[thin].modifiers[0], "Density", 0.0)
    assert first.name not in [m.name for m in read_scatter(plan).scatter.meshes]


def test_far_cards_do_not_render_and_a_mesh_without_layout_is_refused(tmp_path):
    plan = _plan(tmp_path)
    mesh = plan.scatter.meshes[0]
    far = replace(mesh, name="far", lod_in_m=200.0)
    both = replace(plan, scatter=replace(plan.scatter, meshes=[mesh, far]))
    objects = add_scatter(both)
    assert [o.hide_render for o in objects] == [False, True]
    assert [o.hide_viewport for o in objects] == [False, True]
    # Hidden on screen, or with the group switched off there, it still ships as it is.
    objects[0].modifiers[0].show_viewport = False
    read = read_scatter(both)
    assert [m is p for m, p in zip(read.scatter.meshes, both.scatter.meshes, strict=True)] == [
        True,
        True,
    ]
    assert objects[1].hide_viewport
    assert not objects[0].modifiers[0].show_viewport
    with pytest.raises(ValueError, match="no layout"):
        point_cloud(replace(mesh, layout=None), bpy.context.scene.collection)
    assert add_scatter(replace(plan, scatter=None)) == []
    assert read_scatter(replace(plan, scatter=None)).scatter is None


LIFT = np.array([0.0, 2.0, 0.0])


def test_a_moved_scatter_object_moves_its_instances_in_the_game(tmp_path):
    plan = _plan(tmp_path)
    objects = add_scatter(plan)
    objects[0].location = (0.0, 0.0, 2.0)  # Blender's +z is the kn5's +y
    moved = read_scatter(plan).scatter.meshes[0]
    first = plan.scatter.meshes[0]
    np.testing.assert_allclose(moved.positions, first.positions + LIFT, atol=1e-3)
    if first.normals is not None:
        np.testing.assert_allclose(moved.normals, first.normals, atol=1e-3)
