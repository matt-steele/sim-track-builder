"""What a textured preview draws of a kn5 and how its textures combine (T-75; FR-22)."""

import numpy as np
import pytest

from stb_plus.core import Kn5, Material, Mesh, Node
from stb_plus.visual import (
    BLEND,
    CLIP,
    DETAIL,
    MULTILAYER,
    OPAQUE,
    PLAIN,
    is_colour_sampler,
    preview_material,
    preview_meshes,
)
from stb_plus.visual.kn5_preview import DEFAULT_ALPHA_REF

MESH_NODE, DUMMY_NODE = 2, 1
"""kn5 node kinds: static mesh and dummy."""


def material(shader="ksPerPixel", samplers=None, props=None, **flags):
    """A material; `flags` may set `blend` (mode) and `tested` (alpha test)."""
    blend, tested = flags.get("blend", 0), flags.get("tested", False)
    samplers = samplers if samplers is not None else {"txDiffuse": "d.dds"}
    return Material("m", shader, blend, tested, 0, props or {}, samplers)


def mesh_node(name, **flags):
    """One triangle, UVs (0, 0), (1, 0), (0, 1); `flags` override visible, renderable,
    lod_in and active."""
    vertices = np.zeros((3, 11), np.float32)
    vertices[:, 0] = [0, 1, 0]
    vertices[:, 2] = [0, 0, 1]
    vertices[:, 6:8] = [[0, 0], [1, 0], [0, 1]]
    mesh = Mesh(
        cast_shadows=False,
        visible=flags.get("visible", True),
        transparent=False,
        vertices=vertices,
        indices=np.array([0, 1, 2], np.uint16),
        material_id=0,
        layer=0,
        lod_in=flags.get("lod_in", 0.0),
        lod_out=0.0,
        sphere=(0.0, 0.0, 0.0, 1.0),
        renderable=flags.get("renderable", True),
    )
    return Node(MESH_NODE, name, flags.get("active", True), mesh=mesh)


def kn5(*children, matrix=None):
    root = Node(DUMMY_NODE, "root", True, matrix=matrix, children=tuple(children))
    return Kn5(6, None, (), (material(),), root)


def test_only_what_ac_draws_up_close_is_kept():
    tree = kn5(
        mesh_node("drawn"),
        mesh_node("hidden", visible=False),
        mesh_node("not_rendered", renderable=False),
        mesh_node("far_lod", lod_in=300.0),
        mesh_node("inactive", active=False),
    )
    assert [m.name for m in preview_meshes(tree)] == ["drawn"]


def test_positions_go_through_the_node_matrix_and_offset_into_blenders_frame():
    # Row-vector matrix moving x by 10; the model sits 5 m further along kn5 x.
    move = np.identity(4)
    move[3, 0] = 10.0
    (mesh,) = preview_meshes(kn5(mesh_node("a"), matrix=move), offset=(5.0, 0.0, 0.0))
    # kn5 (x, y, z) is Blender (x, -z, y): the third vertex at kn5 z = 1 is Blender y = -1.
    assert mesh.positions[0] == pytest.approx([15.0, 0.0, 0.0])
    assert mesh.positions[2] == pytest.approx([15.0, -1.0, 0.0])
    assert mesh.faces.tolist() == [[0, 1, 2]]
    assert mesh.uvs[1].tolist() == [1.0, 0.0]
    assert mesh.material == 0


def test_plain_shaders_draw_their_diffuse_with_their_alpha():
    assert preview_material(material()).kind == PLAIN
    assert preview_material(material()).alpha == OPAQUE
    cut = preview_material(material("ksPerPixelAT", tested=True, props={"ksAlphaRef": 0.15}))
    assert (cut.alpha, cut.alpha_ref) == (CLIP, pytest.approx(0.15))
    assert preview_material(material(tested=True, props={"ksAlphaRef": 0.0})).alpha_ref == 0.0
    assert preview_material(material(tested=True)).alpha_ref == DEFAULT_ALPHA_REF
    assert preview_material(material("ksPerPixelAlpha", blend=1)).alpha == BLEND
    assert preview_material(material(samplers={})).diffuse is None


def test_the_detail_shader_tiles_its_detail_unless_switched_off():
    samplers = {"txDiffuse": "ao.dds", "txDetail": "asphalt.dds"}
    look = preview_material(
        material("ksPerPixelMultiMap_NMDetail", samplers, {"detailUVMultiplier": 20.0})
    )
    assert (look.kind, look.layers) == (DETAIL, (("asphalt.dds", 20.0),))
    off = material("ksPerPixelMultiMap_NMDetail", samplers, {"useDetail": 0.0})
    assert preview_material(off).kind == PLAIN


def test_the_multilayer_shader_weights_four_details_by_its_mask():
    samplers = {"txDiffuse": "macro.dds", "txMask": "mask.dds"}
    samplers |= {f"txDetail{c}": f"{c}.dds" for c in "RGBA"}
    props = {"multR": 0.1, "multG": 0.2, "multB": 0.3, "multA": 0.4}
    look = preview_material(material("ksMultilayer_fresnel_nm", samplers, props))
    assert look.kind == MULTILAYER
    assert look.mask == "mask.dds"
    assert look.layers == (("R.dds", 0.1), ("G.dds", 0.2), ("B.dds", 0.3), ("A.dds", 0.4))
    del samplers["txDetailA"]
    assert preview_material(material("ksMultilayer_fresnel_nm", samplers, props)).kind == PLAIN


def test_mask_normal_and_data_samplers_are_not_colour():
    for sampler in ("txMask", "txNormal", "txMaps"):
        assert not is_colour_sampler(sampler)
    for sampler in ("txDiffuse", "txDetail", "txDetailR"):
        assert is_colour_sampler(sampler)
