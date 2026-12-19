"""The build's bake step: every bake of the scene, and what each hands the kn5 (FR-33).

Three bakes, each a no-op when the scene has nothing for it:

- the road: AO into its atlas, then its material's graph to the road shader's slots;
- the terrain: its material's graph (macro, layer weights, relief shade) to the
  multilayer shader's slots, which replace the painted mask and macro in the plan;
- high to low: every low object tagged with the high objects it stands for
  (`tag_low`) gets their surface as a tangent-space normal map, handed to the
  `txNormal` of the low object's kn5 material when the models are composed.

Every bake keeps the scene's full resolution (`scene_side`): the chosen preset's
`bakeSidePx` and the loader's largest side are applied only when the kn5's textures are
written (`ac_slots`), so a cheaper preset ships smaller textures from the same scene.
`values` is the build's shared results (`steps.BuildState.values`).
"""

from __future__ import annotations

import json
from dataclasses import replace
from typing import Any

import bpy
import numpy as np

from stb_plus.bake import ac_side, capped_side, max_side, scene_side
from stb_plus.blender.bake import AO_SAMPLES, ATLAS_UV, bake_ao
from stb_plus.blender.bake_normals import bake_high_to_low
from stb_plus.blender.bake_scene import baking
from stb_plus.blender.bake_slots import BakeTarget, bake_slots
from stb_plus.blender.bake_terrain import bake_terrain
from stb_plus.blender.materials import ROAD_SHADER
from stb_plus.blender.objects import UV_LAYER
from stb_plus.blender.pipeline import HIDDEN_IN_BAKE
from stb_plus.blender.terrain import HORIZON_ROLE
from stb_plus.build import ATLAS_PX
from stb_plus.terrain import TERRAIN_SHADER, baked_textures

HIGH_TAG = "stb_bake_high"
"""Custom property of a low object: the names of its high objects, a JSON list."""
REACH_TAG = "stb_bake_reach_m"
"""Custom property of a low object: how far from its surface detail is looked for, metres."""
SIDE_TAG = "stb_bake_px"
"""Custom property of a low object: the side of its normal map, texels."""
MATERIAL_TAG = "stb_material"
"""Custom property naming an object's kn5 material."""
RELIEF_AS_SHADE, RELIEF_NONE = "shade in txDiffuse", "none"
"""What the report says of the terrain's lost relief: how it reaches the kn5, or that
the terrain has none (it was not eroded)."""
HIGH_MISSING = "a high object is missing"
MATERIAL_TAKEN = "no kn5 material of its own to carry the map"
"""Why a tagged low object was not baked, in the report."""


def tag_low(low: bpy.types.Object, high: list[bpy.types.Object], reach_m: float, side: int) -> None:
    """Marks `low` as the shipped stand-in of the `high` objects, for the bake step."""
    low[HIGH_TAG] = json.dumps([obj.name for obj in high])
    low[REACH_TAG] = reach_m
    low[SIDE_TAG] = side


def bake_limit(values: dict[str, Any]) -> int | None:
    """The largest side the plan's preset lets a bake have, texels (None: only the loader's)."""
    preset = values["plan"].preset
    return None if preset is None else preset.bake_px


def bake_road(values: dict[str, Any]) -> None:
    """Bakes AO into the road atlas, then the road material's graph to the kn5's slots.

    The physics road and kerbs are out of the way for the AO. The slots are baked at
    the wear maps' side (the AO's for an unworn road) and kept there in the scene; the
    kn5 writer shrinks them by area to the preset's cap (`ac_slots`), so painted lines
    survive a cheaper preset.
    """
    look = values["look"]
    hidden = [o for o in values["physics"] if o.get("stb_surface") in HIDDEN_IN_BAKE]
    with baking(AO_SAMPLES):
        ao = bake_ao(values["road"], hidden)
    side = ATLAS_PX if look.wear is None else look.wear.colour.shape[0]
    # why: baked straight at a smaller preset side, lines thinner than a texel are lost.
    baked = bake_slots(BakeTarget(values["road"], ATLAS_UV, side), ROAD_SHADER)
    values["look"] = replace(look, ao=ao, baked=baked, texture_px=bake_limit(values))
    values["bake"]["road"] = {
        "shader": ROAD_SHADER,
        "side": ac_side(side, bake_limit(values)),
        "sceneSide": baked["txDiffuse"].shape[0],
    }


def bake_terrain_part(values: dict[str, Any]) -> None:
    """Bakes the terrain's material to its slots and puts them in the plan's paint.

    Nothing without terrain objects in the scene (no terrain, or its step left out).
    """
    plan = values["plan"]
    objects = [o for o in values.get("terrain", []) if o.get("stb_role") != HORIZON_ROLE]
    if plan.terrain is None or not objects:
        return
    # Step 1: the material's graph, baked at the mask and macro's full side.
    part = plan.terrain
    paint = part.paint
    side = scene_side(part.paint_px)
    baked = bake_terrain(objects, paint.material.samplers, side)
    # Step 2: the baked mask and macro take the painted ones' place in the kn5's textures,
    # reduced to the preset's cap.
    relief = paint.relief is not None
    paint = replace(paint, textures=baked_textures(paint.textures, baked, bake_limit(values)))
    values["plan"] = replace(plan, terrain=replace(part, paint=paint))
    values["bake"]["terrain"] = {
        "shader": TERRAIN_SHADER,
        "side": ac_side(baked["txDiffuse"].shape[0], bake_limit(values)),
        "sceneSide": baked["txDiffuse"].shape[0],
        "reliefPx": part.relief_px if relief else None,
        "relief": RELIEF_AS_SHADE if relief else RELIEF_NONE,
    }


def bake_tagged() -> tuple[dict[str, np.ndarray], list[dict[str, Any]]]:
    """Bakes every tagged low object's normal map; the maps by kn5 material, and a report.

    Each map's side is its tag's, at the scene's full resolution. A low object whose
    high objects are gone, or whose kn5 material already has a map from another object,
    is reported with its `problem` and not baked.
    """
    maps: dict[str, np.ndarray] = {}
    report = []
    for low in [o for o in bpy.data.objects if HIGH_TAG in o]:
        material = str(low.get(MATERIAL_TAG, ""))
        entry: dict[str, Any] = {"object": low.name, "material": material}
        high = [bpy.data.objects.get(name) for name in json.loads(low[HIGH_TAG])]
        if not high or any(obj is None for obj in high):
            entry["problem"] = HIGH_MISSING
        elif not material or material in maps:
            entry["problem"] = MATERIAL_TAKEN
        else:
            # why: one map per kn5 material; LODs drawn with it share this object's map.
            target = BakeTarget([low], UV_LAYER, scene_side(int(low[SIDE_TAG])))
            baked = bake_high_to_low(high, target, float(low[REACH_TAG]))
            maps[material] = baked.normal
            entry |= {"side": baked.normal.shape[0], "coverage": round(baked.coverage, 4)}
        report.append(entry)
    return maps, report


def bake_all(values: dict[str, Any]) -> None:
    """Runs the road, terrain and high-to-low bakes; their report goes in `values["bake"]`."""
    limit = bake_limit(values)
    values["bake"] = {"limitPx": capped_side(max_side(), limit)}
    bake_road(values)
    bake_terrain_part(values)
    values["normals"], values["bake"]["normals"] = bake_tagged()
