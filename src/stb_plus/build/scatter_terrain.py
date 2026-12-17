"""Scatter on the terrain: once a build has terrain, the scatter is placed again on it.

`prepare` places the scatter on the editor's ground alone, since the terrain is an
option added afterwards (`prepare_terrain`). With terrain, the scatter is placed once
more with the terrain mesh as further ground and the terrain's land cover (the
ingest artefact's WorldCover classes, or "no data" without one) weighting each kind's
density by class, as the scatter pack's `classWeights` say.
"""

from __future__ import annotations

from dataclasses import replace

from stb_plus.build.physics import physics_meshes
from stb_plus.build.plan import BuildPlan
from stb_plus.build.scatter_site import GroundExtras, track_scatter
from stb_plus.core import TrackPackage, triangles_of
from stb_plus.terrain import TerrainBuild


def terrain_extras(terrain: TerrainBuild) -> GroundExtras:
    """The terrain mesh as extra scatter ground, with its land cover."""
    triangles = triangles_of(terrain.positions, terrain.triangles.reshape(-1))
    return GroundExtras(triangles, terrain.land_cover.classes_at)


def with_terrain_scatter(plan: BuildPlan, package: TrackPackage) -> BuildPlan:
    """`plan` with its scatter placed again on the terrain too; unchanged without terrain."""
    if plan.terrain is None:
        return plan
    edges = plan.edges.meshes if plan.edges else None
    extras = terrain_extras(plan.terrain.build)
    scatter = track_scatter(plan.grid, physics_meshes(package), edges, extras)
    return replace(plan, scatter=scatter)
