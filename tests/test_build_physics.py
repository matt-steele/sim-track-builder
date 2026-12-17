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
from stb_plus.build.physics import PhysicsMesh
from stb_plus.core import load_package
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
    assert physics_manifest(meshes) == {"1ROAD0": meshes[0].record_sha256}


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
