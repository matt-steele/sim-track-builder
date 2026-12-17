"""Track dressing: the props and the scatter, placed on one shared view of the built track.

Both stand on the same site (ground, keep-out, road edges, walls and the built
barriers), so they probe the same surfaces. Props go first: they follow real-track
rules and need particular spots (a braking board 100 m before a corner), while
scatter is random and only needs some ground. The scatter pack is the one the
track's region picks (its tags first; `stb_plus.scatter.choose_pack`). The props'
footprints then join the walls the scatter keeps clear of, so no rock or shrub grows
through a marshal post.
"""

from __future__ import annotations

from dataclasses import replace
from typing import Any

import numpy as np

from stb_plus.build.edges import EdgeBuild
from stb_plus.build.editor_trees import band_lookup
from stb_plus.build.physics import PhysicsMesh
from stb_plus.build.road import RoadGrid
from stb_plus.build.scatter_site import scatter_site
from stb_plus.props import PropsBuild, build_props
from stb_plus.scatter import ScatterBuild, regional_scatter, track_tags


def road_edges(grid: RoadGrid) -> np.ndarray:
    """(rows, 2, 2) the right and left edge points of each road row, in plan (x, z)."""
    return np.stack([grid.positions[:, 0, [0, 2]], grid.positions[:, -1, [0, 2]]], axis=1)


def track_dressing(
    document: dict[str, Any], grid: RoadGrid, meshes: list[PhysicsMesh], edges: EdgeBuild | None
) -> tuple[PropsBuild, ScatterBuild]:
    """The placed props and scatter for the conformed `grid` and the physics `meshes`."""
    # Step 1: one site, with the built kerbs and barriers kept clear like walls.
    site = scatter_site(grid, meshes, None, edges.meshes if edges else None)
    props = build_props(document, grid.s, road_edges(grid), site)
    # Step 2: scatter, from the pack the track's region picks, keeps clear of the props too.
    walls = np.concatenate([site.walls, props.placement.occupied])
    # The document's tree bands, for a pack whose trees stand where the editor's did.
    site = replace(site, walls=walls, in_band=band_lookup(document, grid))
    scatter = regional_scatter(track_tags(document), site)
    return props, scatter
