"""kn5 writer: byte-for-byte round trip on every fixture, and refusal of what kn5 can't hold.

Covers FR-12 (own writer, tested against the fixtures' kn5 files) and NFR-7 (AC1 limits).
"""

import zipfile
from dataclasses import replace
from pathlib import Path

import numpy as np
import pytest

from builders import DummySpec, kn5_bytes, sample_tree
from stb_plus.core import (
    MAX_MESH_VERTICES,
    NODE_DUMMY,
    NODE_MESH,
    FormatError,
    Material,
    Node,
    read_kn5,
    write_kn5,
)
from stb_plus.core.kn5 import MAX_DEPTH, VERTEX_FLOATS

FIXTURES = Path(__file__).resolve().parents[1] / "contract" / "fixtures"
FIXTURE_ZIPS = sorted(FIXTURES.glob("**/*_ac.zip"))


def fixture_kn5(path: Path) -> list[bytes]:
    """Every kn5 file inside one fixture zip."""
    with zipfile.ZipFile(path) as archive:
        return [archive.read(n) for n in archive.namelist() if n.endswith(".kn5")]


@pytest.mark.parametrize("path", FIXTURE_ZIPS, ids=lambda p: f"{p.parent.name}/{p.name}")
def test_every_fixture_kn5_round_trips_byte_for_byte(path):
    files = fixture_kn5(path)
    assert files
    for data in files:
        assert write_kn5(read_kn5(data)) == data


def test_small_file_round_trips_and_raw_records_survive():
    data = kn5_bytes(sample_tree(), materials=("road", "grass"))
    assert write_kn5(read_kn5(data)) == data


def test_a_changed_value_reaches_the_file():
    kn5 = read_kn5(kn5_bytes(sample_tree()))
    road = kn5.root.children[0]
    hidden = replace(road, mesh=replace(road.mesh, visible=False, renderable=False))
    root = replace(kn5.root, children=(hidden, *kn5.root.children[1:]))
    again = read_kn5(write_kn5(replace(kn5, root=root))).root.children[0]
    assert (again.mesh.visible, again.mesh.renderable) == (False, False)
    assert np.array_equal(again.mesh.vertices, road.mesh.vertices)


def test_nodes_built_in_code_take_default_tails_and_slots():
    kn5 = read_kn5(kn5_bytes(sample_tree()))
    material = Material(
        "new", "ksPerPixel", 0, False, 0, {"ksDiffuse": 0.4}, {"txDiffuse": "a.dds"}
    )
    child = Node(NODE_DUMMY, "extra", True, matrix=np.identity(4))
    root = replace(kn5.root, children=(*kn5.root.children, child))
    again = read_kn5(write_kn5(replace(kn5, materials=(material,), root=root)))
    written = again.materials[0]
    assert written.property_tails == {"ksDiffuse": bytes(36)}
    assert written.sampler_slots == {"txDiffuse": 0}
    assert again.root.children[-1].name == "extra"


def _with_road_mesh(**changes):
    """The sample file with its road mesh changed, as a Kn5."""
    kn5 = read_kn5(kn5_bytes(sample_tree()))
    road = kn5.root.children[0]
    root = replace(kn5.root, children=(replace(road, mesh=replace(road.mesh, **changes)),))
    return replace(kn5, root=root)


def test_refuses_meshes_the_format_cannot_hold():
    too_many = np.zeros((MAX_MESH_VERTICES + 1, VERTEX_FLOATS), dtype=np.float32)
    with pytest.raises(FormatError, match="vertices, over"):
        write_kn5(_with_road_mesh(vertices=too_many, indices=np.array([0, 1, 2])))
    with pytest.raises(FormatError, match="index outside"):
        write_kn5(_with_road_mesh(indices=np.array([0, 1, 4])))
    with pytest.raises(FormatError, match="index outside"):
        write_kn5(_with_road_mesh(indices=np.array([0, 1, -1])))
    with pytest.raises(FormatError, match="material 3"):
        write_kn5(_with_road_mesh(material_id=3))
    with pytest.raises(FormatError, match="shape"):
        write_kn5(_with_road_mesh(vertices=np.zeros((4, 8), dtype=np.float32)))


def test_refuses_bad_versions_tails_payloads_and_depth():
    kn5 = read_kn5(kn5_bytes(sample_tree()))
    with pytest.raises(FormatError, match="version 5"):
        write_kn5(replace(kn5, version=5))
    bad_tail = replace(kn5.materials[0], property_tails={"ksDiffuse": b"x"})
    with pytest.raises(FormatError, match="tail"):
        write_kn5(replace(kn5, materials=(bad_tail,)))
    with pytest.raises(FormatError, match="without its payload"):
        write_kn5(replace(kn5, root=Node(NODE_MESH, "empty", True)))
    node = Node(NODE_DUMMY, "leaf", True, matrix=np.identity(4))
    for depth in range(MAX_DEPTH + 1):
        node = Node(NODE_DUMMY, f"d{depth}", True, matrix=np.identity(4), children=(node,))
    with pytest.raises(FormatError, match="deeper"):
        write_kn5(replace(kn5, root=node))


def test_an_empty_dummy_tree_round_trips():
    data = kn5_bytes(DummySpec("root"))
    assert write_kn5(read_kn5(data)) == data
