"""Service roads drawn like run-off: a library asphalt over a macro painted for each road (T-64).

The service road's meshes (`stb_plus.service`) are visual only, with no physics mesh
behind them, but they draw exactly as paved run-off does: one library recipe (the
crack-sealed asphalt the catalogue names for access roads), a chart atlas and one
macro texture. A long road would make a poor chart (its box is mostly empty), so
each mesh is made of short chunks, one chart each, joined into one mesh per few
chunks; the macro is a function of the world position, so the chunks meet without
a seam. The macro reads the distance from the road's own centreline, so wear sits
where service vehicles drive and dust blows in at its edges.
"""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

from stb_plus.library import Catalogue, load_catalogue
from stb_plus.runoff.build import UV_COLUMNS, RunoffMesh, RunoffSurface, recipe
from stb_plus.runoff.charts import ChartAtlas, chart_atlas
from stb_plus.runoff.field import TrackEdges
from stb_plus.runoff.macro import MacroJob, macro_image
from stb_plus.runoff.style import SERVICE

SERVICE_SEED = 7000
"""Seed of the service road's noises, apart from every run-off surface's."""


@dataclass(frozen=True)
class RoadMesh:
    """One service road mesh as built: its name, and each chunk's kn5 vertices and triangles.

    `chunks` are (n, 11) world-space kn5 vertices (their UVs are replaced here);
    `indices` index each chunk's own vertices.
    """

    name: str
    chunks: tuple[np.ndarray, ...] = field(repr=False)
    indices: tuple[np.ndarray, ...] = field(repr=False)


def service_surface(
    roads: list[RoadMesh], centre: TrackEdges, catalogue: Catalogue | None = None
) -> RunoffSurface | None:
    """The service roads `roads` as one surface; None without roads.

    `centre` holds the roads' centrelines (points with their distance along), which
    the macro's wear follows. `catalogue` is the repository's library when None.
    """
    if not roads:
        return None
    material, packs = recipe(SERVICE, catalogue or load_catalogue())
    atlas = chart_atlas([c[:, 0:3] for road in roads for c in road.chunks], material.tile_m)
    macro = macro_image(atlas, MacroJob(SERVICE.macro, centre, SERVICE_SEED))
    meshes, first = [], 0
    for road in roads:
        meshes.append(joined(road, atlas, first))
        first += len(road.chunks)
    return RunoffSurface(SERVICE, material, packs, atlas, macro, tuple(meshes))


def joined(road: RoadMesh, atlas: ChartAtlas, first: int) -> RunoffMesh:
    """`road`'s chunks as one mesh, each chunk mapped into its chart (from chart `first`).

    The mesh draws for no physics mesh, so its `source` is empty.
    """
    vertices, indices, offset = [], [], 0
    for index, (chunk, triangles) in enumerate(zip(road.chunks, road.indices, strict=True)):
        mapped = np.array(chunk, dtype=np.float32)
        x, z = chunk[:, 0].astype(np.float64), chunk[:, 2].astype(np.float64)
        mapped[:, UV_COLUMNS] = atlas.uvs(first + index, x, z)
        vertices.append(mapped)
        indices.append(np.asarray(triangles, dtype=np.int64) + offset)
        offset += len(chunk)
    return RunoffMesh(road.name, "", np.concatenate(vertices), np.concatenate(indices))
