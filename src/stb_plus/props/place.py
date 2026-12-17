"""Placing every trackside prop, rule by rule, on the built ground (T-57, FR-25).

The start gantry goes first: one leg is fitted out from each edge at the start
line, and the gantry spans between them. Then each slot (`stb_plus.props.slots`)
is fitted in priority order; a fitted prop's footprint joins the obstacles, so
later props keep clear of it. Cones stand beside each marshal post that found a
spot. Slots with no allowed spot within `searchMaxM` are skipped and counted, never
forced onto the track. The result is the same for the same inputs (no randomness).
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field, replace

import numpy as np

from stb_plus.props.config import PropSettings
from stb_plus.props.fit import Ask, Fitted, Footprint, first_fit, ray, to_world, yaw_of
from stb_plus.props.slots import BOARD_RULE, FACE_ONCOMING, Slot, all_slots
from stb_plus.props.track import LEFT, RIGHT, Frame, Track
from stb_plus.scatter import Site

GANTRY_RULE = "start_gantry"
"""Rule name of the start gantry."""
SPAN_PROBES = 33
"""Points probed along the gantry's span for the highest road under it."""
CONE_RULE = "cone"
"""Rule name of the cones beside marshal posts."""


@dataclass(frozen=True)
class PlacedProp:
    """One placed library model.

    Attributes:
        rule: the rule that placed it.
        model: the library model name.
        position: (3,) base point in the kn5 frame.
        yaw: turn about +y, radians (model +z goes to plan (sin, cos)).
        s: centreline distance it belongs to (for chunking).
        span_m: clear span between the gantry's legs; 0 for every other model.
        drop_m: how far the gantry's legs reach below its base (the road under it) to
            the lower leg's ground; 0 for every other model.
        variant: the prop's number within its rule in lap order from the start line,
            0 up (a marshal post shows `variant + 1`; a hoarding draws design
            `variant` modulo the designs).
        feet: the plan rectangles it stands on, in its own frame (the gantry's two
            legs; the model's footprint otherwise); empty when not placed by the rules.

    """

    rule: str
    model: str
    position: np.ndarray
    yaw: float
    s: float
    span_m: float = 0.0
    variant: int = 0
    drop_m: float = 0.0
    feet: tuple[Footprint, ...] = ()


@dataclass(frozen=True)
class Sites:
    """The site props stand on, and the same site as braking boards see it (T-107).

    Attributes:
        main: ground and keep-out for every prop.
        verge: run-off is ground, not keep-out, so boards may stand at the road edge.

    """

    main: Site
    verge: Site


def split(site: Site | Sites) -> tuple[Site, Site]:
    """(the main site, the boards' site) of `site`; a plain site serves for both."""
    return (site.main, site.verge) if isinstance(site, Sites) else (site, site)


@dataclass
class Placement:
    """Every placed prop, per rule how many slots found no spot, and the ground they took.

    `occupied` (k, 2) holds every placed footprint's plan samples, so later stages
    (scatter) can keep clear of the props as they do of walls.
    """

    props: list[PlacedProp] = field(default_factory=list)
    skipped: dict[str, int] = field(default_factory=dict)
    occupied: np.ndarray = field(default_factory=lambda: np.zeros((0, 2)))

    def counts(self) -> dict[str, int]:
        """Placed props per rule, in first-placed order."""
        out: dict[str, int] = {}
        for prop in self.props:
            out[prop.rule] = out.get(prop.rule, 0) + 1
        return out


class _Placer:
    """Fits props one by one, growing the obstacles as it goes."""

    def __init__(
        self,
        settings: PropSettings,
        site: Site,
        footprints: dict[str, Footprint],
        verge: Site | None = None,
    ) -> None:
        """Starts with the site's walls as the only obstacles; `verge` is the boards' site."""
        self.settings = settings
        self.site = site
        self.verge = verge or site
        self.footprints = footprints
        self.obstacles = np.asarray(site.walls, dtype=np.float64).reshape(-1, 2)
        self.result = Placement()

    def fit(self, ask: Ask) -> Fitted | None:
        """The first allowed spot for `ask` against the current obstacles."""
        return first_fit(ask, self.site, self.obstacles, self.settings)

    def keep(self, prop: PlacedProp, footprints: list[Footprint]) -> None:
        """Records `prop` standing on `footprints` and adds their samples to the obstacles."""
        self.result.props.append(replace(prop, feet=tuple(footprints)))
        for footprint in footprints:
            local = footprint.samples(self.settings.sample_m)
            world = to_world(local, prop.position[None, [0, 2]], prop.yaw)[0]
            self.obstacles = np.vstack([self.obstacles, world])
            self.result.occupied = np.vstack([self.result.occupied, world])

    def skip(self, rule: str) -> None:
        """Counts a slot that found no spot."""
        self.result.skipped[rule] = self.result.skipped.get(rule, 0) + 1

    def slot(self, slot: Slot, track: Track) -> Fitted | None:
        """Fits one slot out from its road edge; records it or counts the skip."""
        frame = track.frame(slot.s, slot.side)
        direction = frame.forward if slot.facing == FACE_ONCOMING else frame.normal
        footprint = self.footprints[slot.model]
        origins, yaw = ray(frame, self.settings), yaw_of(direction)
        if slot.rule == BOARD_RULE:
            # T-107: a board stands at the edge, on run-off, in front of the barrier.
            gap = self.settings.braking_board.edge_gap_m
            fitted = first_fit(
                Ask(origins, yaw, footprint, None, gap), self.verge, self.obstacles, self.settings
            )
        else:
            fitted = self.fit(Ask(origins, yaw, footprint, frame))
        if fitted is None:
            self.skip(slot.rule)
            return None
        self.keep(
            PlacedProp(slot.rule, slot.model, fitted.position, fitted.yaw, slot.s), [footprint]
        )
        return fitted


def place_props(
    settings: PropSettings,
    track: Track,
    site: Site | Sites,
    footprints: dict[str, Footprint],
) -> Placement:
    """Every prop the rules ask for that fits on `site`; see the module doc for the order.

    Given `Sites`, braking boards fit on its verge instead (run-off is ground for them,
    T-107).

    `footprints` maps each model name to its plan rectangle. Raises KeyError naming
    a model the rules use that has no footprint.
    """
    main, verge = split(site)
    placer = _Placer(settings, main, footprints, verge)
    # Step 1: the gantry over the start line.
    place_gantry(placer, track)
    # Step 2: every slot in priority order, with cones beside each marshal post.
    width = footprints[settings.grandstand.model]
    for slot in all_slots(settings, track, width.max_x - width.min_x):
        fitted = placer.slot(slot, track)
        if fitted is not None and slot.rule == "marshal_post":
            place_cones(placer, fitted, track.frame(slot.s, slot.side), slot.s)
    # Step 3: each prop numbered within its rule in lap order.
    placer.result.props = numbered(placer.result.props, track)
    return placer.result


def numbered(props: list[PlacedProp], track: Track) -> list[PlacedProp]:
    """`props` in the same order, each with its `variant`: its rank in its rule by lap order.

    Lap order runs from the start line in the driving direction (wrapping on a
    closed track), so post 1 is the first one after the line, as on real circuits.
    Ties keep placement order.
    """

    # Step 1: distance after the start line, wrapped on a loop.
    def lap_order(prop: PlacedProp) -> float:
        after = prop.s - track.start_s
        return after % track.lap_m if track.closed else after

    # Step 2: rank within each rule.
    order = sorted(range(len(props)), key=lambda i: (props[i].rule, lap_order(props[i])))
    rank: dict[str, int] = {}
    out = list(props)
    for index in order:
        rule = props[index].rule
        out[index] = replace(props[index], variant=rank.get(rule, 0))
        rank[rule] = rank.get(rule, 0) + 1
    return out


def place_gantry(placer: _Placer, track: Track) -> None:
    """The start gantry: a leg fitted out from each edge, the span between them."""
    rule = placer.settings.gantry
    half = rule.leg_m / 2.0
    leg = Footprint(-half, half, -half, half)
    # Step 1: one leg out from each edge at the start line.
    feet = []
    for side in (LEFT, RIGHT):
        frame = track.frame(track.start_s, side)
        feet.append(placer.fit(Ask(ray(frame, placer.settings), yaw_of(frame.normal), leg, frame)))
    left, right = feet
    if left is None or right is None:
        placer.skip(GANTRY_RULE)
        return
    # Step 2: the clear span: leg centres stand `legM` outside it (library convention).
    across = left.position[[0, 2]] - right.position[[0, 2]]
    span = float(np.linalg.norm(across)) - 2.0 * rule.leg_m
    rise = abs(left.position[1] - right.position[1])
    if span > rule.max_span_m or rise > placer.settings.max_rise_m:
        placer.skip(GANTRY_RULE)
        return
    # Step 3: model +x runs right leg to left leg, so its +z points along the road.
    unit = across / np.linalg.norm(across)
    yaw = yaw_of(np.array([-unit[1], unit[0]]))
    base = (left.position + right.position) / 2.0
    # why: the model's heights are from the road; legs on lower ground reach down to it.
    ground = min(left.position[1], right.position[1])
    base[1] = max(ground, span_top(placer.site, left.position, right.position))
    drop = float(base[1] - ground)
    gantry = PlacedProp(GANTRY_RULE, rule.model, base, yaw, track.start_s, span, drop_m=drop)
    offset = span / 2.0 + rule.leg_m
    feet_local = [Footprint(x - half, x + half, -half, half) for x in (-offset, offset)]
    placer.keep(gantry, feet_local)


def span_top(site: Site, left: np.ndarray, right: np.ndarray) -> float:
    """The highest keep-out surface on the line between the two leg points, or -inf."""
    shares = np.linspace(0.0, 1.0, SPAN_PROBES)[:, None]
    line = left[None, [0, 2]] * shares + right[None, [0, 2]] * (1.0 - shares)
    heights = site.keepout.probe(line[:, 0], line[:, 1]).height
    found = heights[np.isfinite(heights)]
    return float(found.max()) if len(found) else -math.inf


def place_cones(placer: _Placer, post: Fitted, frame: Frame, s: float) -> None:
    """Up to `perPost` cones either side of a fitted marshal post, each fitted where it is.

    `frame` is the post's road frame, so cones too stay behind any barrier there.
    """
    rule = placer.settings.cone
    footprint = placer.footprints[rule.model]
    sides = (-1.0, 1.0)
    for index in range(rule.per_post):
        local = np.array([[sides[index % 2] * rule.offset_m * (1 + index // 2), 0.0]])
        spot = to_world(local, post.position[None, [0, 2]], post.yaw)[0]
        fitted = placer.fit(Ask(spot, post.yaw, footprint, frame))
        if fitted is None:
            placer.skip(CONE_RULE)
            continue
        placer.keep(PlacedProp(CONE_RULE, rule.model, fitted.position, fitted.yaw, s), [footprint])
