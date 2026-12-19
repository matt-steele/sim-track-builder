"""Overrides: hand-edited meshes replace their nodes after a rebuild, physics never changes."""

from __future__ import annotations

import numpy as np
import pytest
from tests.builders import kn5_bytes, sample_tree

from stb_plus.core import Kn5, Node, read_kn5
from stb_plus.overrides import (
    AppliedOverrides,
    Override,
    OverrideKey,
    apply_overrides,
    element_of,
    overridden_nodes,
    override_from_arrays,
)

FILE = "track.kn5"
TRIANGLE_CORNERS = np.array([0, 1, 2], dtype=np.int32)


def sample_kn5() -> Kn5:
    """The sample tree as a kn5: a physics road, a marker dummy and a visual mesh."""
    return read_kn5(kn5_bytes(sample_tree()))


def square(height: float = 3.0) -> np.ndarray:
    """Three kn5 vertices (n, 11) at `height`, with up normals."""
    vertices = np.zeros((3, 11), dtype=np.float32)
    vertices[:, 0:3] = [[0, height, 0], [4, height, 0], [0, height, 4]]
    vertices[:, 3:6] = (0, 1, 0)
    vertices[:, 8:11] = (1, 0, 0)
    return vertices


def mesh_named(kn5: Kn5, name: str) -> Node:
    """The mesh node `name` of a kn5."""
    return next(node for node, _ in kn5.root.walk() if node.name == name and node.mesh)


def edit(node: str, height: float = 3.0, file: str = FILE) -> Override:
    """An override of `node` with a raised triangle."""
    return Override(OverrideKey(file, node), square(height), TRIANGLE_CORNERS)


def test_override_checks_its_shape() -> None:
    """A mesh that is not whole kn5 vertices and triangles is refused at once."""
    key = OverrideKey(FILE, "TREES_0")
    with pytest.raises(ValueError, match="vertices are not"):
        Override(key, np.zeros((3, 5), dtype=np.float32), TRIANGLE_CORNERS)
    with pytest.raises(ValueError, match="whole triangles"):
        Override(key, square(), np.array([0, 1], dtype=np.int32))
    with pytest.raises(ValueError, match="outside its vertices"):
        Override(key, square(), np.array([0, 1, 3], dtype=np.int32))


def test_override_from_arrays_joins_the_parts() -> None:
    """Position, normal, uv and tangent parts join into kn5 vertices."""
    base = square()
    parts = {
        "position": base[:, 0:3],
        "normal": base[:, 3:6],
        "uv": base[:, 6:8],
        "tangent": base[:, 8:11],
    }
    made = override_from_arrays(OverrideKey(FILE, "TREES_0"), parts, [0, 1, 2])
    assert np.array_equal(made.vertices, base)
    assert made.indices.dtype == np.int32


def test_apply_replaces_the_mesh_and_its_sphere() -> None:
    """The override's vertices and triangles reach the node; its sphere follows them."""
    applied = apply_overrides([(FILE, sample_kn5())], [edit("TREES_0", height=3.0)])
    assert applied.problems == []
    assert applied.applied == [OverrideKey(FILE, "TREES_0")]
    mesh = mesh_named(applied.models[0][1], "TREES_0").mesh
    assert mesh is not None
    assert np.array_equal(mesh.vertices, square(3.0))
    assert mesh.sphere[1] == pytest.approx(3.0)


def test_apply_leaves_other_nodes_as_they_were() -> None:
    """Only the named node changes; the dummy keeps its matrix and children."""
    before = sample_kn5()
    applied = apply_overrides([(FILE, before)], [edit("TREES_0")])
    after = applied.models[0][1]
    names = [n.name for n, _ in before.root.walk()]
    assert [n.name for n, _ in after.root.walk()] == names
    road_before, road_after = mesh_named(before, "1ROAD0"), mesh_named(after, "1ROAD0")
    assert road_after.mesh is not None
    assert road_before.mesh is not None
    assert np.array_equal(road_after.mesh.vertices, road_before.mesh.vertices)
    assert after.materials == before.materials


def test_apply_refuses_a_physics_mesh() -> None:
    """Hard rule 3: an override of a physics mesh is reported and not applied."""
    applied = apply_overrides([(FILE, sample_kn5())], [edit("1ROAD0")])
    assert applied.applied == []
    assert "physics mesh" in applied.problems[0]
    road = mesh_named(applied.models[0][1], "1ROAD0").mesh
    assert road is not None
    assert not np.array_equal(road.vertices, square())


def test_apply_orphans_a_node_the_rebuild_did_not_make() -> None:
    """An element removed in the editor leaves its override orphaned: kept, not a failure."""
    models = [(FILE, sample_kn5())]
    gone = apply_overrides(models, [edit("polish_kerb_gone_0")])
    assert gone.orphaned == [OverrideKey(FILE, "polish_kerb_gone_0")]
    assert gone.problems == []
    other_file = apply_overrides(models, [edit("TREES_0", file="other.kn5")])
    assert other_file.orphaned == [OverrideKey("other.kn5", "TREES_0")]


def test_apply_refuses_a_dummy_and_a_repeated_key() -> None:
    """A dummy cannot hold a mesh, and two overrides of one node are one too many."""
    models = [(FILE, sample_kn5())]
    dummy = apply_overrides(models, [edit("root")])
    assert "not a mesh" in dummy.problems[0]
    twice = apply_overrides(models, [edit("TREES_0", 3.0), edit("TREES_0", 9.0)])
    assert "repeats the key" in twice.problems[0]
    mesh = mesh_named(twice.models[0][1], "TREES_0").mesh
    assert mesh is not None
    assert mesh.sphere[1] == pytest.approx(3.0)  # the first one applied


def test_a_vertex_added_by_hand_gets_a_usable_normal_and_tangent() -> None:
    """Zero normals and tangents (new vertices) become up and along; set ones stay."""
    base = square()
    parts = {
        "position": base[:, 0:3],
        "normal": base[:, 3:6].copy(),
        "uv": base[:, 6:8],
        "tangent": np.zeros((3, 3), dtype=np.float32),
    }
    parts["normal"][2] = 0.0
    made = override_from_arrays(OverrideKey(FILE, "TREES_0"), parts, [0, 1, 2])
    assert made.vertices[2, 3:6].tolist() == [0.0, 1.0, 0.0]
    assert made.vertices[0, 8:11].tolist() == [1.0, 0.0, 0.0]


def test_applied_overrides_report() -> None:
    """The report names what applied and what was refused."""
    applied = apply_overrides([(FILE, sample_kn5())], [edit("TREES_0"), edit("1ROAD0")])
    assert isinstance(applied, AppliedOverrides)
    report = applied.as_dict()
    assert report["applied"] == [f"{FILE}/TREES_0"]
    assert report["orphaned"] == []
    assert len(report["problems"]) == 1  # type: ignore[arg-type]


def test_element_of_prefers_the_longest_id() -> None:
    """`k1` does not claim the mesh of `k10`; a name with no element gives ''."""
    name = "polish_kerb_k10_0"
    assert element_of(name, ["k1", "k10", ""]) == "k10"
    assert element_of(name, ["k1"]) == ""
    assert element_of("TREES_0", ["k1"]) == ""


def test_overridden_nodes_are_the_applied_names() -> None:
    """The export check's exemption holds the node of each applied key, not orphans or refusals."""
    applied = apply_overrides([(FILE, sample_kn5())], [edit("TREES_0"), edit("1ROAD0")])
    assert overridden_nodes(applied.as_dict()) == frozenset({"TREES_0"})
    assert overridden_nodes({}) == frozenset()
