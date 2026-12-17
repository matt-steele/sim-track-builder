"""Where each rule wants a prop: a distance, a side and which way it faces.

A slot is only a wish: fitting (`stb_plus.props.fit`) then probes the built ground
outwards from the road edge for the first spot the prop's whole footprint may
stand on. Slots come in priority order, because a fitted prop keeps the ground it
stands on and later slots must find room round it. Rules follow
docs/reference/TRACKSIDE.md section 5.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.props.config import BoardRule, PropSettings
from stb_plus.props.track import LEFT, RIGHT, Corner, Track, opposite, outside

BOARD_RULE = "braking_board"
"""The braking boards' rule name, also their placement's tag."""
FACE_ROAD = "road"
"""The prop's front (-z) faces the road edge: posts, hoardings, Tecpro, poles, stands."""
FACE_ONCOMING = "oncoming"
"""The prop's front faces cars driving towards it: braking boards."""


@dataclass(frozen=True)
class Slot:
    """One prop a rule asks for.

    Attributes:
        rule: the rule's name (also the placement's tag).
        model: the library model to stand there.
        s: centreline distance, metres.
        side: LEFT or RIGHT of the road.
        facing: FACE_ROAD or FACE_ONCOMING.

    """

    rule: str
    model: str
    s: float
    side: str
    facing: str = FACE_ROAD


def every(start: float, end: float, spacing: float) -> list[float]:
    """Distances from `start` to `end` (inclusive) every `spacing`; none for spacing <= 0."""
    if spacing <= 0 or end < start:
        return []
    return [float(v) for v in np.arange(start, end + 1e-9, spacing)]


def board_distances(rule: BoardRule, corner: Corner, lap_m: float) -> list[float]:
    """The countdown before `corner`, longest first; empty when it gets no boards.

    Real circuits put boards only where drivers brake hard: a slow corner at the end
    of a straight long enough for a countdown, never a lone board.
    """
    # Step 1: only corners sharp and slow enough to brake for.
    radius = corner.radius_m(lap_m)
    if corner.turn_deg < rule.min_turn_deg or radius > rule.max_radius_m:
        return []
    # Step 2: the boards that fit on the straight, plus the hairpin's short board.
    wanted = list(rule.distances_m)
    if radius <= rule.hairpin_radius_m:
        wanted.append(rule.hairpin_distance_m)
    fits = [d for d in sorted(set(wanted), reverse=True) if d + rule.margin_m <= corner.approach_m]
    return fits if len(fits) >= rule.min_boards else []


def board_slots(settings: PropSettings, track: Track) -> list[Slot]:
    """Braking boards before every braking corner, each its distance before the turn-in."""
    rule = settings.braking_board
    slots = []
    for corner in track.corners:
        for distance in board_distances(rule, corner, track.lap_m):
            model = rule.model_format.format(int(distance))
            s = track.wrap(corner.start - distance)
            slots.append(Slot(BOARD_RULE, model, s, outside(corner.direction), FACE_ONCOMING))
    return slots


def marshal_slots(settings: PropSettings, track: Track) -> list[Slot]:
    """Marshal posts every `spacingM` round the lap, on the outside of the corner ahead.

    With no corner within `cornerLookM` ahead, posts alternate sides.
    """
    rule = settings.marshal_post
    length = track.lap_m if track.closed else track.gap(track.s[0], track.s[-1])
    slots = []
    for index, offset in enumerate(every(rule.spacing_m / 2.0, length, rule.spacing_m)):
        s = track.wrap(track.start_s + offset)
        ahead = [c for c in track.corners if c.turn_deg >= settings.kink_deg]
        ahead = sorted(
            (c for c in ahead if track.gap(s, c.start) <= rule.corner_look_m),
            key=lambda c: track.gap(s, c.start),
        )
        side = outside(ahead[0].direction) if ahead else (LEFT, RIGHT)[index % 2]
        slots.append(Slot("marshal_post", rule.model, s, side))
    return slots


def grandstand_slots(settings: PropSettings, track: Track, width_m: float) -> list[Slot]:
    """Grandstand modules `width_m` wide, centred on the start line, on the main straight.

    They stand opposite the pit lane, so spectators look across the track at the pits.
    """
    rule = settings.grandstand
    pitch = width_m + rule.gap_m
    offsets = (np.arange(rule.count) - (rule.count - 1) / 2.0) * pitch
    side = opposite(track.pit_side)
    spots = [track.wrap(track.start_s + float(o)) for o in offsets]
    return [Slot("grandstand", rule.model, s, side) for s in spots if track.on_main(s)]


def pole_slots(settings: PropSettings, track: Track) -> list[Slot]:
    """Light and camera poles every `spacingM` along the main straight, on the pit side."""
    rule = settings.light_pole
    low, high = track.main
    length = track.gap(low, high)
    spots = every(rule.spacing_m / 2.0, length, rule.spacing_m)
    return [Slot("light_pole", rule.model, track.wrap(low + o), track.pit_side) for o in spots]


def tecpro_slots(settings: PropSettings, track: Track) -> list[Slot]:
    """A Tecpro run on the outside at the entry of every fast corner."""
    rule = settings.tecpro
    return [
        Slot("tecpro", rule.model, c.start, outside(c.direction))
        for c in track.corners
        if c.turn_deg >= rule.min_turn_deg and c.approach_m >= rule.min_approach_m
    ]


def hoarding_slots(settings: PropSettings, track: Track) -> list[Slot]:
    """Hoardings round the outside of every corner turning `minTurnDeg` or more."""
    rule = settings.hoarding
    slots = []
    for corner in track.corners:
        if corner.turn_deg < rule.min_turn_deg:
            continue
        middle = corner.start + track.gap(corner.start, corner.end) / 2.0
        for index in range(rule.count):
            s = track.wrap(middle + index * rule.spacing_m)
            slots.append(Slot("hoarding", rule.model, s, outside(corner.direction)))
    return slots


def all_slots(settings: PropSettings, track: Track, grandstand_width_m: float) -> list[Slot]:
    """Every rule's slots in priority order (boards first: drivers brake by them)."""
    return [
        *board_slots(settings, track),
        *marshal_slots(settings, track),
        *grandstand_slots(settings, track, grandstand_width_m),
        *tecpro_slots(settings, track),
        *hoarding_slots(settings, track),
        *pole_slots(settings, track),
    ]
