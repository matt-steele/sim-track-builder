"""Checks on the terrain in the written package, read back from disk (FR-22).

Each tests a consequence: the terrain group is there, drawn with a stock shader
whose textures are all embedded and decode; every vertex on the editor's ground
border has a terrain vertex at the same place (no crack at the seam); and no
terrain triangle lies over the editor's ground (no two surfaces fighting).
"""

from __future__ import annotations

import numpy as np

from stb_plus.build.kn5_terrain import TERRAIN_GROUP
from stb_plus.build.physics import physics_meshes
from stb_plus.build.road_look import STOCK_SHADERS
from stb_plus.build.terrain_plan import ground_meshes
from stb_plus.core import FormatError, Kn5, Node, TrackPackage, decode_dds
from stb_plus.terrain import convex_hull, ground_border, outside_distance

SEAM_DECIMALS = 3
"""Seam vertices must match to the millimetre."""
OVERLAP_M = 1e-3
"""A terrain triangle whose centre is less than this outside the ground's hull overlaps it."""


def terrain_problems(after: TrackPackage, expected: bool) -> list[str]:
    """Problems with the terrain in `after`; `expected` says whether the build made one."""
    found = [
        (model.kn5, group)
        for model in after.models
        for group in model.kn5.root.children
        if group.name == TERRAIN_GROUP
    ]
    if not expected:
        return [f"unexpected {TERRAIN_GROUP} group"] if found else []
    if len(found) != 1:
        return [f"{len(found)} {TERRAIN_GROUP} groups in the output, expected 1"]
    kn5, group = found[0]
    meshes = [node for node in group.children if node.mesh is not None]
    if not meshes:
        return [f"{TERRAIN_GROUP} has no meshes"]
    return terrain_material_problems(kn5, meshes) + seam_problems(after, meshes)


def terrain_material_problems(kn5: Kn5, meshes: list[Node]) -> list[str]:
    """Terrain materials that are not stock, or name a texture missing or unreadable."""
    textures = {t.name: t.data for t in kn5.textures}
    problems = []
    for material_id in sorted({m.mesh.material_id for m in meshes if m.mesh is not None}):
        material = kn5.materials[material_id]
        if material.shader not in STOCK_SHADERS:
            problems.append(f"terrain material {material.name} uses {material.shader}, not stock")
        for sampler, name in material.samplers.items():
            try:
                decode_dds(textures[name])
            except KeyError:
                problems.append(f"terrain material {material.name}: {sampler} {name} missing")
            except FormatError as error:
                problems.append(f"terrain material {material.name}: {name} unreadable ({error})")
    return problems


def seam_problems(after: TrackPackage, meshes: list[Node]) -> list[str]:
    """Border vertices with no terrain vertex on them, and terrain over the ground.

    The terrain group sits under an identity dummy at the root, so local is world.
    """
    # Step 1: the editor's ground border, from the written physics meshes.
    ground = ground_meshes(physics_meshes(after))
    border = ground_border(
        [(m.world_positions(), m.node.mesh.indices.reshape(-1, 3)) for m in ground if m.node.mesh]
    )
    # Step 2: every border vertex is a terrain vertex.
    points = np.vstack([m.mesh.positions for m in meshes if m.mesh is not None])
    terrain = {tuple(p) for p in np.round(points.astype(np.float64), SEAM_DECIMALS)}
    cracks = sum(tuple(p) not in terrain for p in np.round(border, SEAM_DECIMALS))
    problems = [f"terrain seam: {cracks} border vertices have no terrain vertex"] if cracks else []
    # Step 3: no terrain triangle has its centre over the ground's hull.
    hull = convex_hull(np.c_[border[:, 0], -border[:, 2]])
    centres = np.vstack(
        [m.mesh.positions[m.mesh.indices.reshape(-1, 3)].mean(axis=1) for m in meshes if m.mesh]
    )
    over = int(np.sum(outside_distance(hull, centres[:, 0], centres[:, 2]) < OVERLAP_M))
    if over:
        problems.append(f"terrain overlap: {over} triangles lie over the editor's ground")
    return problems
