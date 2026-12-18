"""The scene state a Cycles bake needs, set for the bake and put back after it (FR-33).

A bake changes the scene's render engine, device, samples and bake settings and the
selection. The scene is the ground truth that the editable .blend is saved from, so
both bakes (`bake_slots`, `bake_normals`) run inside `baking`, which restores what
the user or an earlier stage had set. The scene's sun lamp is placed here too, from
the document's sky fields (FR-40).
"""

from __future__ import annotations

from collections.abc import Iterator
from contextlib import contextmanager

import bpy
from mathutils import Vector

from stb_plus.bake import Sun

BAKE_MARGIN_PX = 8
"""Texels each UV island is extended by, so filtering and mips stay inside the bake."""
RENDER_KEPT = ("engine",)
CYCLES_KEPT = ("device", "samples")
BAKE_KEPT = ("margin", "use_clear")
"""The render, Cycles and bake settings a bake changes, by their Blender names."""
SUN_NAME = "stb_sun"
"""Name of the sun lamp, its light and its collection."""
SUN_STRENGTH_W_M2 = 4.0
"""The lamp's strength, as the textured preview's own sun."""


@contextmanager
def baking(samples: int) -> Iterator[bpy.types.Scene]:
    """Cycles on the CPU at `samples` per texel for the block; every setting restored after.

    The selection and the active object are restored too.
    """
    scene = bpy.context.scene
    layer = bpy.context.view_layer
    render = {name: getattr(scene.render, name) for name in RENDER_KEPT}
    selected, active = list(bpy.context.selected_objects), layer.objects.active
    scene.render.engine = "CYCLES"
    # why: Cycles' own settings are read only once it is the engine.
    cycles = {name: getattr(scene.cycles, name) for name in CYCLES_KEPT}
    bake = {name: getattr(scene.render.bake, name) for name in BAKE_KEPT}
    scene.cycles.device = "CPU"
    scene.cycles.samples = samples
    scene.render.bake.margin = BAKE_MARGIN_PX
    # why: each bake has a fresh image; unreached texels must keep their alpha of 0.
    scene.render.bake.use_clear = False
    try:
        yield scene
    finally:
        for name, value in bake.items():
            setattr(scene.render.bake, name, value)
        for name, value in cycles.items():
            setattr(scene.cycles, name, value)
        for name, value in render.items():
            setattr(scene.render, name, value)
        select_only(selected, active)


@contextmanager
def as_one(objects: list[bpy.types.Object]) -> Iterator[bpy.types.Object]:
    """One object standing for all of `objects` for the block: a joined copy, removed after.

    why: Blender passes over the whole image once for every object it bakes (about
    4 s an object at 4096 texels a side), so many objects sharing an atlas are baked
    as one. A single object is handed back itself. The copy keeps the objects' places,
    materials and UV layers.
    """
    if len(objects) == 1:
        yield objects[0]
        return
    copies: list[bpy.types.Object] = []
    meshes: list[bpy.types.Mesh] = []
    try:
        for obj in objects:
            copy = obj.copy()
            copies.append(copy)
            copy.data = obj.data.copy()
            meshes.append(copy.data)
            bpy.context.scene.collection.objects.link(copy)
        select_only(copies)
        bpy.ops.object.join()
        # why: the join keeps the active copy and its mesh and removes the other objects.
        del copies[1:]
        yield copies[0]
    finally:
        # why: a failed copy or join must not leave copies behind in the saved scene.
        for copy in copies:
            bpy.data.objects.remove(copy)
        for mesh in meshes:
            bpy.data.meshes.remove(mesh)


def select_only(objects: list[bpy.types.Object], active: bpy.types.Object | None = None) -> None:
    """Selects `objects` alone; `active` (else the first of them) becomes the active one."""
    for obj in bpy.context.selected_objects:
        obj.select_set(False)
    for obj in objects:
        obj.select_set(True)
    first = objects[0] if objects else None
    bpy.context.view_layer.objects.active = active if active is not None else first


def bake_materials(objects: list[bpy.types.Object]) -> list[bpy.types.Material]:
    """Every material in the objects' slots, each once, in first-use order.

    Raises ValueError naming an object with no material or an empty slot: a bake
    would silently leave that object's texels at the image's clear colour.
    """
    found: dict[str, bpy.types.Material] = {}
    for obj in objects:
        materials = [slot.material for slot in obj.material_slots]
        if not materials or any(material is None for material in materials):
            raise ValueError(f"object {obj.name} has no material in a slot: nothing to bake from")
        for material in materials:
            found.setdefault(material.name, material)
    return list(found.values())


def add_sun(sun: Sun) -> bpy.types.Object:
    """The scene's sun lamp, shining from where `sun` stands (replacing an earlier one).

    It is kept out of the `.blend`'s renders, so a render of the saved file (the visual
    check's flat pictures) stays unlit; it shows in the viewport. The previews
    (`blender.preview`) add the same sun from the document and let it render.
    """
    old = bpy.data.objects.get(SUN_NAME)
    if old is not None:
        bpy.data.objects.remove(old)
    light = bpy.data.lights.get(SUN_NAME) or bpy.data.lights.new(SUN_NAME, "SUN")
    light.energy = SUN_STRENGTH_W_M2
    lamp = bpy.data.objects.new(SUN_NAME, light)
    # A sun lamp shines along its own -z: turn +z towards the sun.
    lamp.rotation_euler = Vector(sun.towards()).to_track_quat("Z", "Y").to_euler()
    lamp.hide_render = True
    lamp["stb_sun_source"] = sun.source
    group = bpy.data.collections.get(SUN_NAME) or bpy.data.collections.new(SUN_NAME)
    if group.name not in bpy.context.scene.collection.children:
        bpy.context.scene.collection.children.link(group)
    group.objects.link(lamp)
    return lamp
