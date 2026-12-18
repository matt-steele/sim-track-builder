"""The slots groups and template materials, appended from the versioned library (NFR-24).

A build never generates a slots group: it appends the group, or a template material
with its group, from the `.blend` that `library.json` names (`stb_plus.bake.library`),
once per session or saved file, and checks the group against its contract (NFR-22).
"""

from __future__ import annotations

from pathlib import Path

import bpy

from stb_plus.bake import (
    BLEND_DIR,
    LIBRARY_VERSION,
    contract_problems,
    group_name,
    load_library,
    output_problems,
    template_name,
)
from stb_plus.bake.slots import GroupInput

VERSION_PROPERTY = "stb_library_version"
"""Custom property on each group and template: the library version it came from."""


def library_blend(root: Path = BLEND_DIR) -> Path:
    """The `.blend` the library's record in `root` names."""
    return load_library(root).path


def library_group(shader: str, root: Path = BLEND_DIR) -> bpy.types.NodeTree:
    """The slots group of `shader`: the open file's, else appended from the library.

    Raises ValueError if the appended group breaks its contract or is from another
    library version than the code's.
    """
    name = group_name(shader)
    tree = bpy.data.node_groups.get(name)
    if tree is None:
        _append(library_blend(root), "node_groups", name)
        tree = bpy.data.node_groups[name]
        problems = group_problems(shader, tree)
        if problems:
            raise ValueError(f"library group {name}: {'; '.join(problems)}")
    return tree


def group_problems(shader: str, tree: bpy.types.NodeTree) -> list[str]:
    """What is wrong with `tree` as `shader`'s slots group: contract and library version."""
    problems = contract_problems(shader, read_contract(tree))
    problems += output_problems(shader, read_outputs(tree))
    version = tree.get(VERSION_PROPERTY)
    if version != LIBRARY_VERSION:
        problems.append(f"library version {version}, the code wants {LIBRARY_VERSION}")
    return problems


def library_template(shader: str, root: Path = BLEND_DIR) -> bpy.types.Material:
    """The template material of `shader`, appended once, ending in `library_group(shader)`.

    A template appended while its group is already in the file brings a duplicate
    group with it; the template is pointed back at the file's group and the copy goes.
    """
    group = library_group(shader, root)
    name = template_name(shader)
    material = bpy.data.materials.get(name)
    if material is None:
        _append(library_blend(root), "materials", name)
        material = bpy.data.materials[name]
        for node in material.node_tree.nodes:
            if node.bl_idname == "ShaderNodeGroup" and node.node_tree is not group:
                duplicate, node.node_tree = node.node_tree, group
                if duplicate is not None and duplicate.users == 0:
                    bpy.data.node_groups.remove(duplicate)
    return material


def _append(blend: Path, kind: str, name: str) -> None:
    """Appends the data-block `name` of `kind` (`materials`, `node_groups`) from `blend`.

    Raises ValueError if the file has no such data-block.
    """
    with bpy.data.libraries.load(str(blend), link=False) as (source, target):
        if name not in getattr(source, kind):
            raise ValueError(f"{blend.name} has no {kind} {name}")
        setattr(target, kind, [name])


def read_contract(tree: bpy.types.NodeTree) -> tuple[GroupInput, ...]:
    """The inputs a slots node group really has, for `stb_plus.bake.contract_problems`."""
    found = []
    for item in tree.interface.items_tree:
        if item.item_type != "SOCKET" or item.in_out != "INPUT":
            continue
        if item.socket_type == "NodeSocketColor":
            default = tuple(round(float(v), 6) for v in item.default_value)
            found.append(GroupInput(item.name, "RGBA", 0.0, 1.0, default))
        else:
            default = (round(float(item.default_value), 6),)
            found.append(GroupInput(item.name, "VALUE", item.min_value, item.max_value, default))
    return tuple(found)


def read_outputs(tree: bpy.types.NodeTree) -> tuple[str, ...]:
    """A node group's output names in order, a non-shader one marked (`output_problems`)."""
    return tuple(
        item.name if item.socket_type == "NodeSocketShader" else f"{item.name} ({item.socket_type})"
        for item in tree.interface.items_tree
        if item.item_type == "SOCKET" and item.in_out == "OUTPUT"
    )
