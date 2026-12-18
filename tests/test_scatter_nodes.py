"""The scatter's Geometry Nodes contract and the scene's meshes taken back (T-118)."""

from dataclasses import replace
from pathlib import Path

import numpy as np
import pytest

from stb_plus.build import prepare
from stb_plus.scatter import (
    FAR_SUFFIX,
    NODE_CONTRACT,
    NodeInput,
    ReadMesh,
    keep_numbers,
    node_contract_problems,
    scene_mesh,
)
from test_build_kn5_export import _document
from test_build_scatter import _package

UP = np.array([0.0, 0.5, 0.0])


def _scatter(tmp_path: Path):
    scatter = prepare(_document(), _package(tmp_path)).scatter
    assert scatter is not None
    return scatter


def _read(mesh, **changes) -> ReadMesh:
    normals = mesh.normals if mesh.normals is not None else np.zeros_like(mesh.positions)
    fields = {
        "positions": mesh.positions.astype(np.float32).astype(np.float64),
        "triangles": mesh.triangles.copy(),
        "uvs": mesh.uvs.copy(),
        "normals": normals.copy(),
        "instances": mesh.instances,
    }
    return ReadMesh(**(fields | changes))


def test_the_contract_check_names_every_difference():
    assert node_contract_problems(NODE_CONTRACT) == []
    wrong = (NODE_CONTRACT[0], NODE_CONTRACT[1], NodeInput("Density", "NodeSocketFloat", 0, 2, 1))
    problems = node_contract_problems(wrong)
    assert len(problems) == 2
    assert "input 2" in problems[0]
    assert "3 inputs where the contract has 4" in problems[1]


def test_keep_numbers_are_the_same_on_every_build_and_in_range():
    numbers = keep_numbers(500)
    np.testing.assert_array_equal(numbers, keep_numbers(500))
    assert numbers.min() >= 0.0
    assert numbers.max() < 1.0
    np.testing.assert_array_equal(keep_numbers(10), numbers[:10])


def test_every_merged_mesh_knows_where_its_instances_stand(tmp_path):
    for mesh in _scatter(tmp_path).meshes:
        assert mesh.layout is not None
        assert len(mesh.layout.positions) == mesh.instances == len(mesh.layout.variant)


def test_a_mesh_read_back_within_a_millimetre_is_the_plan_s_own(tmp_path):
    mesh = _scatter(tmp_path).meshes[0]
    assert scene_mesh(mesh, _read(mesh)) is mesh
    nudged = _read(mesh, positions=mesh.positions + 5e-4)
    assert scene_mesh(mesh, nudged) is mesh


def test_a_changed_mesh_ships_as_the_scene_holds_it(tmp_path):
    scatter = _scatter(tmp_path)
    mesh = next(m for m in scatter.meshes if m.normals is not None)
    moved = scene_mesh(mesh, _read(mesh, positions=mesh.positions + UP))
    assert moved is not mesh
    np.testing.assert_allclose(moved.positions, mesh.positions + UP, atol=1e-5)
    assert moved.layout is None
    assert moved.normals is not None
    fewer = _read(
        mesh,
        positions=mesh.positions[:-3],
        triangles=mesh.triangles[:-1],
        uvs=mesh.uvs[:-3],
        normals=mesh.normals[:-3],
        instances=mesh.instances - 1,
    )
    assert scene_mesh(mesh, fewer).instances == mesh.instances - 1
    turned = _read(mesh, triangles=mesh.triangles[:, ::-1].copy())
    assert scene_mesh(mesh, turned) is not mesh
    relit = _read(mesh, normals=-mesh.normals)
    assert scene_mesh(mesh, relit) is not mesh
    shifted = _read(mesh, uvs=mesh.uvs + 0.1)
    assert scene_mesh(mesh, shifted) is not mesh


def test_a_mesh_without_its_own_normals_does_not_take_the_scene_s(tmp_path):
    mesh = replace(_scatter(tmp_path).meshes[0], normals=None)
    changed = scene_mesh(mesh, _read(mesh, positions=mesh.positions + 1.0))
    assert changed.normals is None


def test_the_scatter_gives_each_kind_s_shapes_and_far_cards(tmp_path):
    scatter = _scatter(tmp_path)
    kind = scatter.meshes[0].kind
    near = scatter.shapes(kind)
    assert len(near) == next(r for r in scatter.pack.settings.rules if r.kind == kind).variants
    tree = scatter.shapes("tree" + FAR_SUFFIX)
    assert all(len(s.triangles) <= 8 for s in tree)
    with pytest.raises(KeyError, match="no scatter rule"):
        scatter.shapes("cactus")
