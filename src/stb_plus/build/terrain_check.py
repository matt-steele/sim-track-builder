"""Checks on the terrain in the written package, read back from disk (FR-22).

Each tests a consequence: the terrain and horizon groups are there, drawn with
stock shaders whose textures are all embedded and decode, and so is the editor's
ground (whose material the terrain stage restyles); every vertex on the
editor's ground border has a terrain vertex at the same place (no crack at the
seam); no terrain triangle lies over the editor's ground (no two surfaces
fighting); and every vertex on the terrain's outer edge is a horizon vertex.
"""

from __future__ import annotations

import numpy as np

from stb_plus.build.kn5_terrain import HORIZON_GROUP, TERRAIN_GROUP
from stb_plus.build.physics import physics_meshes
from stb_plus.build.road_look import STOCK_SHADERS
from stb_plus.build.terrain_plan import EDITOR_GROUND_SURFACE, TerrainPart, ground_meshes
from stb_plus.core import FormatError, Kn5, Node, TrackPackage, check_dds
from stb_plus.terrain import ground_border

SEAM_PROBLEMS = ("terrain seam", "horizon seam", "terrain overlap")
"""Starts of the problems that mean the terrain does not meet its neighbours."""
SEAM_DECIMALS = 3
"""Seam vertices must match to the millimetre."""


def terrain_problems(after: TrackPackage, expected: bool) -> list[str]:
    """Problems with the terrain and horizon in `after`; `expected`: the build made them."""
    terrain, problems = group_meshes(after, TERRAIN_GROUP, expected)
    horizon, more = group_meshes(after, HORIZON_GROUP, expected)
    problems += more
    if terrain is None or horizon is None:
        return problems
    problems += terrain_material_problems(*terrain) + terrain_material_problems(*horizon)
    problems += ground_material_problems(after)
    return problems + seam_problems(after, terrain[1]) + edge_problems(terrain[1], horizon[1])


def ground_material_problems(after: TrackPackage) -> list[str]:
    """Problems with the material the editor's ground (its GRASS meshes) draws with."""
    problems = []
    kn5s = {model.file: model.kn5 for model in after.models}
    by_model: dict[str, list[Node]] = {}
    for mesh in ground_meshes(physics_meshes(after)):
        if mesh.surface != EDITOR_GROUND_SURFACE:
            continue
        by_model.setdefault(mesh.model, []).append(mesh.node)
    for file, nodes in by_model.items():
        problems += terrain_material_problems(kn5s[file], nodes)
    return problems


def group_meshes(
    after: TrackPackage, name: str, expected: bool
) -> tuple[tuple[Kn5, list[Node]] | None, list[str]]:
    """((kn5, mesh nodes) of the one root group `name`, or None; problems finding it)."""
    found = [
        (model.kn5, group)
        for model in after.models
        for group in model.kn5.root.children
        if group.name == name
    ]
    if not expected:
        return None, [f"unexpected {name} group"] if found else []
    if len(found) != 1:
        return None, [f"{len(found)} {name} groups in the output, expected 1"]
    kn5, group = found[0]
    meshes = [node for node in group.children if node.mesh is not None]
    if not meshes:
        return None, [f"{name} has no meshes"]
    return (kn5, meshes), []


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
                check_dds(textures[name])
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
    # Step 3: no terrain triangle has its centre over the ground (inside its outline; a
    # concave ground's bays lie inside its hull but are the terrain's to fill).
    centres = np.vstack(
        [m.mesh.positions[m.mesh.indices.reshape(-1, 3)].mean(axis=1) for m in meshes if m.mesh]
    )
    over = int(np.sum(inside_loop(border[:, [0, 2]], centres[:, [0, 2]])))
    if over:
        problems.append(f"terrain overlap: {over} triangles lie over the editor's ground")
    return problems


def inside_loop(loop: np.ndarray, points: np.ndarray) -> np.ndarray:
    """Whether each (x, z) point lies inside the closed loop of (x, z) vertices (even-odd)."""
    inside = np.zeros(len(points), dtype=bool)
    x, z = points[:, 0], points[:, 1]
    for a, b in zip(loop, np.roll(loop, -1, axis=0), strict=True):
        if a[1] == b[1]:
            continue  # why: a horizontal edge never crosses a horizontal ray
        crosses = (a[1] > z) != (b[1] > z)
        at = a[0] + (z - a[1]) * (b[0] - a[0]) / (b[1] - a[1])
        inside ^= crosses & (x < at)
    return inside


def edge_problems(terrain: list[Node], horizon: list[Node]) -> list[str]:
    """Vertices on the terrain's outer edge with no horizon vertex on them (a crack)."""
    edge = ground_border(
        [
            (m.mesh.positions.astype(np.float64), m.mesh.indices.reshape(-1, 3))
            for m in terrain
            if m.mesh
        ]
    )
    points = np.vstack([m.mesh.positions for m in horizon if m.mesh is not None])
    band = {tuple(p) for p in np.round(points.astype(np.float64), SEAM_DECIMALS)}
    cracks = sum(tuple(p) not in band for p in np.round(edge, SEAM_DECIMALS))
    return (
        [f"horizon seam: {cracks} terrain edge vertices have no horizon vertex"] if cracks else []
    )


def terrain_report(part: TerrainPart | None, problems: list[str]) -> dict[str, object]:
    """The build report's terrain line: what was built, from what, and whether it fits.

    `problems` are the export's; the seam passes when none is about the seams.
    """
    if part is None:
        return {"built": False}
    build, horizon = part.build, part.horizon
    return {
        "built": True,
        "vertices": len(build.positions),
        "triangles": len(build.triangles),
        "rings": build.rings,
        "horizonTriangles": len(horizon.build.triangles) if horizon is not None else 0,
        "realData": build.land_cover.classes is not None,
        "heightSources": dict(zip(("near", "far"), build.height_sources, strict=True)),
        "erosion": build.work.summary() if build.work is not None else None,
        "seamPassed": not any(p.startswith(SEAM_PROBLEMS) for p in problems),
    }
