"""kn5 reader: structure, transforms, raw records and refusal of bad input."""

import struct

import numpy as np
import pytest

from builders import DummySpec, MeshSpec, kn5_bytes, node_bytes, sample_tree, translation
from stb_plus.core.binary import FormatError
from stb_plus.core.kn5 import MAX_DEPTH, read_kn5


def test_reads_header_textures_and_materials():
    kn5 = read_kn5(kn5_bytes(sample_tree(), materials=("road", "grass")))
    assert (kn5.version, kn5.extra) == (6, 0)
    assert [(t.name, t.data) for t in kn5.textures] == [("a.dds", b"DDS ")]
    assert [m.name for m in kn5.materials] == ["road", "grass"]
    material = kn5.materials[0]
    assert material.shader == "ksPerPixel"
    assert material.properties == {"ksDiffuse": 0.5}
    assert material.samplers == {"txDiffuse": "a.dds"}


def test_reads_the_node_tree_and_mesh_payload():
    root = read_kn5(kn5_bytes(sample_tree())).root
    assert root.name == "root"
    assert [c.name for c in root.children] == ["1ROAD0", "AC_START_0", "TREES_0"]
    road = root.children[0].mesh
    assert road is not None
    assert road.positions.shape == (4, 3)
    assert road.indices.tolist() == [0, 1, 2, 0, 2, 3]
    assert (road.material_id, road.visible, road.renderable) == (0, True, True)


def test_walk_composes_row_vector_transforms():
    inner = DummySpec("inner", translation(0, 1, 0), [MeshSpec("m", [[0, 0, 0]] * 3, [0, 1, 2])])
    outer = DummySpec("outer", translation(10, 0, 0), [inner])
    worlds = {
        n.name: w for n, w in read_kn5(kn5_bytes(DummySpec("root", children=[outer]))).root.walk()
    }
    assert np.allclose(worlds["m"][3, :3], [10, 1, 0])


def test_raw_is_the_nodes_own_record_without_children():
    tree = sample_tree()
    root = read_kn5(kn5_bytes(tree)).root
    assert root.children[0].raw == node_bytes(tree.children[0])
    start = root.children[1]
    whole = node_bytes(tree.children[1])
    assert whole == start.raw + start.children[0].raw


def test_every_truncated_prefix_is_refused():
    data = kn5_bytes(sample_tree())
    for size in range(len(data)):
        with pytest.raises(FormatError):
            read_kn5(data[:size])


def test_refuses_bad_magic_version_and_trailing_bytes():
    data = kn5_bytes(sample_tree())
    with pytest.raises(FormatError, match="magic"):
        read_kn5(b"xx6969" + data[6:])
    with pytest.raises(FormatError, match="version 5"):
        read_kn5(data[:6] + struct.pack("<i", 5) + data[10:])
    with pytest.raises(FormatError, match="left after"):
        read_kn5(data + b"\0")


def test_refuses_skinned_meshes():
    data = kn5_bytes(DummySpec("root"))
    root_at = data.rindex(b"\x04\x00\x00\x00root") - 4
    skinned = data[:root_at] + struct.pack("<i", 3) + data[root_at + 4 :]
    with pytest.raises(FormatError, match="unsupported type 3"):
        read_kn5(skinned)


def test_refuses_nesting_deeper_than_the_cap():
    node: DummySpec = DummySpec("leaf")
    for depth in range(MAX_DEPTH + 1):
        node = DummySpec(f"d{depth}", children=[node])
    with pytest.raises(FormatError, match="deeper"):
        read_kn5(kn5_bytes(node))
