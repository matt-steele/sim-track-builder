"""The baked relief normal map in the terrain's Blender material."""

from __future__ import annotations

import bpy
import numpy as np

from stb_plus.blender.terrain import RELIEF_NORMAL, _image, _relief_normal


def _material(name: str) -> tuple[bpy.types.Material, bpy.types.NodeSocket]:
    """A node material and its Principled shader's normal input."""
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    shader = next(n for n in material.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    return material, shader.inputs["Normal"]


def _flat_image() -> bpy.types.Image:
    """A 4 x 4 flat normal map as a packed image."""
    return _image(RELIEF_NORMAL, np.full((4, 4, 4), (128, 128, 255, 255), dtype=np.uint8))


def test_the_relief_map_alone_drives_an_unlinked_normal() -> None:
    material, normal = _material("relief_alone")
    _relief_normal(material, _flat_image())
    source = normal.links[0].from_node
    assert source.bl_idname == "ShaderNodeNormalMap"
    texture = source.inputs["Color"].links[0].from_node
    assert texture.label == RELIEF_NORMAL
    assert texture.image.name.startswith(f"stb_terrain_{RELIEF_NORMAL}")
    assert texture.image.colorspace_settings.name == "Non-Color"
    assert texture.inputs["Vector"].links[0].from_socket.name == "UV"


def test_the_relief_map_is_summed_with_a_detail_normal_about_the_surface() -> None:
    material, normal = _material("relief_with_detail")
    nodes, links = material.node_tree.nodes, material.node_tree.links
    detail = nodes.new("ShaderNodeNormalMap")
    links.new(detail.outputs["Normal"], normal)
    _relief_normal(material, _flat_image())
    unit = normal.links[0].from_node
    assert (unit.bl_idname, unit.operation) == ("ShaderNodeVectorMath", "NORMALIZE")
    less = unit.inputs[0].links[0].from_node
    assert less.operation == "SUBTRACT"
    assert less.inputs[1].links[0].from_node.bl_idname == "ShaderNodeNewGeometry"
    total = less.inputs[0].links[0].from_node
    assert total.operation == "ADD"
    assert total.inputs[0].links[0].from_node == detail
    assert total.inputs[1].links[0].from_node.bl_idname == "ShaderNodeNormalMap"
