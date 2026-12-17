"""The service road build: route, cross-sections, meshes, and the check on the result.

`build_service` routes the road behind the barriers on the built track, lays each
piece on the ground and cuts it into meshes of a few chunks each. The build keeps
the laid cross-sections, so the dressing can keep props and scatter off the road
(`triangles`), the run-off can draw it (`roads`, `centre`) and the check can probe
the result against the same ground and keep-out it was laid on.
"""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

from stb_plus.runoff import SERVICE, RoadMesh, TrackEdges
from stb_plus.scatter import GroundProbe
from stb_plus.service.ribbon import chunk_rows, cross_sections, grid_triangles, kn5_vertices, upward
from stb_plus.service.route import RouteSite, length_of, route
from stb_plus.service.settings import SETTINGS, ServiceSettings

NAME_FORMAT = SERVICE.prefix + "{:03d}"
"""Name of each service road mesh: the surface's prefix and a running number."""
MAX_LIFT_M = 0.3
"""Highest a road vertex may stand above the ground under it before the check flags it."""


@dataclass(frozen=True)
class ServiceBuild:
    """The service roads of a track.

    Attributes:
        lines: each piece's plan centreline (n, 2).
        sections: each piece's laid cross-sections (rows, columns, 3), kn5 frame.
        roads: the meshes, a few chunks each, for the run-off to draw.
        settings: what the roads were routed and laid with.

    """

    lines: tuple[np.ndarray, ...] = field(repr=False)
    sections: tuple[np.ndarray, ...] = field(repr=False)
    roads: tuple[RoadMesh, ...] = field(repr=False)
    settings: ServiceSettings = SETTINGS

    @property
    def length_m(self) -> float:
        """Total length of the roads, in plan."""
        return sum(length_of(line) for line in self.lines)

    @property
    def centre(self) -> TrackEdges:
        """The centrelines as points with their distance along each piece (for the macro)."""
        if not self.lines:
            return TrackEdges(np.zeros((0, 2)), np.zeros(0))
        s = [
            np.concatenate([[0.0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
            for p in self.lines
        ]
        return TrackEdges(np.concatenate(self.lines), np.concatenate(s))

    @property
    def triangles(self) -> np.ndarray:
        """Every road triangle (n, 3, 3) in the kn5 frame: keep-out for props and scatter."""
        parts = [_triangles(section) for section in self.sections]
        return np.concatenate(parts) if parts else np.zeros((0, 3, 3))

    def problems(self, ground: GroundProbe, keepout: GroundProbe) -> list[str]:
        """Road vertices off the ground, sunk into it, floating, or over a keep-out surface."""
        problems = []
        for index, section in enumerate(self.sections):
            points = section.reshape(-1, 3)
            under = ground.probe(points[:, 0], points[:, 2]).height
            gap = points[:, 1] - under
            name = f"piece {index}"
            if np.isnan(under).any():
                problems.append(
                    f"service road {name}: {int(np.isnan(under).sum())} vertices off the ground"
                )
            elif gap.min() < 0.0 or gap.max() > MAX_LIFT_M:
                problems.append(
                    f"service road {name}: {gap.min():.2f} to {gap.max():.2f} m above the ground"
                )
            if keepout.probe(points[:, 0], points[:, 2]).hit.any():
                problems.append(f"service road {name} lies over a drivable or run-off surface")
        return problems


def piece_problems(
    section: np.ndarray, index: int, probes: tuple[GroundProbe, GroundProbe]
) -> list[str]:
    """Problems of piece `index`'s cross-sections against the (ground, keep-out) probes."""
    ground, keepout = probes
    points = section.reshape(-1, 3)
    under = ground.probe(points[:, 0], points[:, 2]).height
    gap = points[:, 1] - under
    name = f"service road piece {index}"
    problems = []
    if np.isnan(under).any():
        problems.append(f"{name}: {int(np.isnan(under).sum())} vertices off the ground")
    elif gap.min() < 0.0 or gap.max() > MAX_LIFT_M:
        problems.append(f"{name}: {gap.min():.2f} to {gap.max():.2f} m above the ground")
    if keepout.probe(points[:, 0], points[:, 2]).hit.any():
        problems.append(f"{name} lies over a drivable or run-off surface")
    return problems


def build_service(
    site: RouteSite, s: np.ndarray, settings: ServiceSettings = SETTINGS
) -> ServiceBuild:
    """The service roads behind the road whose rows (at lap distance `s`) `site` describes."""
    lines = route(site, s, settings)
    sections = tuple(cross_sections(line, site.ground, settings) for line in lines)
    roads: list[RoadMesh] = []
    for section in sections:
        roads += road_meshes(section, settings, len(roads))
    return ServiceBuild(tuple(lines), sections, tuple(roads), settings)


def road_meshes(section: np.ndarray, settings: ServiceSettings, first: int) -> list[RoadMesh]:
    """One piece's meshes: its chunks, `mesh_chunks` per mesh, numbered from `first`."""
    rows, columns, _ = section.shape
    # why: normals over the whole piece, so the chunks' shared rows shade the same.
    vertices = kn5_vertices(section).reshape(rows, columns, -1)
    chunks = chunk_rows(rows, settings.step_m, settings.chunk_m)
    meshes: list[RoadMesh] = []
    for start in range(0, len(chunks), settings.mesh_chunks):
        group = chunks[start : start + settings.mesh_chunks]
        parts = tuple(vertices[r.start : r.stop].reshape(-1, vertices.shape[2]) for r in group)
        indices = tuple(
            upward(part[:, 0:3], grid_triangles(len(r), columns)).reshape(-1)
            for part, r in zip(parts, group, strict=True)
        )
        meshes.append(RoadMesh(NAME_FORMAT.format(first + len(meshes)), parts, indices))
    return meshes


def _triangles(section: np.ndarray) -> np.ndarray:
    """The laid triangles (k, 3, 3) of one piece's cross-sections."""
    rows, columns, _ = section.shape
    return np.asarray(section.reshape(-1, 3)[grid_triangles(rows, columns)])
