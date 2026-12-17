"""Fitting a prop on the built ground: the first spot out from the road its footprint allows.

Props stand on the meshes the build really made, probed with the scatter's
`GroundProbe` (dev bible: place on the final geometry, and check with the same
probe). A footprint is the model's plan rectangle, sampled every `sampleM`. A spot
is allowed when, under every sample, there is ground and no keep-out surface (road,
kerb, run-off, gravel, sand, pit), the ground rises no more than `maxRiseM` across
it, every sample is at least `edgeGapM` from the road edge (FIA: panels 3 m back),
every sample clears walls and props already placed by `clearanceM`, and the whole
footprint lies behind the farthest wall between it and the road (structures stand
behind the first barrier, never in the run-off before it). The prop stands at the
lowest ground under its footprint, so nothing floats on a slope.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.props.config import PropSettings
from stb_plus.props.track import Frame
from stb_plus.scatter import Site, nearest

SAMPLE_SLACK = float(np.sqrt(0.5))
"""Farthest a footprint point lies from its nearest sample, in sample spacings."""


@dataclass(frozen=True)
class Footprint:
    """A model's plan rectangle in its own frame (x right, z back from its front), metres."""

    min_x: float
    max_x: float
    min_z: float
    max_z: float

    def samples(self, step_m: float) -> np.ndarray:
        """(m, 2) points over the rectangle, edges included, no further apart than `step_m`."""
        xs = np.linspace(
            self.min_x, self.max_x, int(np.ceil((self.max_x - self.min_x) / step_m)) + 1
        )
        zs = np.linspace(
            self.min_z, self.max_z, int(np.ceil((self.max_z - self.min_z) / step_m)) + 1
        )
        gx, gz = np.meshgrid(xs, zs)
        return np.asarray(np.c_[gx.ravel(), gz.ravel()])

    @property
    def reach_m(self) -> float:
        """Distance from the origin to the rectangle's farthest corner."""
        return float(np.hypot(max(-self.min_x, self.max_x), max(-self.min_z, self.max_z)))


@dataclass(frozen=True)
class Fitted:
    """Where a prop stands: base point (x, y, z in the kn5 frame) and yaw about +y."""

    position: np.ndarray
    yaw: float


def yaw_of(direction: np.ndarray) -> float:
    """The yaw that turns the model's +z onto plan `direction` (x, z)."""
    return float(np.arctan2(direction[0], direction[1]))


def to_world(local: np.ndarray, origins: np.ndarray, yaw: float) -> np.ndarray:
    """(n, m, 2) plan points: model-frame `local` (m, 2) turned by `yaw` at each origin (n, 2).

    Model +z goes to (sin yaw, cos yaw) and model +x to (cos yaw, -sin yaw), a turn
    about +y that keeps the kn5 frame right-handed (so faces keep their winding).
    """
    c, s = np.cos(yaw), np.sin(yaw)
    x = local[:, 0] * c + local[:, 1] * s
    z = -local[:, 0] * s + local[:, 1] * c
    return np.asarray(origins[:, None, :] + np.stack([x, z], axis=1)[None, :, :])


@dataclass(frozen=True)
class Ask:
    """One fitting question: candidate origins in order of preference, and the prop's frame.

    Attributes:
        origins: (n, 2) plan points to try, best first.
        yaw: the prop's turn about +y.
        footprint: the model's plan rectangle.
        frame: the road edge frame the prop belongs to; None skips the barrier rule.
        edge_gap_m: the least distance from the road edge; None takes `edgeGapM` (boards
            stand nearer, T-107).

    """

    origins: np.ndarray
    yaw: float
    footprint: Footprint
    frame: Frame | None
    edge_gap_m: float | None = None


def ray(frame: Frame, settings: PropSettings) -> np.ndarray:
    """(n, 2) origins out from the edge along the normal, every `searchStepM` to `searchMaxM`."""
    offsets = np.arange(0.0, settings.search_max_m + 1e-9, settings.search_step_m)
    return np.asarray(frame.edge[None, :] + offsets[:, None] * frame.normal[None, :])


def near(points: np.ndarray, centre: np.ndarray, radius: float) -> np.ndarray:
    """The rows of `points` (k, 2) within `radius` of `centre` in plan."""
    if not len(points):
        return points
    return np.asarray(points[np.linalg.norm(points - centre, axis=1) <= radius])


def first_fit(ask: Ask, site: Site, obstacles: np.ndarray, settings: PropSettings) -> Fitted | None:
    """The first of `ask.origins` the footprint is allowed at (module doc), or None.

    `obstacles` (k, 2) are plan points to keep `clearanceM` from: walls and placed props.
    """
    # Step 1: footprint samples at every candidate, probed on ground and keep-out.
    local = ask.footprint.samples(settings.sample_m)
    world = to_world(local, ask.origins, ask.yaw)
    flat_x, flat_z = world[:, :, 0].ravel(), world[:, :, 1].ravel()
    shape = world.shape[:2]
    heights = site.ground.probe(flat_x, flat_z).height.reshape(shape)
    ok = np.isfinite(heights).all(axis=1)
    ok &= ~site.keepout.probe(flat_x, flat_z).hit.reshape(shape).any(axis=1)
    safe = np.where(np.isfinite(heights), heights, 0.0)
    ok &= safe.max(axis=1) - safe.min(axis=1) <= settings.max_rise_m
    # Step 2: distance rules, only near the candidates (bounded work on long tracks).
    centre = ask.origins.mean(axis=0)
    radius = float(np.ptp(ask.origins, axis=0).max()) + ask.footprint.reach_m + settings.edge_gap_m
    # why: a point between samples can be up to half a sample diagonal nearer than any sample.
    slack = settings.sample_m * SAMPLE_SLACK
    edge_gap = settings.edge_gap_m if ask.edge_gap_m is None else ask.edge_gap_m
    ok &= gaps(world, near(site.edges, centre, radius)) >= edge_gap + slack
    ok &= gaps(world, near(obstacles, centre, radius)) >= settings.clearance_m + slack
    if ask.frame is not None:
        ok &= behind_barrier(world, ask, near(site.walls, centre, radius), settings)
    # Step 3: the first allowed candidate, standing at its lowest ground.
    found = np.flatnonzero(ok)
    if not len(found):
        return None
    first = int(found[0])
    origin = ask.origins[first]
    return Fitted(np.array([origin[0], safe[first].min(), origin[1]]), ask.yaw)


def gaps(world: np.ndarray, points: np.ndarray) -> np.ndarray:
    """(n,) smallest plan distance from each candidate's samples (n, m, 2) to `points`."""
    distance, _ = nearest(world.reshape(-1, 2), points)
    return np.asarray(distance.reshape(world.shape[:2]).min(axis=1))


def behind_barrier(
    world: np.ndarray, ask: Ask, walls: np.ndarray, settings: PropSettings
) -> np.ndarray:
    """(n,) whether each candidate lies wholly behind the farthest wall out from its edge.

    A wall counts for a candidate when it is on the prop's side of the road (out from
    the edge) and within the footprint's reach of the candidate along the road; with
    none, the candidate passes.
    """
    assert ask.frame is not None  # why: the caller checks; the barrier needs a road frame
    if not len(walls):
        return np.ones(len(world), dtype=bool)
    # Step 1: walls and candidates in the edge frame: how far along the road and how far out.
    rel = walls - ask.frame.edge
    along, out = rel @ ask.frame.forward, rel @ ask.frame.normal
    at = (ask.origins - ask.frame.edge) @ ask.frame.forward
    band = ask.footprint.reach_m + settings.clearance_m
    close = np.abs(along[None, :] - at[:, None]) <= band
    close &= ((out > 0.0) & (out <= settings.search_max_m))[None, :]
    # Step 2: every footprint sample must be past the farthest of them plus the clearance.
    barrier = np.where(close, out[None, :], -np.inf).max(axis=1) + settings.clearance_m
    sample_out = (world - ask.frame.edge) @ ask.frame.normal
    return np.asarray(sample_out.min(axis=1) >= barrier)
