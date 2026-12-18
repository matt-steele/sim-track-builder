"""Baking high-resolution geometry down to a normal map on its low-poly mesh (FR-33).

A general stage: any detailed mesh (a sculpt, a scan, a displaced or subdivided
surface) is shot onto the low mesh that ships, and the directions its surface faces
are kept as a tangent-space normal map at the low mesh's UVs. The game then lights
the few triangles as if they had the detail. It serves every stock shader with a
normal slot (`txNormal`).

The map is red along +u, green along +v, blue out of the surface, like the road's
and terrain's maps, with its first row at v = 0 (the kn5's top row).
"""

from __future__ import annotations

from dataclasses import dataclass

import bpy
import numpy as np

from stb_plus.bake import FLAT_NORMAL, capped_side
from stb_plus.blender.bake_scene import bake_materials, baking, select_only
from stb_plus.blender.bake_slots import BakeTarget, filled_bytes, keep_pixels

NORMAL_IMAGE = "stb_bake_{}_nm"
"""Name of a low mesh's baked normal map (packed into the .blend), by object name."""
NORMAL_SAMPLES = 4
"""Cycles samples per texel: enough to smooth a detail's edges inside one texel."""
RAY_REACH_FACTOR = 2.0
"""Ray length as a multiple of the reach: a ray starts on the cage, `reach_m` outside
the low surface, and must get as far as `reach_m` inside it."""
BAKE_NODE = "stb_bake_normal"
"""Name of the image node the bake writes through, in the low mesh's material."""


@dataclass(frozen=True)
class NormalBake:
    """A baked normal map and how much of it the detail reached.

    Attributes:
        normal: uint8 (side, side, 3).
        coverage: share of texels whose normal is not flat, 0..1.

    """

    normal: np.ndarray
    coverage: float


def bake_high_to_low(high: list[bpy.types.Object], low: BakeTarget, reach_m: float) -> NormalBake:
    """Bakes the `high` meshes' surface directions onto `low`'s one object.

    `reach_m` is how far from the low surface, out and in, the detail is looked for;
    detail further away is left out and that texel stays flat. The map's side is
    `capped_side(low.side)`. The low object needs the target's UV layer; a low object
    with no material is lent one for the bake and is handed back bare. Raises
    ValueError when there is nothing to bake from or more than one low object.
    """
    if not high or len(low.objects) != 1:
        raise ValueError("a normal bake needs high meshes and exactly one low mesh")
    obj = low.objects[0]
    image = _normal_image(obj, capped_side(low.side))
    undo = _bake_node(obj, image)
    obj.data.uv_layers.active = obj.data.uv_layers[low.uv]
    # Tangent space, rays from a cage `reach_m` off the low mesh; high selected, low active.
    try:
        with baking(NORMAL_SAMPLES):
            select_only([obj, *high], obj)
            bpy.ops.object.bake(
                type="NORMAL",
                target="IMAGE_TEXTURES",
                normal_space="TANGENT",
                use_selected_to_active=True,
                cage_extrusion=reach_m,
                max_ray_distance=RAY_REACH_FACTOR * reach_m,
            )
    finally:
        undo()
    normal = filled_bytes(image)
    keep_pixels(image, normal)
    flat = np.abs(normal.astype(np.int16) - (128, 128, 255)).max(axis=2) <= 1
    return NormalBake(normal, float(1.0 - flat.mean()))


def _normal_image(obj: bpy.types.Object, side: int) -> bpy.types.Image:
    """A fresh square data image for `obj`'s normal map."""
    name = NORMAL_IMAGE.format(obj.name)
    old = bpy.data.images.get(name)
    if old is not None:
        bpy.data.images.remove(old)
    image = bpy.data.images.new(name, side, side, alpha=False)
    # why: the bake does not clear, so a texel no ray reaches (or outside the UV
    # islands) keeps this flat normal; filling from neighbours would smear detail.
    image.generated_color = (*FLAT_NORMAL, 1.0)
    image.colorspace_settings.name = "Non-Color"
    return image


def _bake_node(obj: bpy.types.Object, image: bpy.types.Image):
    """Makes `image` the bake's destination in `obj`'s materials; returns the undo.

    A bare object is lent a material, which the undo removes again.
    """
    lent = None
    if not obj.material_slots:
        lent = bpy.data.materials.new(f"{obj.name}_bake")
        lent.use_nodes = True
        obj.data.materials.append(lent)
    nodes = []
    for material in bake_materials([obj]):
        tree = material.node_tree
        node = tree.nodes.new("ShaderNodeTexImage")
        node.name = BAKE_NODE
        node.image = image
        tree.nodes.active = node
        nodes.append((tree, node))

    def restore() -> None:
        for tree, node in nodes:
            tree.nodes.remove(node)
        if lent is not None:
            obj.data.materials.clear()
            bpy.data.materials.remove(lent)

    return restore
