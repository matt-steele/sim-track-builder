"""Where the service road runs: a smoothed offset line behind the barriers, on free ground.

Real circuits run the service road round the outside of the lap, behind the run-off
and barriers (TRACKSIDE.md, section 3). The route is found on the built track: from
each road row's outer edge, it searches outward for the first spot where the whole
road plus its clearance stands on the editor's ground, clear of every other surface
(road, kerb, run-off, gravel, sand, pit) and of the walls and built barriers. The
offsets are smoothed along the lap (a running maximum, then a running mean), so the
road flows past run-off areas instead of jinking round each, and then every
cross-section is checked again: where it is no longer clear, too steep, or folded
(the offset line crossing itself inside a bend), the road stops. Pieces shorter
than `min_piece_m` are dropped.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.scatter import GroundProbe, nearest
from stb_plus.service.settings import ServiceSettings


@dataclass(frozen=True)
class RouteSite:
    """What the route reads about the built track, in the kn5 frame.

    Attributes:
        edges: (rows, 2, 2) plan (x, z) of each road row's right and left edge.
        closed: whether the lap closes (the last row meets the first).
        ground: the surfaces the road may stand on.
        keepout: the surfaces it must keep off.
        walls: (k, 2) plan points along every wall and built barrier.

    """

    edges: np.ndarray
    closed: bool
    ground: GroundProbe
    keepout: GroundProbe
    walls: np.ndarray


def tangents(points: np.ndarray, closed: bool) -> np.ndarray:
    """Unit plan directions (n, 2) along a polyline `points` (n, 2), central differences."""
    if closed:
        ahead, behind = np.roll(points, -1, axis=0), np.roll(points, 1, axis=0)
    else:
        ahead = np.concatenate([points[1:], points[-1:]])
        behind = np.concatenate([points[:1], points[:-1]])
    step = ahead - behind
    return np.asarray(step / np.maximum(np.linalg.norm(step, axis=1, keepdims=True), 1e-9))


def signed_area(points: np.ndarray) -> float:
    """The shoelace area of the closed polygon `points` (n, 2); its sign is its turn."""
    x, z = points[:, 0], points[:, 1]
    return float(0.5 * (x @ np.roll(z, -1) - z @ np.roll(x, -1)))


def outer_sides(edges: np.ndarray, closed: bool) -> list[int]:
    """Which edge columns (0 right, 1 left) to route behind: the outside of a closed lap.

    An open road (a hill climb) has no outside, so both sides are tried.
    """
    if not closed:
        return [0, 1]
    return [0] if abs(signed_area(edges[:, 0])) > abs(signed_area(edges[:, 1])) else [1]


def outward(edges: np.ndarray, side: int, closed: bool) -> np.ndarray:
    """Unit plan normals (rows, 2) at each row pointing from the centre out past edge `side`."""
    centre = edges.mean(axis=1)
    along = tangents(centre, closed)
    normal = np.stack([along[:, 1], -along[:, 0]], axis=1)
    flip = np.sign(np.einsum("ij,ij->i", normal, edges[:, side] - centre))
    return np.asarray(normal * np.where(flip == 0, 1.0, flip)[:, None])


def free(site: RouteSite, points: np.ndarray, settings: ServiceSettings) -> np.ndarray:
    """(n,) True where plan `points` (n, 2) can carry the road.

    On ground no steeper than `max_slope`, off every keep-out surface, and farther
    than a search step from every wall point (so no wall slips between two samples).
    """
    x, z = points[:, 0], points[:, 1]
    ground = site.ground.probe(x, z)
    level = ground.up >= 1.0 / np.sqrt(1.0 + settings.max_slope**2)
    on_ground = ground.hit & level & ~site.keepout.probe(x, z).hit
    wall, _ = nearest(points, site.walls)
    return np.asarray(on_ground & (wall > settings.search_step_m))


def first_offsets(site: RouteSite, side: int, settings: ServiceSettings) -> np.ndarray:
    """Per row, the least centre offset whose road and clearance are all free; NaN if none.

    Offsets are measured outward from the row's edge `side`, from `min_offset_m` to
    `max_offset_m`.
    """
    # Step 1: free or not at every search step out from every edge point.
    step = settings.search_step_m
    half = round((settings.width_m / 2.0 + settings.clear_m) / step)
    reach = np.arange(0.0, settings.max_offset_m + (half + 1) * step, step)
    normals = outward(site.edges, side, site.closed)
    points = site.edges[:, side, None, :] + normals[:, None, :] * reach[None, :, None]
    blocked = ~free(site, points.reshape(-1, 2), settings).reshape(points.shape[:2])
    # Step 2: a window of 2 * half + 1 steps round each candidate centre must be all free.
    total = np.concatenate([np.zeros((len(points), 1)), np.cumsum(blocked, axis=1)], axis=1)
    centres = np.arange(half, len(reach) - half)
    in_window = total[:, centres + half + 1] - total[:, centres - half]
    allowed = (in_window == 0) & (reach[centres] >= settings.min_offset_m)
    allowed &= reach[centres] <= settings.max_offset_m
    first = np.argmax(allowed, axis=1)
    found = allowed[np.arange(len(points)), first]
    return np.where(found, reach[centres][first], np.nan)


def windows(s: np.ndarray, half_m: float, lap_m: float | None) -> list[np.ndarray]:
    """For each row, the rows within `half_m` of it along the road.

    `lap_m` is the lap length of a closed road (distances wrap round it); None when open.
    """
    out = []
    for value in s:
        gap = np.abs(s - value)
        if lap_m is not None:
            gap = np.minimum(gap, lap_m - gap)
        out.append(np.flatnonzero(gap <= half_m))
    return out


def smoothed(offsets: np.ndarray, near: list[np.ndarray]) -> np.ndarray:
    """`offsets` after a running maximum and then a running mean over the windows `near`.

    A row with no offset (NaN) stays NaN; the others ignore it.
    """
    known = np.where(np.isnan(offsets), -np.inf, offsets)
    peak = np.array([known[rows].max() for rows in near])
    peak = np.where(np.isfinite(peak) & ~np.isnan(offsets), peak, np.nan)
    mean = np.array([_mean(peak[rows]) for rows in near])
    return np.asarray(np.where(np.isnan(peak), np.nan, mean))


def _mean(values: np.ndarray) -> float:
    """The mean of the known (not NaN) `values`; NaN when none is known."""
    known = values[~np.isnan(values)]
    return float(known.mean()) if len(known) else float("nan")


def kept_rows(
    site: RouteSite, side: int, line: np.ndarray, settings: ServiceSettings
) -> np.ndarray:
    """(rows,) True where the road centred on `line` (rows, 2) can be laid.

    The whole footprint (road plus clearance) must be free, the road no steeper than
    `max_grade`, and its direction within `min_turn` of the track's (not folded).
    """
    # Step 1: rows with an offset, whose footprint across the road is all free.
    ok = ~np.isnan(line).any(axis=1)
    step = settings.search_step_m
    half = settings.width_m / 2.0 + settings.clear_m
    across = np.arange(-half, half + step / 2.0, step)
    normals = outward(site.edges, side, site.closed)
    filled = np.where(ok[:, None], line, site.edges[:, side])
    points = filled[:, None, :] + normals[:, None, :] * across[None, :, None]
    ok &= free(site, points.reshape(-1, 2), settings).reshape(points.shape[:2]).all(axis=1)
    # Step 2: the step to the next row: not folded back, not too steep.
    ahead = (
        np.roll(filled, -1, axis=0) if site.closed else np.concatenate([filled[1:], filled[-1:]])
    )
    run = ahead - filled
    length = np.linalg.norm(run, axis=1)
    track = tangents(site.edges.mean(axis=1), site.closed)
    turn = np.einsum("ij,ij->i", run, track) / np.maximum(length, 1e-9)
    height = site.ground.probe(filled[:, 0], filled[:, 1]).height
    rise = (
        np.abs(np.roll(height, -1) - height)
        if site.closed
        else np.abs(np.diff(height, append=height[-1]))
    )
    flat = length < 1e-9
    gentle = flat | ((turn >= settings.min_turn) & (rise <= settings.max_grade * length))
    spacing = float(np.median(length)) if len(length) else settings.step_m
    gap = int(settings.bridge_m // max(spacing, 1e-9))
    return np.asarray(ok & bridged(gentle, gap, site.closed))


def bridged(mask: np.ndarray, rows: int, closed: bool) -> np.ndarray:
    """`mask` with every run of at most `rows` False rows between True rows set True."""
    out = mask.copy()
    if not mask.any():
        return out
    for run in runs(~mask, closed):
        inside = closed or (run[0] > 0 and run[-1] < len(mask) - 1)
        if inside and len(run) <= rows:
            out[run] = True
    return out


def runs(mask: np.ndarray, closed: bool) -> list[np.ndarray]:
    """Row indices of each stretch of consecutive True in `mask` (wrapping when closed)."""
    if mask.all():
        # A whole closed lap ends on its first row again.
        return [np.append(np.arange(len(mask)), 0) if closed else np.arange(len(mask))]
    # Start just after a False row, so a closed lap's stretch over the seam stays whole.
    start = int(np.flatnonzero(~mask)[0]) + 1 if closed else 0
    order = np.roll(np.arange(len(mask)), -start) if closed else np.arange(len(mask))
    out, current = [], []
    for index in order:
        if mask[index]:
            current.append(index)
        elif current:
            out.append(np.array(current))
            current = []
    if current:
        out.append(np.array(current))
    return out


def resampled(points: np.ndarray, step_m: float) -> np.ndarray:
    """The polyline `points` (n, 2) at even spacing of at most `step_m`, ends kept."""
    lengths = np.linalg.norm(np.diff(points, axis=0), axis=1)
    keep = np.concatenate([[True], lengths > 1e-9])
    points = points[keep]
    s = np.concatenate([[0.0], np.cumsum(lengths[lengths > 1e-9])])
    count = max(int(np.ceil(s[-1] / step_m)), 1) + 1
    wanted = np.linspace(0.0, s[-1], count)
    return np.stack(
        [np.interp(wanted, s, points[:, 0]), np.interp(wanted, s, points[:, 1])], axis=1
    )


def route(site: RouteSite, s: np.ndarray, settings: ServiceSettings) -> list[np.ndarray]:
    """The service road's centrelines (each (n, 2), plan) behind the road with rows at `s`.

    Each centreline is spaced `step_m` and at least `min_piece_m` long.
    """
    near = windows(s, settings.smooth_m, lap_length(site, s))
    pieces = []
    for side in outer_sides(site.edges, site.closed):
        offsets = smoothed(first_offsets(site, side, settings), near)
        line = site.edges[:, side] + outward(site.edges, side, site.closed) * offsets[:, None]
        for rows in runs(kept_rows(site, side, line, settings), site.closed):
            piece = resampled(line[rows], settings.step_m) if len(rows) > 1 else None
            if piece is not None and length_of(piece) >= settings.min_piece_m:
                pieces.append(piece)
    return pieces


def lap_length(site: RouteSite, s: np.ndarray) -> float | None:
    """The lap length of a closed road (its last row back to its first included); None if open."""
    if not site.closed:
        return None
    centre = site.edges.mean(axis=1)
    return float(s[-1] - s[0] + np.linalg.norm(centre[0] - centre[-1]))


def length_of(points: np.ndarray) -> float:
    """Length in plan of the polyline `points` (n, 2)."""
    return float(np.linalg.norm(np.diff(points, axis=0), axis=1).sum())
