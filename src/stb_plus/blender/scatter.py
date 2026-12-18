"""The scatter in the `.blend`: point clouds the Geometry Nodes group fills with models.

Each merged scatter mesh of the plan is an object holding one point per instance
(its variant, turn and scale as attributes, `stb_plus.scatter.nodes`) with the
`STB Scatter Instances` group as a modifier, which puts the kind's models on the
points. The models sit in a collection per kind (`STB scatter models`), out of
sight 10 km below the track; they draw with their pack texture (the same DDS the
kn5 carries, packed into the `.blend`) as their look says: a normal map for scanned
rocks, cut-out alpha (and the normal map rendered from the scan) for foliage cards.
Far LOD cards are in the file but do not render: the near cards they stand in for
show. The kn5 is read back from these
objects (`scatter_read`).
"""

from __future__ import annotations

import tempfile
from pathlib import Path

import bpy
import numpy as np

from stb_plus.blender.edges import uv_normal_map
from stb_plus.blender.objects import collection, mesh_object
from stb_plus.blender.scatter_nodes import instances_group, set_input
from stb_plus.build import BuildPlan, MeshData, scatter_objects, to_blender
from stb_plus.scatter import (
    INDEX,
    KEEP,
    SCALE,
    VARIANT,
    YAW,
    ScatterBuild,
    ScatterMesh,
    Shape,
    keep_numbers,
    look_of,
)

COLLECTION = "STB scatter"
"""Collection holding the scatter point clouds."""
MODELS_COLLECTION = "STB scatter models"
"""Collection holding one collection of models per kind."""
MODEL_FORMAT = "stb_scatter_{}_{:02d}"
"""Name of a kind's model, by variant: names sort in variant order (the group picks by order)."""
MODELS_DEPTH_M = -10_000.0
"""Where the models stand, below everything (the group places them at each point)."""
CUSTOM_NORMAL = "custom_normal"
"""Blender's attribute of custom normals; on the point domain, one free normal per vertex."""
MATERIAL_FORMAT = "stb_scatter_{}"
"""`.blend` material name per pack texture role."""
ROUGHNESS = 0.9
"""Natural surfaces are matte."""


def add_scatter(plan: BuildPlan) -> list[bpy.types.Object]:
    """Creates a point cloud with the scatter group for every merged mesh of the plan."""
    if plan.scatter is None or not plan.scatter.meshes:
        return []
    target, group = collection(COLLECTION), instances_group()
    models: dict[str, bpy.types.Collection] = {}
    objects = []
    for mesh in plan.scatter.meshes:
        if mesh.kind not in models:
            models[mesh.kind] = kind_models(plan, mesh.kind)
        obj = point_cloud(mesh, target)
        modifier = obj.modifiers.new(group.name, "NODES")
        modifier.node_group = group
        set_input(modifier, "Models", models[mesh.kind])
        # why: far cards repeat planes of the near cards; the game swaps them by distance.
        obj.hide_render = obj.hide_viewport = mesh.lod_in_m > 0.0
        objects.append(obj)
    return objects


def point_cloud(mesh: ScatterMesh, target: bpy.types.Collection) -> bpy.types.Object:
    """An object of one point per instance of `mesh`, tagged like the mesh it stands for.

    Raises ValueError for a mesh without its instances' layout.
    """
    if mesh.layout is None:
        raise ValueError(f"scatter mesh {mesh.name} has no layout to place")
    layout = mesh.layout
    data = bpy.data.meshes.new(mesh.name)
    data.vertices.add(len(layout.positions))
    data.vertices.foreach_set("co", to_blender(layout.positions).astype(np.float32).ravel())
    # A kn5 turn about +y is a turn about Blender's +z the other way (`to_blender`).
    columns = {
        VARIANT: ("INT", layout.variant),
        YAW: ("FLOAT", -layout.yaw),
        SCALE: ("FLOAT", layout.scale),
        KEEP: ("FLOAT", keep_numbers(len(layout.positions))),
        INDEX: ("INT", np.arange(len(layout.positions))),
    }
    for name, (kind, values) in columns.items():
        dtype = np.int32 if kind == "INT" else np.float32
        data.attributes.new(name, kind, "POINT").data.foreach_set("value", values.astype(dtype))
    data.update()
    obj = bpy.data.objects.new(mesh.name, data)
    for key, value in scatter_tags(mesh).items():
        obj[key] = value
    target.objects.link(obj)
    return obj


def scatter_tags(mesh: ScatterMesh) -> dict[str, str]:
    """The tags a scatter object carries (as the plan's `scatter_objects` give them)."""
    return {"stb_role": "scatter", "stb_kind": mesh.kind, "stb_texture": mesh.texture}


def kind_models(plan: BuildPlan, kind: str) -> bpy.types.Collection:
    """The collection of `kind`'s models (one object per variant, in name order), made once."""
    assert plan.scatter is not None  # why: only called for the plan's scatter meshes
    parent = collection(MODELS_COLLECTION)
    found = bpy.data.collections.get(f"{MODELS_COLLECTION} {kind}")
    if found is not None:
        return found
    models = bpy.data.collections.new(f"{MODELS_COLLECTION} {kind}")
    parent.children.link(models)
    role = _texture_of(plan.scatter, kind)
    for variant, shape in enumerate(plan.scatter.shapes(kind)):
        obj = model_object(MODEL_FORMAT.format(kind, variant), shape, models)
        obj.data.materials.append(material_for(plan, role))
    return models


def model_object(name: str, shape: Shape, target: bpy.types.Collection) -> bpy.types.Object:
    """A model of the scatter: `shape` in Blender's frame, its own normals kept, out of sight."""
    data = MeshData(name, to_blender(shape.positions), shape.triangles, shape.uvs)
    obj = mesh_object(data, target)
    if shape.normals is None:
        obj.data.shade_flat()
    else:
        obj.data.shade_smooth()
        # why: free normals on the points turn with each instance and read back exactly.
        normals = to_blender(shape.normals).astype(np.float32).ravel()
        obj.data.attributes.new(CUSTOM_NORMAL, "FLOAT_VECTOR", "POINT").data.foreach_set(
            "vector", normals
        )
    obj.location = (0.0, 0.0, MODELS_DEPTH_M)
    obj.hide_render = True
    return obj


def _texture_of(scatter: ScatterBuild, kind: str) -> str:
    """The pack texture role `kind`'s meshes draw with."""
    return next(mesh.texture for mesh in scatter.meshes if mesh.kind == kind)


def missing(plan: BuildPlan) -> list[str]:
    """Scatter objects of the plan that the open file does not have."""
    return [
        f"scatter mesh {data.name} missing"
        for data in scatter_objects(plan)
        if bpy.data.objects.get(data.name) is None
    ]


def material_for(plan: BuildPlan, role: str) -> bpy.types.Material:
    """The material drawing the scatter pack's texture `role` by its look, made once."""
    name = MATERIAL_FORMAT.format(role)
    found = bpy.data.materials.get(name)
    if found is not None:
        return found
    assert plan.scatter is not None  # why: only called for the plan's scatter meshes
    look = look_of(plan.scatter.pack.looks, role)
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    nodes, links = material.node_tree.nodes, material.node_tree.links
    shader = nodes["Principled BSDF"]
    shader.inputs["Roughness"].default_value = ROUGHNESS
    # why: a card or blade drawn from both sides holds both windings, as AC culls back faces.
    material.use_backface_culling = True
    # UVs with v flipped: DDS rows run top down, Blender's v runs bottom up.
    coords = nodes.new("ShaderNodeTexCoord")
    flip = nodes.new("ShaderNodeMapping")
    flip.inputs["Location"].default_value = (0.0, 1.0, 0.0)
    flip.inputs["Scale"].default_value = (1.0, -1.0, 1.0)
    links.new(coords.outputs["UV"], flip.inputs["Vector"])
    image = image_node(material, plan, role, flip)
    links.new(image.outputs["Color"], shader.inputs["Base Color"])
    if look.alpha_ref is not None:
        links.new(image.outputs["Alpha"], shader.inputs["Alpha"])
        material.surface_render_method = "DITHERED"
    if look.normal is not None:
        uv_normal_map(material, image_node(material, plan, look.normal, flip), shader)
    return material


def image_node(
    material: bpy.types.Material, plan: BuildPlan, role: str, uv: bpy.types.Node
) -> bpy.types.Node:
    """An image node in `material` showing the scatter pack texture `role`, read at `uv`."""
    assert plan.scatter is not None  # why: only called for the plan's scatter meshes
    node = material.node_tree.nodes.new("ShaderNodeTexImage")
    node.image = packed_image(
        MATERIAL_FORMAT.format(role), plan.scatter.pack.style.textures[role].data
    )
    if role.endswith("Normal"):
        node.image.colorspace_settings.name = "Non-Color"
    material.node_tree.links.new(uv.outputs["Vector"], node.inputs["Vector"])
    return node


def packed_image(name: str, dds: bytes) -> bpy.types.Image:
    """A Blender image from DDS bytes, packed into the file (found by name if made before)."""
    found = bpy.data.images.get(name)
    if found is not None:
        return found
    # why: Blender loads images only from a path; the temporary file goes once packed.
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / f"{name}.dds"
        path.write_bytes(dds)
        image = bpy.data.images.load(str(path))
        image.pack()
    image.name = name
    return image
