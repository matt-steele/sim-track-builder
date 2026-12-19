"""Everything the Blender layer needs, prepared without Blender.

`prepare` reads the document and the package, conforms the road and returns plain
arrays in Blender space: one object per road chunk, every physics mesh as it is,
and the visual-only meshes. The Blender layer only turns these into objects, so all
the logic here is unit tested outside Blender.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import TYPE_CHECKING, Any

import numpy as np

from stb_plus.build.axes import to_blender
from stb_plus.build.conform import DEFAULT_TOLERANCE_M, ConformReport, conform
from stb_plus.build.dressing import track_dressing
from stb_plus.build.edges import EdgeBuild, build_edges
from stb_plus.build.editor_trees import TREES_PREFIX, replaces_editor_trees
from stb_plus.build.kerb_composite import with_editor_kerbs
from stb_plus.build.kn5_marks import MarksSplit, marks_split
from stb_plus.build.kn5_road import chunk_node_name
from stb_plus.build.kn5_runoff import runoff_areas
from stb_plus.build.line_frames import LineFrames
from stb_plus.build.markings import Markings, road_markings
from stb_plus.build.physics import (
    PhysicsMesh,
    physics_manifest,
    physics_meshes,
    require_origin,
)
from stb_plus.build.road import RoadGrid, chunk_rows, grid_faces, road_grid
from stb_plus.build.road_cover import grid_cover, road_surfaces, with_lanes
from stb_plus.build.road_look import RoadLook
from stb_plus.build.wear_loads import LoadField, racing_loads
from stb_plus.core import BUILTIN_SURFACES, TrackPackage, classify_mesh
from stb_plus.presets import Preset
from stb_plus.props import PropsBuild
from stb_plus.runoff import (
    RunoffBuild,
    build_runoff,
    service_surface,
    track_edges,
)
from stb_plus.scatter import ScatterBuild, placed
from stb_plus.service import ServiceBuild

if TYPE_CHECKING:
    from stb_plus.build.terrain_plan import TerrainPart

ROAD_NAME_FORMAT = "road_{:03d}"
"""Object name of each road chunk."""
KN5_NAME_TAG = "stb_kn5_name"
"""Tag naming the kn5 node a scene mesh draws, when its object has another name."""


UV_COLUMNS = slice(6, 8)
"""Columns of a kn5 vertex holding its UV."""


@dataclass(frozen=True)
class MeshData:
    """One mesh to create: name, Blender-space vertices, faces, optional UVs and tags."""

    name: str
    vertices: np.ndarray = field(repr=False)
    faces: np.ndarray = field(repr=False)
    uvs: np.ndarray | None = field(default=None, repr=False)
    tags: dict[str, str] = field(default_factory=dict)


@dataclass(frozen=True)
class BuildPlan:
    """The road chunks, physics meshes and visual meshes, plus the checks' inputs.

    `grid` is the conformed road in the kn5 frame, which the kn5 export writes from.
    `look` is what the road is drawn with; None means the default pack, unbaked.
    `edges` holds the kerbs and barriers (kn5 frame) and the physics they cover.
    `scatter` holds the merged rocks, shrubs and grass (kn5 frame) and their pack.
    `props` holds the placed trackside props, merged per group, chunk and material.
    `preset` gives the LOD distances and budgets; None means the config's default.
    `terrain` is the ground beyond the editor's (`terrain_plan`); None builds none.
    `runoff` holds the run-off copies (kn5 frame), their looks and the physics they cover.
    `markings` are the road's painted lines; `marks` the editor's MARKS meshes they
    replace (hidden) and those meshes' off-road parts (kept). `service` holds the
    service roads, which `runoff` draws as one more surface. `loads` are the editor's
    measured g-loads along the racing line (None: the wear estimates them). `frames` are the
    racing line's frames on the finished road (None until the build step lays them).
    `decals` is the flat ground dressing near the road (`stb_plus.decals`): a scatter build of
    decal meshes only, sharing the scatter's pack and site; None when there is none.
    """

    road: list[MeshData]
    physics: list[MeshData]
    visual: list[MeshData]
    manifest: dict[str, str]
    conform: ConformReport
    grid: RoadGrid
    look: RoadLook | None = None
    edges: EdgeBuild | None = None
    scatter: ScatterBuild | None = None
    props: PropsBuild | None = None
    preset: Preset | None = None
    terrain: TerrainPart | None = None
    runoff: RunoffBuild | None = None
    markings: Markings | None = None
    marks: MarksSplit | None = None
    loads: LoadField | None = None
    frames: LineFrames | None = None
    service: ServiceBuild | None = None
    decals: ScatterBuild | None = None


def prepare(
    document: dict[str, Any], package: TrackPackage, *, place_scatter: bool = True
) -> BuildPlan:
    """The build plan for `document` and its AC `package`.

    Without `place_scatter` the scatter's pack is chosen but nothing is placed, for a
    build that places it once on its final ground (`planned`, after the terrain).
    """
    # Step 1: physics meshes, their hashes and the surface the road is laid on.
    meshes = physics_meshes(package)
    tolerance = float(document.get("physics", {}).get("heightToleranceM", DEFAULT_TOLERANCE_M))
    # why: the lap road is laid on the lap's own physics first (`road_cover`), so a pit
    # lane or kerb rib 2 cm above it never pulls its edge up into a step.
    design = road_grid(document)
    road_physics, other_physics = road_surfaces(meshes, grid_cover(design))
    grid, report = conform(design, road_physics, tolerance, other_physics)
    # Step 2: the road, cut into chunks that share their seam rows.
    _, columns = grid.shape
    road = []
    for index, chunk in enumerate(chunk_rows(grid.s, grid.closed)):
        faces = grid_faces(len(chunk), columns, wrap=False)
        road.append(
            MeshData(
                ROAD_NAME_FORMAT.format(index),
                to_blender(grid.positions[chunk].reshape(-1, 3)),
                faces,
                grid.uvs[chunk].reshape(-1, 2),
                {"stb_role": "road", "stb_chunk": str(index), KN5_NAME_TAG: chunk_node_name(index)},
            )
        )
    # Step 3: physics meshes exactly as read, tagged with their record hash.
    physics = physics_data(package, meshes)
    marks = marks_split(package, grid)
    visual = painted_visuals(visual_meshes(package), marks)
    edges = with_editor_kerbs(build_edges(document, grid, meshes, tolerance), package)
    manifest = physics_manifest(meshes)
    edge_field = track_edges(grid.positions, grid.s)
    runoff = with_lanes(build_runoff(runoff_areas(meshes), edge_field), meshes, grid, edge_field)
    props, scatter, service = track_dressing(document, grid, meshes, edges)
    markings = road_markings(document, grid)
    if place_scatter:
        scatter = placed(scatter)
    return BuildPlan(
        road, physics, visual, manifest, report, grid, edges=edges, scatter=scatter,
        runoff=with_service(runoff, service), props=props, markings=markings, marks=marks,
        service=service, loads=racing_loads(document),
    )  # fmt: skip


def with_service(runoff: RunoffBuild, service: ServiceBuild) -> RunoffBuild:
    """`runoff` with the service roads as its last surface; unchanged without roads."""
    surface = service_surface(list(service.roads), service.centre)
    if surface is None:
        return runoff
    return RunoffBuild((*runoff.surfaces, surface))


def painted_visuals(visual: list[MeshData], marks: MarksSplit) -> list[MeshData]:
    """`visual` without the MARKS meshes the road paints over, plus their kept parts."""
    hidden = set(marks.hidden)
    kept = [
        MeshData(
            k.node.name,
            to_blender(k.node.mesh.positions.astype(np.float64)),
            k.node.mesh.indices.reshape(-1, 3).astype(np.int64),
            tags={"stb_role": "visual"},
        )
        for k in marks.kept
        if k.node.mesh is not None
    ]
    return [v for v in visual if v.name not in hidden] + kept


def scatter_objects(plan: BuildPlan) -> list[MeshData]:
    """The plan's merged scatter meshes as meshes to create, in Blender space."""
    if plan.scatter is None:
        return []
    return [
        MeshData(
            mesh.name,
            to_blender(mesh.positions),
            mesh.triangles,
            mesh.uvs,
            {"stb_role": "scatter", "stb_kind": mesh.kind, "stb_texture": mesh.texture},
        )
        for mesh in plan.scatter.meshes
    ]


def props_objects(plan: BuildPlan) -> list[MeshData]:
    """The plan's merged props meshes as meshes to create, in Blender space."""
    if plan.props is None:
        return []
    return [
        MeshData(
            mesh.name,
            to_blender(mesh.positions),
            mesh.triangles,
            mesh.uvs,
            {"stb_role": "props", "stb_group": mesh.group, "stb_material": mesh.material},
        )
        for mesh in plan.props.meshes
    ]


def visual_meshes(package: TrackPackage) -> list[MeshData]:
    """The package's visual-only meshes (trees, paint), not markers or physics."""
    keys = tuple(s.values["KEY"] for s in package.surfaces if "KEY" in s.values)
    keys += BUILTIN_SURFACES
    found = []
    for model in package.models:
        require_origin(model)
        for node, world in model.kn5.root.walk():
            if node.mesh is None or classify_mesh(node.name, keys).role != "visual":
                continue
            local = node.mesh.positions.astype(np.float64)
            points = (np.c_[local, np.ones(len(local))] @ world)[:, :3]
            faces = node.mesh.indices.reshape(-1, 3).astype(np.int64)
            found.append(
                MeshData(node.name, to_blender(points), faces, tags={"stb_role": "visual"})
            )
    return found


def shown_visuals(plan: BuildPlan) -> list[MeshData]:
    """The plan's visual meshes the .blend draws.

    Without the editor's trees when the scatter's band trees replace them (the kn5
    export hides the same meshes).
    """
    if not replaces_editor_trees(plan.scatter):
        return plan.visual
    return [v for v in plan.visual if not v.name.startswith(TREES_PREFIX)]


def physics_data(package: TrackPackage, meshes: list[PhysicsMesh]) -> list[MeshData]:
    """The physics meshes exactly as read, in Blender space, tagged with their record hash.

    Their UVs and material name ride along, so the .blend can draw the editor's
    ground as the restyled kn5 does.
    """
    kn5s = {model.file: model.kn5 for model in package.models}
    return [
        MeshData(
            m.node.name,
            to_blender(m.world_positions()),
            m.node.mesh.indices.reshape(-1, 3).astype(np.int64),
            m.node.mesh.vertices[:, UV_COLUMNS].astype(np.float64),
            tags={
                "stb_role": "physics",
                "stb_surface": m.surface,
                "stb_sha256": m.passthrough_sha256,
                "stb_material": kn5s[m.model].materials[m.node.mesh.material_id].name,
            },
        )
        for m in meshes
        if m.node.mesh is not None
    ]


def decals_objects(plan: BuildPlan) -> list[MeshData]:
    """The plan's merged decal meshes as meshes to create, in Blender space."""
    if plan.decals is None:
        return []
    return [
        MeshData(
            mesh.name,
            to_blender(mesh.positions),
            mesh.triangles,
            mesh.uvs,
            {"stb_role": "decals", "stb_kind": mesh.kind, "stb_texture": mesh.texture},
        )
        for mesh in plan.decals.meshes
    ]
