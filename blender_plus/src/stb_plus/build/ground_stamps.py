"""Ground stamps from the placed dressing: where each rock, plant, prop and wall meets the ground.

The ground is painted before the scatter is placed on it (the scatter reads the
painted land cover), so the stamps (`terrain.stamped_paint`) are written once
everything stands in its final place. An object meets the ground where its
vertices lie within `CONTACT_M` of the surface under them, probed on the site the
scatter was placed on (the editor's ground and the terrain). The scatter's
footprints go by its kind (`rock`, `shrub`, `tree`, ...), from its near meshes only
(the far cards stand on the same spots); the props and the edges' barriers and kerbs
all stamp as `BUILT`. Without a terrain or a placed scatter (no site to probe), the
plan is left as it is.
"""

from __future__ import annotations

from collections.abc import Iterable
from dataclasses import replace

import numpy as np

from stb_plus.build.plan import BuildPlan
from stb_plus.decals import decal_dressing
from stb_plus.scatter import GroundProbe
from stb_plus.terrain import stamped_paint

CONTACT_M = 0.35
"""Largest height above the ground at which a vertex still counts as touching it, metres."""
BUILT = "built"
"""Stamp kind of every prop and edge mesh (barriers, walls, kerbs, posts)."""
PROBE_CHUNK = 200_000
"""Vertices probed at a time, so the probe's (point, triangle) pairs stay small."""


def touching(probe: GroundProbe, positions: np.ndarray) -> np.ndarray:
    """(n, 2) plan points (kn5 x, z) of the `positions` (kn5) within `CONTACT_M` of the ground.

    Vertices over no ground (nothing under them) are left out.
    """
    points = np.asarray(positions, dtype=np.float64).reshape(-1, 3)
    kept = []
    for start in range(0, len(points), PROBE_CHUNK):
        # Step 1: the ground under each vertex of this chunk.
        chunk = points[start : start + PROBE_CHUNK]
        ground = probe.probe(chunk[:, 0], chunk[:, 2]).height
        # Step 2: the vertices just above (or just below) it.
        with np.errstate(invalid="ignore"):
            near = np.abs(chunk[:, 1] - ground) <= CONTACT_M
        kept.append(chunk[near][:, [0, 2]])
    return np.vstack(kept) if kept else np.zeros((0, 2))


def gathered(probe: GroundProbe, meshes: Iterable[tuple[str, np.ndarray]]) -> dict[str, np.ndarray]:
    """The touching points of (kind, kn5 positions) meshes, stacked by kind."""
    found: dict[str, list[np.ndarray]] = {}
    for kind, positions in meshes:
        found.setdefault(kind, []).append(touching(probe, positions))
    return {kind: np.vstack(parts) for kind, parts in found.items()}


def stamp_sources(plan: BuildPlan, kinds: Iterable[str]) -> list[tuple[str, np.ndarray]]:
    """(kind, kn5 positions) of every plan mesh whose kind is in `kinds`.

    The scatter's near meshes by their kind; props and edge meshes as `BUILT`.
    """
    wanted = set(kinds)
    sources: list[tuple[str, np.ndarray]] = []
    if plan.scatter is not None:
        near = (m for m in plan.scatter.meshes if m.lod_in_m == 0.0 and m.kind in wanted)
        sources += [(mesh.kind, mesh.positions) for mesh in near]
    if BUILT in wanted:
        if plan.props is not None:
            sources += [(BUILT, mesh.positions) for mesh in plan.props.meshes]
        if plan.edges is not None:
            sources += [(BUILT, mesh.positions) for mesh in plan.edges.meshes]
    return sources


def grounded(plan: BuildPlan, *, decals: bool = True) -> BuildPlan:
    """`plan` with its dressing stamped into the terrain's and the editor's ground paint.

    With `decals` the pack's decals (`stb_plus.decals`) are also laid on the same
    footprints, at the preset's density, and kept in `plan.decals`.
    """
    terrain, scatter = plan.terrain, plan.scatter
    if terrain is None or scatter is None or not terrain.paint.stamps:
        return plan
    # Step 1: where each kind meets the ground, on the site the scatter stood on.
    sources = stamp_sources(plan, terrain.paint.stamps)
    footprints = gathered(scatter.site.ground, sources)
    # Step 2: the stamps written into both frames' masks and macros.
    paint = stamped_paint(terrain.paint, footprints)
    # Step 3: the decals on the same footprints (the debris the stamps' rings suggest).
    density = plan.preset.scatter_density if plan.preset is not None else 1.0
    dressed = decal_dressing(scatter, footprints, density) if decals else None
    return replace(plan, terrain=replace(terrain, paint=paint), decals=dressed)
