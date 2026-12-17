"""Baking ambient occlusion into the road's colour attribute with Cycles on the CPU."""

from __future__ import annotations

import bpy

AO_ATTRIBUTE = "AO"
"""Colour attribute (per corner) that receives the baked occlusion."""
AO_SAMPLES = 32
"""Cycles samples for the bake; enough for vertex colours, which average anyway."""
AO_DISTANCE_M = 8.0
"""How far occluders count: walls, banks and terrain beside the road."""


def bake_ao(targets: list[bpy.types.Object], hidden: list[bpy.types.Object]) -> None:
    """Bakes AO into `targets`' AO colour attribute; `hidden` are left out of the bake.

    `hidden` holds geometry that coincides with the targets (the physics road), which
    would otherwise occlude them completely. Their render visibility is restored after.
    """
    # Step 1: Cycles on the CPU, AO settings, one attribute per target.
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = AO_SAMPLES
    scene.world = scene.world or bpy.data.worlds.new("stb_world")
    scene.world.light_settings.distance = AO_DISTANCE_M
    for obj in targets:
        mesh = obj.data
        if AO_ATTRIBUTE not in mesh.color_attributes:
            mesh.color_attributes.new(AO_ATTRIBUTE, "BYTE_COLOR", "CORNER")
        mesh.color_attributes.active_color = mesh.color_attributes[AO_ATTRIBUTE]
    # Step 2: hide coinciding geometry, select the targets, bake.
    was_hidden = [obj.hide_render for obj in hidden]
    for obj in hidden:
        obj.hide_render = True
    try:
        bpy.ops.object.select_all(action="DESELECT")
        for obj in targets:
            obj.select_set(True)
        bpy.context.view_layer.objects.active = targets[0]
        bpy.ops.object.bake(type="AO", target="VERTEX_COLORS")
    finally:
        for obj, state in zip(hidden, was_hidden, strict=True):
            obj.hide_render = state
