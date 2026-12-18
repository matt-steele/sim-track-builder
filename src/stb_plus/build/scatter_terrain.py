"""Scatter on the terrain: once a build has terrain, the scatter stands on it too.

`prepare` chooses the scatter on the editor's ground alone, since the terrain is an
option added afterwards (`prepare_terrain`). With terrain, the scatter's site gains
the terrain mesh as further ground and the terrain's land cover (the
ingest artefact's WorldCover classes, or "no data" without one) weighting each kind's
density by class, as the scatter pack's `classWeights` say. The pack is picked
again with that land cover, so an untagged track's region follows its
ground. Like the editor-ground site (`track_dressing`), it keeps clear of the placed props'
footprints and off the service roads.

The ground is painted with the same region's terrain pack, so a desert scatter
never stands on green ground (`terrain_and_scatter`), and its shoulders are worn
bare along the service roads (`service_verges`).
"""

from __future__ import annotations

from dataclasses import replace

import numpy as np

from stb_plus.build.barriers import keepout_points
from stb_plus.build.dressing import with_keepout
from stb_plus.build.physics import physics_meshes
from stb_plus.build.plan import BuildPlan
from stb_plus.build.scatter_site import GroundExtras, scatter_site
from stb_plus.build.terrain_plan import painted_part, prepare_terrain
from stb_plus.core import TrackPackage, triangles_of
from stb_plus.scatter import regional_scatter
from stb_plus.terrain import (
    TerrainBuild,
    TerrainOptions,
    TerrainSources,
    Verges,
)


def terrain_extras(terrain: TerrainBuild) -> GroundExtras:
    """The terrain mesh as extra scatter ground, with its land cover and landforms.

    The landforms are the working grid's masks (washes, crests, hollows, steeps), so
    an eroded terrain thins and thickens the rules that weight them; none without it.
    """
    triangles = triangles_of(terrain.positions, terrain.triangles.reshape(-1))
    masks = terrain.masks
    return GroundExtras(
        triangles, terrain.land_cover.classes_at, masks.all_at if masks is not None else None
    )


def with_terrain_scatter(plan: BuildPlan, package: TrackPackage) -> BuildPlan:
    """`plan` with its scatter on the terrain too; unchanged without terrain.

    A scatter not placed yet (`planned`, which places once at the end) gets the new
    site and pack without being placed; a placed one is placed again on them.
    """
    if plan.terrain is None:
        return plan
    # Step 1: the site with the terrain as further ground and its land cover.
    edges = keepout_points(plan.edges.barrier_plan) if plan.edges else None
    extras = terrain_extras(plan.terrain.build)
    site = scatter_site(plan.grid, physics_meshes(package), extras, edges)
    if plan.service is not None:
        site = with_keepout(site, plan.service.triangles)
    # Step 2: the props' footprints join the walls, so nothing grows through a prop.
    if plan.props is not None:
        site = replace(site, walls=np.concatenate([site.walls, plan.props.placement.occupied]))
    # Step 3: the tree bands carry over; the region is picked again (tags still first,
    # then the terrain's land cover).
    # A scatter not placed yet stays so (the build places it once, at the end).
    choice = plan.scatter.choice if plan.scatter is not None else None
    deferred = plan.scatter is not None and not plan.scatter.placed
    if plan.scatter is not None:
        carried = plan.scatter.site
        site = replace(site, in_band=carried.in_band, band_mix=carried.band_mix)
    tags = choice.tags if choice else ()
    return replace(plan, scatter=regional_scatter(tags, site, deferred=deferred))


def service_verges(plan: BuildPlan) -> Verges | None:
    """The plan's service roads as the ground's worn shoulders; None without roads."""
    if plan.service is None or not plan.service.lines:
        return None
    return Verges(plan.service.centre.points, plan.service.half_widths)


def terrain_and_scatter(
    plan: BuildPlan,
    package: TrackPackage,
    sources: TerrainSources,
    options: TerrainOptions | None = None,
) -> BuildPlan:
    """`plan` with the terrain from `sources`, the scatter placed on it, both of one region.

    `options` shape the terrain (None: the defaults).

    The terrain is painted for the region the first scatter placement chose (the
    track's tags, else the default); if the second placement, which also reads the
    terrain's land cover, settles on another region, the ground is painted again.
    """
    first = scatter_region(plan)
    sources = replace(sources, verges=service_verges(plan))
    part = prepare_terrain(package, sources, options, first)
    plan = with_terrain_scatter(replace(plan, terrain=part), package)
    final = scatter_region(plan)
    if final == first:
        return plan
    return replace(plan, terrain=painted_part(package, part, sources, final))


def scatter_region(plan: BuildPlan) -> str | None:
    """The region of the plan's scatter pack; None without scatter or a choice."""
    choice = plan.scatter.choice if plan.scatter is not None else None
    return choice.region if choice is not None else None
