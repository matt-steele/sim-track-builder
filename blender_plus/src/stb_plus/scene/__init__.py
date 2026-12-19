"""The kn5 as the Blender scene holds it: plain records and arrays, both ways, losslessly.

Public entry point of the `scene` category; no Blender dependency. The Blender build
realises every kn5 it exports into the scene's Game collection and writes the package
from that collection (Blender-first plan, slice 1). This category turns each kn5 record
into values Blender stores exactly (ID property dicts of ints, floats, strings and
lists; float32 vertex attributes) and back, so `stb_plus.blender.game` only moves them.
"""

from stb_plus.scene.records import (
    RECORD_KEY,
    VERTEX_WIDTH,
    joined_vertices,
    material_from_record,
    material_record,
    mesh_from_record,
    mesh_record,
    model_record,
    split_vertices,
    texture_from_record,
    texture_record,
)
from stb_plus.scene.tags import (
    TAGS_KEY,
    SemanticTags,
    ac_name,
    tags_from_node,
    tags_from_record,
    tags_record,
    validate,
)
from stb_plus.scene.tree import FlatNode, flat_nodes, node_from_record, node_record, tree

__all__ = [
    "RECORD_KEY",
    "TAGS_KEY",
    "VERTEX_WIDTH",
    "FlatNode",
    "SemanticTags",
    "ac_name",
    "flat_nodes",
    "joined_vertices",
    "material_from_record",
    "material_record",
    "mesh_from_record",
    "mesh_record",
    "model_record",
    "node_from_record",
    "node_record",
    "split_vertices",
    "tags_from_node",
    "tags_from_record",
    "tags_record",
    "texture_from_record",
    "texture_record",
    "tree",
    "validate",
]
