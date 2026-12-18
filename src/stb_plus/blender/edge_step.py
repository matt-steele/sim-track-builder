"""The build's kerbs and barriers step, and hiding the relief tiles once they are baked.

`edges_step` adds the barrier objects, then the kerb objects (made by the kerb node
group, `blender.kerbs`), reads the kerbs back into the plan with their fit report and
the KERB physics they cover (`stb_plus.build.with_kerbs`), so the kn5 ships the kerbs
the `.blend` holds, and adds a relief tile for each edge material in use, for the bake
step's high-to-low bake (`edge_relief`). `hide_tiles` hides those tiles afterwards: they
sit 10 km below the track and only serve the bake.
"""

from __future__ import annotations

from dataclasses import replace
from typing import Any

import bpy

from stb_plus.blender.edge_relief import TILES, add_relief_tiles
from stb_plus.blender.edges import add_edges
from stb_plus.blender.kerbs import add_kerbs, read_kerbs
from stb_plus.build import load_edge_detail, physics_meshes, with_kerbs


def edges_step(values: dict[str, Any]) -> list[bpy.types.Object]:
    """Adds the plan's barriers and kerbs, keeps the kerbs as built in the plan; the objects."""
    plan = values["plan"]
    # Step 1: the barriers as planned.
    objects = add_edges(plan)
    edges = plan.edges
    if edges is None or edges.look is None:
        return objects
    # Step 2: the kerbs from their frames by the kerb group, read back into the plan.
    if edges.kerb_plan is not None:
        objects += add_kerbs(edges.kerb_plan.frames, edges.look)
        edges = with_kerbs(edges, read_kerbs(), physics_meshes(values["package"]))
        values["plan"] = replace(plan, edges=edges)
    # Step 3: a relief tile per material the edges draw with, for the bake step.
    used = sorted({str(obj["stb_material"]) for obj in objects})
    add_relief_tiles(edges.look, used, load_edge_detail())
    return objects


def hide_tiles() -> None:
    """Hides the relief tiles in the viewport and renders (kept in the file for a rebake)."""
    tiles = bpy.data.collections.get(TILES)
    if tiles is not None:
        tiles.hide_viewport = tiles.hide_render = True
