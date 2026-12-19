"""Track dressing: the service roads, props and scatter, placed on one shared view of the track.

All three stand on the same site (ground, keep-out, road edges, walls and the built
barriers), so they probe the same surfaces. The service roads go first: they need a
continuous band of free ground behind the barriers, and once laid they join the
keep-out, so no prop or rock stands on them. Props go next: they follow real-track
rules and need particular spots (a braking board 100 m before a corner), while
scatter is random and only needs some ground. Between them, an access spur runs
from the service road out to each marshal post (missing every other prop). The
scatter pack is the one the track's region picks (its tags first;
`stb_plus.scatter.choose_pack`). The props' footprints then join the walls the
scatter keeps clear of, so no rock or shrub grows through a marshal post.
"""

from __future__ import annotations

from dataclasses import replace
from typing import Any

import numpy as np

from stb_plus.build.barriers import keepout_points
from stb_plus.build.decor_keepout import decor_points
from stb_plus.build.edges import EdgeBuild
from stb_plus.build.editor_trees import band_lookup, band_mix_lookup
from stb_plus.build.physics import PhysicsMesh
from stb_plus.build.road import RoadGrid
from stb_plus.build.scatter_site import scatter_site
from stb_plus.props import MARSHAL_RULE, PropsBuild, build_props
from stb_plus.scatter import GroundProbe, ScatterBuild, Site, regional_scatter, track_tags
from stb_plus.service import Posts, RouteSite, ServiceBuild, SpurSite, build_service, with_spurs


def road_edges(grid: RoadGrid) -> np.ndarray:
    """(rows, 2, 2) the right and left edge points of each road row, in plan (x, z)."""
    return np.stack([grid.positions[:, 0, [0, 2]], grid.positions[:, -1, [0, 2]]], axis=1)


def track_dressing(
    document: dict[str, Any], grid: RoadGrid, meshes: list[PhysicsMesh], edges: EdgeBuild | None
) -> tuple[PropsBuild, ScatterBuild, ServiceBuild]:
    """The service roads, placed props and scatter for the conformed `grid` and `meshes`.

    The scatter's pack is chosen and its site kept, but it is not placed yet (`placed`).
    """
    # Step 1: one site, with the built kerbs and barriers kept clear like walls; the
    # service roads are laid on it, then kept clear like any other surface.
    barriers = keepout_points(edges.barrier_plan) if edges else None
    bare = scatter_site(grid, meshes, None, barriers)
    service = build_service(
        RouteSite(road_edges(grid), grid.closed, bare.ground, bare.keepout, bare.walls), grid.s
    )
    props = build_props(document, grid.s, road_edges(grid), with_keepout(bare, service.triangles))
    # Step 2: a spur out to each marshal post, then every road kept clear like a surface.
    spur_site = SpurSite(bare.ground, bare.keepout, bare.walls, props.placement.occupied)
    service = with_spurs(service, marshal_posts(props), spur_site)
    site = with_keepout(bare, service.triangles)
    # Step 3: scatter, from the pack the track's region picks, keeps clear of the props too.
    # Every decor item (T-274), drawn by Blender or by the editor, is kept clear of the same way.
    walls = np.concatenate([site.walls, decor_points(document)])
    # The document's tree bands, for a pack whose trees stand where the editor's did.
    site = replace(
        site,
        walls=walls,
        in_band=band_lookup(document, grid),
        band_mix=band_mix_lookup(document, grid),
    )
    # why: deferred; the build places it once, on its final ground (`prepare`, `planned`).
    scatter = regional_scatter(track_tags(document), site, deferred=True)
    return props, scatter, service


def marshal_posts(props: PropsBuild) -> Posts:
    """The placed marshal posts: plan points and each footprint's reach."""
    posts = [p for p in props.placement.props if p.rule == MARSHAL_RULE]
    points = np.array([p.position[[0, 2]] for p in posts]).reshape(-1, 2)
    reach = np.array([max((f.reach_m for f in p.feet), default=0.0) for p in posts])
    return Posts(points, reach)


def with_keepout(site: Site, triangles: np.ndarray) -> Site:
    """`site` with `triangles` (n, 3, 3) added to the surfaces nothing may stand on."""
    if not len(triangles):
        return site
    keepout = np.concatenate([site.keepout.triangles, triangles])
    return replace(site, keepout=GroundProbe(keepout, site.keepout.cell_m))
