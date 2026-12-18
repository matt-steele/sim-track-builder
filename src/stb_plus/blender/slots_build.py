"""Writing the slots library `.blend` and its record (NFR-24; a library chore, not a build step).

Run by `scripts/blender/build_library.sh` when a group's graph or contract changes
(then raise `LIBRARY_VERSION`). Builds go on to append the groups and templates from
the written file (`slots_library`); nothing here runs during a track build.
"""

from __future__ import annotations

import json
from pathlib import Path

import bpy

from stb_plus.bake import (
    LIBRARY_VERSION,
    STOCK_SLOTS,
    group_contract,
    group_name,
    library_record,
    stock_slots,
    template_name,
)
from stb_plus.bake.library import BLEND_FILE, LIBRARY_MANIFEST

SOCKET_TYPES = {"RGBA": "NodeSocketColor", "VALUE": "NodeSocketFloat"}
"""Blender's interface socket type of each contract input kind."""
VERSION_PROPERTY = "stb_library_version"
"""Custom property on each group and template: the library version it came from."""


def build_group(shader: str) -> bpy.types.NodeTree:
    """A new slots node group of `shader`, built to its contract.

    Inside, a Principled shader previews the slots a viewport can show: `txDiffuse`
    as the base colour and `txNormal` as a tangent-space normal map.
    """
    tree = bpy.data.node_groups.new(group_name(shader), "ShaderNodeTree")
    for item in group_contract(shader):
        socket = tree.interface.new_socket(
            item.name, in_out="INPUT", socket_type=SOCKET_TYPES[item.kind]
        )
        socket.default_value = item.default if item.kind == "RGBA" else item.default[0]
        if item.kind == "VALUE":
            socket.min_value, socket.max_value = item.low, item.high
    tree.interface.new_socket("Shader", in_out="OUTPUT", socket_type="NodeSocketShader")
    inputs, outputs = tree.nodes.new("NodeGroupInput"), tree.nodes.new("NodeGroupOutput")
    shader_node = tree.nodes.new("ShaderNodeBsdfPrincipled")
    tree.links.new(shader_node.outputs["BSDF"], outputs.inputs["Shader"])
    names = {slot.name for slot in stock_slots(shader)}
    if "txDiffuse" in names:
        tree.links.new(inputs.outputs["txDiffuse"], shader_node.inputs["Base Color"])
    if "txNormal" in names:
        normal = tree.nodes.new("ShaderNodeNormalMap")
        tree.links.new(inputs.outputs["txNormal"], normal.inputs["Color"])
        tree.links.new(normal.outputs["Normal"], shader_node.inputs["Normal"])
    tree[VERSION_PROPERTY] = LIBRARY_VERSION
    return tree


def build_template(shader: str, group: bpy.types.NodeTree) -> bpy.types.Material:
    """A new template material of `shader`: its slots `group` wired to the output."""
    material = bpy.data.materials.new(template_name(shader))
    material.use_nodes = True
    tree = material.node_tree
    tree.nodes.clear()
    node = tree.nodes.new("ShaderNodeGroup")
    node.node_tree = group
    node.name = group.name
    output = tree.nodes.new("ShaderNodeOutputMaterial")
    tree.links.new(node.outputs["Shader"], output.inputs["Surface"])
    material["stb_shader"] = shader
    material[VERSION_PROPERTY] = LIBRARY_VERSION
    return material


def write_library(root: Path) -> Path:
    """Writes every stock shader's group and template to `root`, with `library.json`.

    Builds into the open session, writes only those data-blocks (with fake users, so
    they survive opening the file) and removes them again. Raises ValueError if the
    session already holds one of their names (Blender would rename the new one).
    Returns the `.blend`'s path.
    """
    shaders = sorted(STOCK_SLOTS)
    taken = [name for name in map(group_name, shaders) if name in bpy.data.node_groups]
    taken += [name for name in map(template_name, shaders) if name in bpy.data.materials]
    if taken:
        raise ValueError(f"the session already has {', '.join(taken)}: open an empty file")
    groups = [build_group(shader) for shader in shaders]
    templates = [build_template(*pair) for pair in zip(shaders, groups, strict=True)]
    root.mkdir(parents=True, exist_ok=True)
    blend = root / BLEND_FILE
    bpy.data.libraries.write(str(blend), {*groups, *templates}, fake_user=True)
    for material in templates:
        bpy.data.materials.remove(material)
    for group in groups:
        bpy.data.node_groups.remove(group)
    record = library_record(blend, bpy.app.version_string)
    (root / LIBRARY_MANIFEST).write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")
    return blend
