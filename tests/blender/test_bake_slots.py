"""Node materials baked to stock-shader slots within a tolerance (FR-33, NFR-22, NFR-23)."""

from __future__ import annotations

import bpy
import numpy as np
import pytest

from stb_plus.bake import STOCK_SLOTS, contract_problems, group_name, image_difference
from stb_plus.blender.bake_slots import (
    BakeTarget,
    bake_slots,
    read_contract,
    slots_group,
    slots_material,
    slots_node,
)

ROAD = "ksPerPixelMultiMap_NMDetail"
TERRAIN = "ksMultilayer_fresnel_nm"
SIDE = 32


def _plane(name: str, x0: float = 0.0) -> bpy.types.Object:
    """A 1 m square (two triangles) whose UVs fill the image, u along x and v along y."""
    mesh = bpy.data.meshes.new(name)
    corners = [(x0, 0, 0), (x0 + 1, 0, 0), (x0 + 1, 1, 0), (x0, 1, 0)]
    mesh.from_pydata(corners, [], [(0, 1, 2), (0, 2, 3)])
    layer = mesh.uv_layers.new(name="atlas")
    uvs = [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)]
    layer.data.foreach_set("uv", np.asarray(uvs, dtype=np.float32).ravel())
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def _ramp_material(name: str) -> bpy.types.Material:
    """A road material whose graph is known: txDiffuse = (u, v, 0.25), alpha = u, maps unlinked."""
    material, node = slots_material(name, ROAD)
    tree = material.node_tree
    uv = tree.nodes.new("ShaderNodeUVMap")
    uv.uv_map = "atlas"
    split = tree.nodes.new("ShaderNodeSeparateXYZ")
    join = tree.nodes.new("ShaderNodeCombineColor")
    join.inputs["Blue"].default_value = 0.25
    tree.links.new(uv.outputs["UV"], split.inputs[0])
    tree.links.new(split.outputs["X"], join.inputs["Red"])
    tree.links.new(split.outputs["Y"], join.inputs["Green"])
    tree.links.new(join.outputs["Color"], node.inputs["txDiffuse"])
    tree.links.new(split.outputs["X"], node.inputs["txDiffuseAlpha"])
    return material


def _srgb(linear: np.ndarray) -> np.ndarray:
    """Linear 0..1 as sRGB bytes."""
    curve = np.where(linear <= 0.0031308, linear * 12.92, 1.055 * linear ** (1 / 2.4) - 0.055)
    return np.rint(curve * 255.0).astype(np.uint8)


@pytest.mark.parametrize("shader", sorted(STOCK_SLOTS))
def test_each_slots_group_is_built_to_its_contract(shader: str) -> None:
    tree = slots_group(shader)
    assert tree.name == group_name(shader)
    assert contract_problems(shader, read_contract(tree)) == []
    assert slots_group(shader) is tree


def test_a_group_that_drifts_from_its_contract_is_reported() -> None:
    tree = slots_group(TERRAIN).copy()
    tree.interface.new_socket("txSnow", in_out="INPUT", socket_type="NodeSocketColor")
    assert contract_problems(TERRAIN, read_contract(tree)) == [
        "input txSnow is not in the contract"
    ]


def test_a_material_without_the_slots_group_cannot_be_baked() -> None:
    material, node = slots_material("stb_test_terrain", TERRAIN)
    assert slots_node(material, TERRAIN) == node
    assert material["stb_shader"] == TERRAIN
    with pytest.raises(ValueError, match="stb_slots_ksPerPixelMultiMap_NMDetail"):
        slots_node(material, ROAD)


def test_the_graph_is_baked_to_every_slot_within_tolerance() -> None:
    plane = _plane("stb_test_bake_plane")
    material = _ramp_material("stb_test_ramp")
    plane.data.materials.append(material)
    surface = material.node_tree.nodes["Material Output"].inputs["Surface"].links[0].from_node
    nodes_before = len(material.node_tree.nodes)
    baked = bake_slots(BakeTarget([plane], "atlas", SIDE), ROAD)
    # The expected images, texel centres: u along the columns, v along the rows.
    centre = (np.arange(SIDE) + 0.5) / SIDE
    u, v = np.meshgrid(centre, centre)
    diffuse = np.dstack([_srgb(u), _srgb(v), _srgb(np.full_like(u, 0.25)), np.rint(u * 255)])
    assert baked["txDiffuse"].shape == (SIDE, SIDE, 4)
    assert image_difference(baked["txDiffuse"], diffuse.astype(np.uint8), 3).bad_share == 0.0
    flat = np.broadcast_to(np.array((128, 128, 255), dtype=np.uint8), (SIDE, SIDE, 3))
    assert image_difference(baked["txNormal"], flat, 1).bad_share == 0.0
    assert not baked["txMaps"].any()
    # The material is as it was, and the baked images stay in the .blend.
    after = material.node_tree.nodes["Material Output"].inputs["Surface"].links[0].from_node
    assert after == surface
    assert len(material.node_tree.nodes) == nodes_before
    assert bpy.data.images["stb_bake_txDiffuse"].packed_file is not None
    assert "stb_bake_scratch" not in bpy.data.images


def test_objects_sharing_an_atlas_bake_into_one_image_and_twice_the_same() -> None:
    left, right = _plane("stb_test_left"), _plane("stb_test_right", 3.0)
    material = _ramp_material("stb_test_shared")
    for obj, (u0, u1) in ((left, (0.0, 0.5)), (right, (0.5, 1.0))):
        obj.data.materials.append(material)
        uvs = np.asarray([(u0, 0), (u1, 0), (u1, 1), (u0, 0), (u1, 1), (u0, 1)], dtype=np.float32)
        obj.data.uv_layers["atlas"].data.foreach_set("uv", uvs.ravel())
    target = BakeTarget([left, right], "atlas", SIDE)
    first = bake_slots(target, ROAD)["txDiffuse"]
    assert first[SIDE // 2, 2, 3] < 30
    assert first[SIDE // 2, SIDE - 3, 3] > 225
    again = bake_slots(target, ROAD)["txDiffuse"]
    assert np.array_equal(first, again)
