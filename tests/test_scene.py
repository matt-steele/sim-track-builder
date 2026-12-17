"""The kn5 as scene records: every fixture kn5 survives records and a flat tree byte for byte."""

from __future__ import annotations

from dataclasses import replace
from pathlib import Path

import numpy as np
import pytest

from stb_plus.core import Kn5, Node, load_package, open_source, write_kn5
from stb_plus.scene import (
    flat_nodes,
    joined_vertices,
    material_from_record,
    material_record,
    mesh_from_record,
    mesh_record,
    model_record,
    node_from_record,
    node_record,
    split_vertices,
    texture_from_record,
    texture_record,
    tree,
)

FIXTURES = Path(__file__).resolve().parents[1] / "contract/fixtures"
PACKAGES = sorted(FIXTURES.glob("*/*_ac.zip"))


def _through_records(kn5: Kn5) -> Kn5:
    """`kn5` taken apart into records, flat nodes and split vertices, and put back."""
    textures = tuple(
        texture_from_record(texture_record(t, "m.kn5", i), t.data)
        for i, t in enumerate(kn5.textures)
    )
    materials = tuple(
        material_from_record(material_record(m, "m.kn5", i)) for i, m in enumerate(kn5.materials)
    )
    entries = []
    for index, flat in enumerate(flat_nodes(kn5.root)):
        mesh = flat.node.mesh
        rebuilt = None
        if mesh is not None:
            vertices = joined_vertices(split_vertices(mesh.vertices))
            rebuilt = mesh_from_record(mesh_record(mesh), vertices, mesh.indices, mesh.material_id)
        node = node_from_record(node_record(flat.node, flat.order), rebuilt)
        entries.append((index, flat.parent, flat.order, node))
    # why: shuffled, so the order comes from the records and not from the list.
    entries.reverse()
    return Kn5(kn5.version, kn5.extra, textures, materials, tree(entries))


@pytest.mark.parametrize("package", PACKAGES, ids=lambda p: p.name)
def test_every_fixture_kn5_survives_records_byte_for_byte(package: Path) -> None:
    for model in load_package(open_source(package)).models:
        assert write_kn5(_through_records(model.kn5)) == write_kn5(model.kn5)


def test_model_record_keeps_the_header_and_leaves_out_a_missing_extra() -> None:
    assert model_record("a.kn5", 2, 6, 0) == {"file": "a.kn5", "order": 2, "version": 6, "extra": 0}
    assert "extra" not in model_record("a.kn5", 0, 6, None)


def test_flat_nodes_lists_parents_first_with_sibling_order() -> None:
    leaf = Node(1, "c", True, matrix=np.eye(4, dtype=np.float32))
    root = Node(1, "r", True, matrix=np.eye(4), children=(Node(1, "a", True), leaf))
    flat = flat_nodes(root)
    assert [(f.node.name, f.parent, f.order) for f in flat] == [
        ("r", None, 0),
        ("a", 0, 0),
        ("c", 0, 1),
    ]
    assert all(not f.node.children for f in flat)


def test_tree_refuses_two_roots_an_unknown_parent_and_an_orphan_loop() -> None:
    node = Node(1, "n", True)
    with pytest.raises(ValueError, match="one root, not 2"):
        tree([("a", None, 0, node), ("b", None, 0, node)])
    with pytest.raises(ValueError, match="not in the tree"):
        tree([("a", None, 0, node), ("b", "x", 0, node)])
    with pytest.raises(ValueError, match="2 nodes do not hang"):
        tree([("a", None, 0, node), ("b", "c", 0, node), ("c", "b", 0, node)])


def test_tree_keeps_equal_orders_in_list_order() -> None:
    entries = [("r", None, 0, Node(1, "r", True))]
    entries += [(k, "r", 0, Node(1, k, True)) for k in ("x", "y")]
    assert [c.name for c in tree(entries).children] == ["x", "y"]


def test_node_record_without_a_matrix_comes_back_without_one() -> None:
    assert node_from_record(node_record(Node(2, "m", False), 3), None).matrix is None


def test_joined_vertices_refuses_a_missing_or_misshapen_part() -> None:
    parts = split_vertices(np.zeros((2, 11), dtype=np.float32))
    with pytest.raises(ValueError, match="missing"):
        joined_vertices({k: v for k, v in parts.items() if k != "uv"})
    with pytest.raises(ValueError, match="shape"):
        joined_vertices(parts | {"uv": np.zeros((3, 2))})


def test_mesh_from_record_refuses_a_short_sphere() -> None:
    package = load_package(open_source(PACKAGES[0]))
    mesh = next(n.mesh for n, _ in package.models[0].kn5.root.walk() if n.mesh is not None)
    record = mesh_record(mesh) | {"sphere": [0.0, 1.0]}
    with pytest.raises(ValueError, match="4 values"):
        mesh_from_record(record, mesh.vertices, mesh.indices, 0)


def test_material_built_in_code_gets_explicit_slots_and_zero_tails() -> None:
    package = load_package(open_source(PACKAGES[0]))
    material = replace(package.models[0].kn5.materials[0], property_tails={}, sampler_slots={})
    back = material_from_record(material_record(material, "m.kn5", 0))
    assert list(back.sampler_slots.values()) == list(range(len(material.samplers)))
    assert set(back.property_tails.values()) <= {bytes(36)}
