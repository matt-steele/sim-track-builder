"""Physics meshes: listing, hashes, driving surface and the passthrough comparison."""

import hashlib

import pytest

from builders import (
    DummySpec,
    MeshSpec,
    kn5_bytes,
    package_files,
    sample_tree,
    translation,
    write_folder,
)
from stb_plus.build import driving_surface, passthrough_problems, physics_manifest, physics_meshes
from stb_plus.build.physics import PhysicsMesh, render_flags_masked
from stb_plus.build.plan import visual_meshes
from stb_plus.core import load_package, read_kn5
from stb_plus.core.source import FolderSource


def package(tmp_path, tree=None):
    files = package_files()
    if tree is not None:
        files["demo.kn5"] = kn5_bytes(tree)
    return load_package(FolderSource(write_folder(tmp_path / "demo", files)))


def test_lists_only_physics_meshes_with_their_record_hash(tmp_path):
    meshes = physics_meshes(package(tmp_path))
    assert [(m.node.name, m.surface, m.model) for m in meshes] == [("1ROAD0", "ROAD", "demo.kn5")]
    assert meshes[0].record_sha256 == hashlib.sha256(meshes[0].node.raw).hexdigest()
    assert physics_manifest(meshes) == {"1ROAD0": meshes[0].passthrough_sha256}


def test_passthrough_hash_ignores_only_the_render_flags():
    data = kn5_bytes(sample_tree())
    road = next(n for n, _ in read_kn5(data).root.walk() if n.name == "1ROAD0")
    hidden_raw = render_flags_masked(road.raw)
    hidden = next(
        n for n, _ in read_kn5(data.replace(road.raw, hidden_raw)).root.walk() if n.name == "1ROAD0"
    )
    assert road.mesh.visible
    assert road.mesh.renderable
    assert not hidden.mesh.visible
    assert not hidden.mesh.renderable
    assert hidden.mesh.cast_shadows == road.mesh.cast_shadows
    assert sum(a != b for a, b in zip(road.raw, hidden_raw, strict=True)) == 2
    assert render_flags_masked(hidden_raw) == hidden_raw


def test_world_positions_apply_the_node_transform(tmp_path):
    moved = DummySpec(
        "root",
        children=[
            DummySpec(
                "offset",
                translation(0, 5, 0),
                [MeshSpec("1ROAD0", [[0, 0, 0], [1, 0, 0], [1, 0, 1]], [0, 1, 2])],
            )
        ],
    )
    (mesh,) = physics_meshes(package(tmp_path, moved))
    assert mesh.world_positions()[:, 1].tolist() == [5.0, 5.0, 5.0]


def test_driving_surface_answers_heights_and_needs_a_road(tmp_path):
    meshes = physics_meshes(package(tmp_path))
    hit = driving_surface(meshes).hit(5.0, 5.0)
    assert hit is not None
    assert hit.position[1] == pytest.approx(0.0)
    with pytest.raises(ValueError, match="no physics mesh on SAND"):
        driving_surface(meshes, ("SAND",))


def test_passthrough_problems_name_missing_new_and_changed():
    before = {"1ROAD0": "a", "2KERB0": "b", "3WALL0": "c"}
    after = {"1ROAD0": "a", "2KERB0": "x", "4SAND0": "d"}
    assert passthrough_problems(before, after) == [
        "missing physics mesh 3WALL0",
        "new physics mesh 4SAND0",
        "physics mesh 2KERB0 changed",
    ]
    assert passthrough_problems(before, dict(before)) == []


def test_physics_mesh_is_a_plain_record():
    assert PhysicsMesh.__dataclass_fields__.keys() == {"node", "model", "world", "surface"}
    assert sample_tree().children[0].name == "1ROAD0"


def test_manifest_refuses_two_physics_meshes_with_one_name(tmp_path):
    road = MeshSpec("1ROAD0", [[0, 0, 0], [1, 0, 0], [0, 0, 1]], [0, 1, 2])
    copy = DummySpec("moved", translation(5, 0, 0), [road])
    meshes = physics_meshes(package(tmp_path, DummySpec("root", children=[road, copy])))
    with pytest.raises(ValueError, match="duplicate physics mesh name 1ROAD0"):
        physics_manifest(meshes)


def test_models_away_from_the_origin_are_refused(tmp_path):
    files = package_files()
    files["models.ini"] = files["models.ini"].replace(b"POSITION=0,0,0", b"POSITION=0,5,0")
    placed = load_package(FolderSource(write_folder(tmp_path / "demo", files)))
    with pytest.raises(ValueError, match=r"demo\.kn5: non-zero POSITION"):
        physics_meshes(placed)
    with pytest.raises(ValueError, match="non-zero POSITION"):
        visual_meshes(placed)
