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

from stb_plus.blender.game import GAME, clear_game, realise_game
from stb_plus.blender.game_images import OWNED_KEY, TEXTURES_KEY
from stb_plus.blender.game_meshes import FRAME_KEY, blender_frame, fan_corners
from stb_plus.blender.game_read import game_models
from stb_plus.build import KN5_NAME_TAG
from stb_plus.core import Kn5, Node, Texture, load_package, open_source, write_kn5
from stb_plus.scene import split_vertices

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


def _texture_model(file: str, *datas: bytes) -> tuple[str, Kn5]:
    textures = tuple(Texture(1, f"t{i}.dds", data) for i, data in enumerate(datas))
    return file, Kn5(6, 0, textures, (), Node(1, "root", True, matrix=np.eye(4, dtype=np.float32)))


def _packed(name: str, data: bytes) -> bpy.types.Image:
    image = bpy.data.images.new(name, 1, 1)
    image.pack(data=data, data_len=len(data))
    return image


def test_textures_share_a_scene_image_and_each_other_when_the_bytes_match(
    tmp_path: Path,
) -> None:
    scene = _packed("scene tree", b"tree bytes")
    models = [_texture_model("a.kn5", b"tree bytes", b"own"), _texture_model("b.kn5", b"own")]
    realise_game(models)
    # The scene's image serves a.kn5's first texture; one new image serves both "own".
    assert len(bpy.data.images) == 2
    assert [dict(r)["model"] for r in scene[TEXTURES_KEY]] == ["a.kn5"]
    assert OWNED_KEY not in scene
    _saved_and_reopened(tmp_path)
    back = dict(game_models())
    assert [t.data for t in back["a.kn5"].textures] == [b"tree bytes", b"own"]
    assert [t.name for t in back["b.kn5"].textures] == ["t0.dds"]


def test_a_rerun_keeps_the_scene_image_and_drops_only_what_game_made() -> None:
    scene = _packed("scene tree", b"tree bytes")
    realise_game([_texture_model("a.kn5", b"tree bytes", b"own")])
    realise_game([_texture_model("a.kn5", b"tree bytes")])
    assert list(bpy.data.images) == [scene]
    assert len(scene[TEXTURES_KEY]) == 1
    assert scene.use_fake_user
    clear_game()
    assert TEXTURES_KEY not in scene
    assert not scene.use_fake_user
    assert list(bpy.data.images) == [scene]


def _lender(name: str, positions: np.ndarray, faces: np.ndarray) -> bpy.types.Object:
    """A scene object drawing kn5 `positions` in Blender's frame, with its own material."""
    data = bpy.data.meshes.new(name)
    data.from_pydata(blender_frame(positions).tolist(), [], faces.reshape(-1, 3).tolist())
    data.vertices.foreach_set("co", blender_frame(positions).ravel())
    data.materials.append(bpy.data.materials.new("scene look"))
    obj = bpy.data.objects.new(name, data)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def _first_mesh(package: Path) -> tuple[str, Kn5, Node]:
    file, kn5 = _models(package)[0]
    node = next(n for n, _ in kn5.root.walk() if n.mesh is not None)
    return file, kn5, node


def test_a_scene_mesh_holding_the_kn5_mesh_is_lent_and_reads_back_exactly(
    tmp_path: Path,
) -> None:
    file, kn5, node = _first_mesh(PACKAGES[0])
    assert node.mesh is not None
    positions = split_vertices(node.mesh.vertices)["position"]
    faces = np.asarray(node.mesh.indices, dtype=np.int32)
    scene = _lender(node.name, positions, faces)
    realise_game([(file, kn5)])
    game_obj = next(o for o in bpy.data.collections[f"{GAME}: {file}"].objects if o.type == "MESH")
    assert game_obj.data == scene.data
    assert scene.data[FRAME_KEY] == "blender"
    assert scene.data.materials[0].name == "scene look"
    assert game_obj.material_slots[0].link == "OBJECT"
    # Shown, the lent mesh sits where the scene draws it (the root's turn is undone).
    bpy.data.collections[GAME].hide_viewport = False
    bpy.context.view_layer.update()
    shown = game_obj.matrix_world @ scene.data.vertices[0].co
    expected = Vector(blender_frame(positions[:1])[0].tolist())
    assert (shown - expected).length < 1e-3 * max(1.0, expected.length)
    _saved_and_reopened(tmp_path)
    ((_, read),) = game_models()
    assert write_kn5(read) == write_kn5(kn5)


def test_a_scene_mesh_that_differs_by_one_bit_is_not_lent() -> None:
    file, kn5, node = _first_mesh(PACKAGES[0])
    assert node.mesh is not None
    positions = split_vertices(node.mesh.vertices)["position"].copy()
    positions[0, 0] = np.nextafter(positions[0, 0], np.float32(np.inf))
    scene = _lender(node.name, positions, np.asarray(node.mesh.indices, dtype=np.int32))
    realise_game([(file, kn5)])
    assert scene.data.users == 1
    assert FRAME_KEY not in scene.data


def test_clearing_game_hands_a_lent_mesh_back_unmarked() -> None:
    file, kn5, node = _first_mesh(PACKAGES[0])
    assert node.mesh is not None
    positions = split_vertices(node.mesh.vertices)["position"]
    scene = _lender(node.name, positions, np.asarray(node.mesh.indices, dtype=np.int32))
    realise_game([(file, kn5)])
    realise_game([(file, kn5)])
    assert scene.data.users == 2
    clear_game()
    assert scene.data.users == 1
    assert FRAME_KEY not in scene.data
    assert "kn5_normal" not in scene.data.attributes
    assert scene.data.materials[0].name == "scene look"


def test_a_physics_mesh_lends_too() -> None:
    file, kn5, node = _first_mesh(PACKAGES[0])
    assert node.mesh is not None
    positions = split_vertices(node.mesh.vertices)["position"]
    scene = _lender(node.name, positions, np.asarray(node.mesh.indices, dtype=np.int32))
    scene["stb_role"] = "physics"
    realise_game([(file, kn5)])
    assert scene.data.users == 2
    assert scene.data[FRAME_KEY] == "blender"


def _quad_model() -> tuple[str, Kn5, np.ndarray, np.ndarray]:
    """A kn5 holding one mesh of two quads cut as fans, its positions and its quads."""
    file, kn5, node = _first_mesh(PACKAGES[0])
    assert node.mesh is not None
    quads = np.array([[0, 1, 2, 3], [1, 4, 5, 2]], dtype=np.int32)
    triangles = np.concatenate([quads[:, [0, 1, 2]], quads[:, [0, 2, 3]]], axis=1).ravel()
    vertices = np.random.default_rng(3).normal(size=(6, 11)).astype(np.float32)
    vertices[0, 2] = 0.0  # why: turns into -0.0 in Blender's frame, which must come back as 0.0
    mesh = replace(node.mesh, vertices=vertices, indices=triangles.astype(np.uint16), material_id=0)
    quad_node = replace(node, name="polish_road_000", mesh=mesh, children=())
    return file, replace(kn5, root=replace(kn5.root, children=(quad_node,))), vertices, quads


def test_a_quad_scene_mesh_named_by_its_tag_is_lent_and_reads_back_exactly(
    tmp_path: Path,
) -> None:
    file, model, vertices, quads = _quad_model()
    data = bpy.data.meshes.new("road_000")
    turned = blender_frame(vertices[:, 0:3])
    data.from_pydata(turned.tolist(), [], quads.tolist())
    data.vertices.foreach_set("co", turned.ravel())
    data.materials.append(bpy.data.materials.new("asphalt"))
    scene = bpy.data.objects.new("road_000", data)
    scene[KN5_NAME_TAG] = "polish_road_000"
    scene.location.z = 7.45e-10  # why: what the AO bake's lift and drop can leave behind
    bpy.context.scene.collection.objects.link(scene)
    realise_game([(file, model)])
    assert data.users == 2
    assert data[FRAME_KEY] == "blender"
    _saved_and_reopened(tmp_path)
    ((_, read),) = game_models()
    assert write_kn5(read) == write_kn5(model)


def test_a_scene_mesh_out_of_place_is_not_lent() -> None:
    file, kn5, node = _first_mesh(PACKAGES[0])
    assert node.mesh is not None
    positions = split_vertices(node.mesh.vertices)["position"]
    scene = _lender(node.name, positions, np.asarray(node.mesh.indices, dtype=np.int32))
    scene.location.z = 1e-3
    realise_game([(file, kn5)])
    assert scene.data.users == 1


def test_fans_cut_every_face_from_its_first_corner() -> None:
    totals = np.array([3, 4, 5])
    corners = np.array([7, 8, 9, 0, 1, 2, 3, 4, 5, 6, 10, 11])
    assert fan_corners(totals, corners).reshape(-1, 3).tolist() == [
        [7, 8, 9],
        [0, 1, 2],
        [0, 2, 3],
        [4, 5, 6],
        [4, 6, 10],
        [4, 10, 11],
    ]
    with pytest.raises(ValueError, match="fewer than three"):
        fan_corners(np.array([2]), np.array([0, 1]))
