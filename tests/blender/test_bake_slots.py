"""Node materials baked to stock-shader slots within a tolerance (FR-33, NFR-22, NFR-23)."""

from __future__ import annotations

import bpy
import numpy as np
import pytest
from mathutils import Vector

from stb_plus.bake import (
    STOCK_SLOTS,
    Sun,
    contract_problems,
    group_name,
    image_difference,
    stock_slots,
)
from stb_plus.blender.bake_scene import (
    SUN_NAME,
    add_sun,
    as_one,
    bake_materials,
    baking,
    select_only,
)
from stb_plus.blender.bake_slots import (
    BakeTarget,
    add_slots_node,
    bake_slots,
    kept_slots,
    slots_group,
    slots_material,
    slots_node,
)
from stb_plus.blender.slots_library import read_contract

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
    assert bpy.data.images["stb_bake_txDiffuse"].use_fake_user
    assert "stb_bake_scratch" not in bpy.data.images


def test_objects_sharing_an_atlas_bake_into_one_image_and_twice_the_same() -> None:
    left, right = _plane("stb_test_left"), _plane("stb_test_right", 3.0)
    material = _ramp_material("stb_test_shared")
    for obj, (u0, u1) in ((left, (0.0, 0.5)), (right, (0.5, 1.0))):
        obj.data.materials.append(material)
        uvs = np.asarray([(u0, 0), (u1, 0), (u1, 1), (u0, 0), (u1, 1), (u0, 1)], dtype=np.float32)
        obj.data.uv_layers["atlas"].data.foreach_set("uv", uvs.ravel())
    target = BakeTarget([left, right], "atlas", SIDE)
    objects_before, meshes_before = len(bpy.data.objects), len(bpy.data.meshes)
    first = bake_slots(target, ROAD)["txDiffuse"]
    assert first[SIDE // 2, 2, 3] < 30
    assert first[SIDE // 2, SIDE - 3, 3] > 225
    again = bake_slots(target, ROAD)["txDiffuse"]
    assert np.array_equal(first, again)
    # The two were baked as one joined copy, which is gone again with its meshes.
    assert len(bpy.data.objects) == objects_before
    assert len(bpy.data.meshes) == meshes_before
    with as_one([left]) as one:
        assert one == left


def test_every_material_slot_is_baked_and_an_object_without_one_is_refused() -> None:
    # Two triangles, the second on a second material slot whose graph is unlinked.
    plane = _plane("stb_test_two_slots")
    ramp = _ramp_material("stb_test_slot_ramp")
    plain, _ = slots_material("stb_test_slot_plain", ROAD)
    plane.data.materials.append(ramp)
    plane.data.materials.append(plain)
    plane.data.polygons[1].material_index = 1
    assert bake_materials([plane, plane]) == [ramp, plain]
    # A side that is no power of two is baked at the next one down.
    baked = bake_slots(BakeTarget([plane], "atlas", SIDE + 9), ROAD)["txDiffuse"]
    assert baked.shape == (SIDE, SIDE, 4)
    # Below the diagonal the ramp (blue 0.25); above it the unlinked default, white.
    assert baked[4, SIDE - 4, 2] < 200
    assert tuple(baked[SIDE - 4, 4, :3]) == (255, 255, 255)
    bare = _plane("stb_test_bare")
    with pytest.raises(ValueError, match="stb_test_bare has no material"):
        bake_slots(BakeTarget([bare], "atlas", SIDE), ROAD)
    bare.data.materials.append(None)
    with pytest.raises(ValueError, match="stb_test_bare has no material"):
        bake_materials([bare])
    assert len(ramp.node_tree.nodes) == len(_ramp_material("stb_test_slot_fresh").node_tree.nodes)


def test_a_bake_puts_the_scenes_settings_and_selection_back() -> None:
    plane, other = _plane("stb_test_settings"), _plane("stb_test_selected", 5.0)
    plane.data.materials.append(_ramp_material("stb_test_settings_ramp"))
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples, scene.cycles.device = 37, "CPU"
    scene.render.bake.margin, scene.render.bake.use_clear = 3, True
    scene.render.engine = "BLENDER_EEVEE"
    select_only([other])
    bake_slots(BakeTarget([plane], "atlas", SIDE), ROAD)
    assert scene.render.engine == "BLENDER_EEVEE"
    assert (scene.cycles.samples, scene.render.bake.margin) == (37, 3)
    assert scene.render.bake.use_clear
    assert bpy.context.selected_objects == [other]
    assert bpy.context.view_layer.objects.active == other
    # A failure inside the block restores them too; nothing selected stays nothing.
    select_only([])
    seen = []
    with pytest.raises(ValueError, match="no slots"), baking(2):
        seen.append(scene.cycles.samples) or stock_slots("no slots")
    assert seen == [2]
    assert (scene.render.engine, scene.cycles.samples) == ("BLENDER_EEVEE", 37)
    assert bpy.context.selected_objects == []


def test_texels_outside_the_uv_islands_take_the_nearest_baked_colour() -> None:
    # The plane's UVs fill only the left half of the image.
    plane = _plane("stb_test_half")
    plane.data.materials.append(_ramp_material("stb_test_half_ramp"))
    uvs = np.asarray([(0, 0), (0.5, 0), (0.5, 1), (0, 0), (0.5, 1), (0, 1)], dtype=np.float32)
    plane.data.uv_layers["atlas"].data.foreach_set("uv", uvs.ravel())
    baked = bake_slots(BakeTarget([plane], "atlas", SIDE), ROAD)
    diffuse = baked["txDiffuse"]
    # Far outside the island and its margin: not the clear colour, but the island's edge.
    assert diffuse[SIDE // 2, SIDE - 2, 2] == pytest.approx(int(_srgb(np.array(0.25))), abs=3)
    assert diffuse[SIDE // 2, SIDE - 2, 3] > 100
    assert tuple(baked["txNormal"][2, SIDE - 2]) == (128, 128, 255)
    # The packed image is the finished one, alpha included.
    kept = np.asarray(bpy.data.images["stb_bake_txDiffuse"].pixels).reshape(SIDE, SIDE, 4)
    assert np.array_equal(np.rint(kept * 255).astype(np.uint8), diffuse)
    again = kept_slots(ROAD)
    assert all(np.array_equal(again[name], baked[name]) for name in baked)
    assert slots_node(add_slots_node_material(), ROAD).outputs["Shader"].links == ()


def add_slots_node_material() -> bpy.types.Material:
    """A material with its own preview and the road's slots node beside it."""
    material = bpy.data.materials.new("stb_test_beside")
    material.use_nodes = True
    add_slots_node(material, ROAD)
    assert material["stb_shader"] == ROAD
    return material


def test_the_sun_lamp_shines_from_where_the_sun_stands_and_is_placed_once() -> None:
    # A sun due east, 30 degrees up: its light travels west and down.
    add_sun(Sun(180.0, 10.0, "default"))
    lamp = add_sun(Sun(90.0, 30.0, "sky"))
    travel = lamp.rotation_euler.to_matrix() @ Vector((0.0, 0.0, -1.0))
    assert tuple(travel) == pytest.approx((-np.cos(np.radians(30)), 0.0, -0.5), abs=1e-5)
    assert lamp.data.type == "SUN"
    assert lamp["stb_sun_source"] == "sky"
    assert lamp.hide_render
    assert [o.name for o in bpy.data.collections[SUN_NAME].objects] == [SUN_NAME]
