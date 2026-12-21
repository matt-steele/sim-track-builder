"""Access spurs: a short, narrow road from the service road out to each marshal post.

Marshals, recovery and medical cars reach each post from the service road
(TRACKSIDE.md, section 3), so a post with the service road close behind it gets a
straight spur to it. The spur runs from just behind the post's footprint to the
nearest service road point it can reach: its footprint plus a margin must stand on
the editor's ground, off every other surface, clear of walls, barriers and every
other prop, and no steeper than the service road may be. Each column of the spur
stops where it has run `spur_overlap_m` in under the service road's edge, so the
two meet along the road's edge whatever the angle. A post with no such spur (on
the inside of the lap, say) is counted and left without one.
"""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

from stb_plus.scatter import GroundProbe, nearest
from stb_plus.service.ribbon import column_offsets, laid
from stb_plus.service.route import resampled
from stb_plus.service.settings import ServiceSettings


@dataclass(frozen=True)
class Posts:
    """The marshal posts: plan points (n, 2) and each footprint's reach from its point."""

    points: np.ndarray = field(repr=False)
    reach_m: np.ndarray = field(repr=False)


@dataclass(frozen=True)
class SpurSite:
    """What a spur keeps to: the ground, the keep-out, walls and every placed prop.

    `walls` and `occupied` are plan points (k, 2): walls and barriers, and every
    placed prop's footprint samples (the post's own included; the spur ignores those).
    """

    ground: GroundProbe
    keepout: GroundProbe
    walls: np.ndarray = field(repr=False)
    occupied: np.ndarray = field(repr=False)


@dataclass(frozen=True)
class Spur:
    """One spur: its plan centreline (n, 2) and laid cross-sections (n, columns + 2, 3)."""

    line: np.ndarray = field(repr=False)
    section: np.ndarray = field(repr=False)


def spurs(
    lines: tuple[np.ndarray, ...], posts: Posts, site: SpurSite, settings: ServiceSettings
) -> tuple[list[Spur], int]:
    """A spur to each post that can have one from the service roads' centrelines `lines`.

    Returns the spurs and how many posts got none.
    """
    out: list[Spur] = []
    if not lines:
        return out, len(posts.points)
    # why: points close enough that the road's edge, found from them, is straight.
    centre = np.concatenate([resampled(line, settings.spur_step_m) for line in lines])
    for point, reach in zip(posts.points, posts.reach_m, strict=True):
        spur = post_spur(centre, (point, float(reach)), site, settings)
        if spur is not None:
            out.append(spur)
    return out, len(posts.points) - len(out)


def post_spur(
    centre: np.ndarray, post: tuple[np.ndarray, float], site: SpurSite, settings: ServiceSettings
) -> Spur | None:
    """The spur to `post` (point, reach) from the first service road point that allows one."""
    point, reach = post
    for target in candidates(centre, point, reach, settings):
        spur = try_spur(centre, (point, reach, target), site, settings)
        if spur is not None:
            return spur
    return None


def candidates(
    centre: np.ndarray, point: np.ndarray, reach: float, settings: ServiceSettings
) -> list[np.ndarray]:
    """Up to `spur_tries` service road points within reach of `point`, nearest first.

    Each is at least `spur_try_gap_m` from the ones before it, so the tries differ.
    """
    distance = np.linalg.norm(centre - point, axis=1)
    limit = settings.spur_max_m + reach + settings.spur_gap_m + settings.width_m / 2.0
    chosen: list[np.ndarray] = []
    for index in np.argsort(distance, kind="stable"):
        if distance[index] > limit or len(chosen) == settings.spur_tries:
            break
        if all(np.linalg.norm(centre[index] - c) >= settings.spur_try_gap_m for c in chosen):
            chosen.append(centre[index])
    return chosen


def try_spur(
    centre: np.ndarray,
    aim: tuple[np.ndarray, float, np.ndarray],
    site: SpurSite,
    settings: ServiceSettings,
) -> Spur | None:
    """The spur from post (point, reach) toward `target` in `aim`; None where it cannot go."""
    point, reach, target = aim
    # Step 1: the plan grid: rows from behind the post to where each column meets the road.
    run = target - point
    direction = run / max(float(np.linalg.norm(run)), 1e-9)
    start = point + direction * (reach + settings.spur_gap_m)
    plan = spur_plan(centre, start, direction, settings)
    if plan is None:
        return None
    # Step 2: free ground under the whole footprint, then a gentle enough climb.
    if not spur_free(plan, (point, reach), site, settings):
        return None
    try:
        section = laid(plan, site.ground, settings)
    except ValueError:
        return None
    middle = section[:, section.shape[1] // 2]
    rise = np.abs(np.diff(middle[:, 1]))
    if (
        rise > settings.max_grade * np.linalg.norm(np.diff(middle[:, [0, 2]], axis=0), axis=1)
    ).any():
        return None
    return Spur(plan[:, plan.shape[1] // 2], tucked(section, settings))


def tucked(section: np.ndarray, settings: ServiceSettings) -> np.ndarray:
    """`section` with its last row's road vertices sunk `spur_tuck_m` below the ground.

    That row lies under the service road's edge, whose surface stands `lift_m` or more
    above the ground, so the spur's end is hidden beneath it rather than coplanar with it.
    """
    out = section.copy()
    # Step 1: the road vertices of the last row (not its skirts, already sunk) go below the ground.
    out[-1, 1:-1, 1] -= settings.lift_m + settings.spur_tuck_m
    return out


def spur_plan(
    centre: np.ndarray, start: np.ndarray, direction: np.ndarray, settings: ServiceSettings
) -> np.ndarray | None:
    """Plan grid (rows, columns + 2, 2) of a spur from `start` along unit `direction`.

    Each column runs until it is `spur_overlap_m` inside the service road (its
    centre points `centre` (m, 2), half `width_m` wide). None when a column never
    gets there within `spur_max_m`, or the post stands at the road already.
    """
    # Step 1: where each column (skirts included) first comes within reach of the road.
    across = np.array([direction[1], -direction[0]])
    offsets = column_offsets(settings.spur_width_m, settings)
    t = np.arange(0.0, settings.spur_max_m + settings.spur_step_m, settings.spur_step_m)
    origins = start + across * offsets[:, None]
    points = origins[:, None, :] + direction * t[None, :, None]
    distance, _ = nearest(points.reshape(-1, 2), centre)
    inside = distance.reshape(points.shape[:2]) <= settings.width_m / 2.0 - settings.spur_overlap_m
    if not inside.any(axis=1).all():
        return None
    ends = t[np.argmax(inside, axis=1)]
    if np.min(ends) < settings.step_m:
        return None
    # Step 2: the same number of rows in every column, each spread over its own length.
    rows = int(np.ceil(np.max(ends) / settings.step_m)) + 1
    share = np.linspace(0.0, 1.0, rows)
    along = share[:, None] * ends[None, :]
    return np.asarray(origins[None, :, :] + direction * along[:, :, None])


def spur_free(
    plan: np.ndarray, post: tuple[np.ndarray, float], site: SpurSite, settings: ServiceSettings
) -> bool:
    """Whether a spur on `plan` (rows, columns, 2) and its margins stands on free ground.

    Ground no steeper than `max_slope`, no keep-out surface, and farther than
    `spur_clear_m` from every wall and every prop but the post (point, reach) itself.
    """
    # Step 1: samples over the spur and its margins, row by row.
    point, reach = post
    left, right = plan[:, 1], plan[:, -2]
    width = float(np.linalg.norm(right[0] - left[0]))
    side = (right - left) / max(width, 1e-9)
    reach_across = width / 2.0 + settings.spur_clear_m
    offsets = np.arange(-reach_across, reach_across + 1e-9, settings.search_step_m / 2.0)
    # why: rows are `step_m` apart; samples every half search step along them too.
    fine = np.linspace(
        0.0,
        len(plan) - 1.0,
        int(np.ceil(len(plan) * settings.step_m * 2.0 / settings.search_step_m)),
    )
    middle = np.stack(
        [np.interp(fine, np.arange(len(plan)), ((left + right) / 2.0)[:, k]) for k in range(2)],
        axis=1,
    )
    side = side[np.rint(fine).astype(int)]
    samples = (middle[:, None, :] + side[:, None, :] * offsets[None, :, None]).reshape(-1, 2)
    # Step 2: ground and keep-out, then walls and the other props.
    ground = site.ground.probe(samples[:, 0], samples[:, 1])
    level = ground.up >= 1.0 / np.sqrt(1.0 + settings.max_slope**2)
    if not (ground.hit & level).all() or site.keepout.probe(samples[:, 0], samples[:, 1]).hit.any():
        return False
    own = np.linalg.norm(site.occupied - point, axis=1) <= reach + settings.spur_gap_m
    others = np.concatenate([site.walls, site.occupied[~own]])
    gap, _ = nearest(samples, others)
    return bool((gap > settings.spur_clear_m).all())
