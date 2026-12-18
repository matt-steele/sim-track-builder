"""The Game collection in Blender: every fixture kn5 comes back byte for byte from a saved .blend.

Runs in the pinned headless Blender only (`scripts/blender/test.sh`).
"""

from __future__ import annotations

from dataclasses import replace
from pathlib import Path

import bpy
import numpy as np
import pytest
from mathutils import Vector

from stb_plus.blender.game import GAME, realise_game
from stb_plus.blender.game_read import game_models
from stb_plus.core import Kn5, Node, load_package, open_source, write_kn5

FIXTURES = Path(__file__).resolve().parents[2] / "contract/fixtures"
PACKAGES = sorted(FIXTURES.glob("*/*_ac.zip"))


@pytest.fixture(autouse=True)
def _empty_scene() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)


def _models(package: Path) -> list[tuple[str, Kn5]]:
    return [(m.file, m.kn5) for m in load_package(open_source(package)).models]


def _saved_and_reopened(tmp_path: Path) -> None:
    path = tmp_path / "game.blend"
    bpy.ops.wm.save_as_mainfile(filepath=str(path))
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.wm.open_mainfile(filepath=str(path))


@pytest.mark.parametrize("package", PACKAGES, ids=lambda p: p.name)
def test_every_fixture_kn5_comes_back_from_the_saved_blend(package: Path, tmp_path: Path) -> None:
    models = _models(package)
    realise_game(models)
    _saved_and_reopened(tmp_path)
    back = game_models()
    assert [file for file, _ in back] == [file for file, _ in models]
    for (_, kn5), (_, read) in zip(models, back, strict=True):
        assert write_kn5(read) == write_kn5(kn5)


def test_game_is_hidden_and_a_second_run_replaces_the_first() -> None:
    models = _models(PACKAGES[0])
    realise_game(models)
    blocks = ("objects", "meshes", "materials", "images", "collections")
    counts = {name: len(getattr(bpy.data, name)) for name in blocks}
    game = realise_game(models)
    assert game.hide_render
    assert game.hide_viewport
    assert {name: len(getattr(bpy.data, name)) for name in blocks} == counts
    assert len(game_models()) == len(models)


def test_the_root_shows_the_kn5_frame_turned_z_up() -> None:
    root = Node(1, "root", True, matrix=np.eye(4, dtype=np.float32))
    realise_game([("a.kn5", Kn5(6, 0, (), (), root))])
    shown = bpy.data.collections[f"{GAME}: a.kn5"].objects[0].matrix_basis
    # kn5 Y up becomes Blender Z up.
    assert tuple(round(v, 6) for v in shown @ Vector((0.0, 1.0, 0.0))) == (0.0, 0.0, 1.0)


def test_reading_refuses_a_scene_without_game() -> None:
    with pytest.raises(LookupError, match="no Game collection"):
        game_models()


def _first_mesh_object() -> bpy.types.Object:
    realise_game(_models(PACKAGES[0])[:1])
    return next(o for o in bpy.data.objects if o.type == "MESH")


def test_reading_refuses_a_mesh_without_its_attributes() -> None:
    obj = _first_mesh_object()
    obj.data.attributes.remove(obj.data.attributes["kn5_tangent"])
    with pytest.raises(ValueError, match="no point attribute kn5_tangent"):
        game_models()


def test_reading_refuses_a_mesh_without_a_kn5_material() -> None:
    obj = _first_mesh_object()
    obj.data.materials[0] = bpy.data.materials.new("stray")
    with pytest.raises(ValueError, match="no material of its kn5"):
        game_models()


def test_reading_refuses_a_face_that_is_not_a_triangle() -> None:
    obj = _first_mesh_object()
    quad = bpy.data.meshes.new("quad")
    quad.from_pydata([(0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0)], [], [(0, 1, 2, 3)])
    obj.data = quad
    with pytest.raises(ValueError, match="not triangles"):
        game_models()


def test_reading_refuses_an_object_without_a_record() -> None:
    realise_game(_models(PACKAGES[0])[:1])
    stray = bpy.data.objects.new("stray", None)
    bpy.data.collections[f"{GAME}: {_models(PACKAGES[0])[0][0]}"].objects.link(stray)
    with pytest.raises(ValueError, match="has no kn5 record"):
        game_models()


def test_realising_refuses_indices_that_are_not_triangles() -> None:
    file, kn5 = _models(PACKAGES[0])[0]
    node, _ = next((n, m) for n, m in kn5.root.walk() if n.mesh is not None)
    assert node.mesh is not None
    broken = replace(node, mesh=replace(node.mesh, indices=node.mesh.indices[:-1]))
    root = replace(kn5.root, children=(broken,))
    with pytest.raises(ValueError, match="not triangles"):
        realise_game([(file, replace(kn5, root=root))])


def test_reading_refuses_a_collection_without_a_record() -> None:
    realise_game(_models(PACKAGES[0])[:1])
    bpy.data.collections[GAME].children.link(bpy.data.collections.new("stray"))
    with pytest.raises(ValueError, match="have no kn5 record"):
        game_models()


def test_realising_refuses_an_index_past_the_vertices() -> None:
    file, kn5 = _models(PACKAGES[0])[0]
    node = next(n for n, _ in kn5.root.walk() if n.mesh is not None)
    assert node.mesh is not None
    indices = node.mesh.indices.copy()
    indices[0] = len(node.mesh.vertices)
    broken = replace(node, mesh=replace(node.mesh, indices=indices))
    with pytest.raises(ValueError, match="outside its vertices"):
        realise_game([(file, replace(kn5, root=replace(kn5.root, children=(broken,))))])
