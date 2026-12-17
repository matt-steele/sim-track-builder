"""Prop placement rules: one JSON file, loaded and checked (T-57, FR-25).

Every spacing, offset and threshold placement uses comes from `props/placement.json`
(no hard-coded values). The file is untrusted input: unknown or missing keys, wrong
types and negative numbers are refused with a PropsConfigError naming the field.
Each rule is a frozen dataclass whose snake_case fields are the file's camelCase keys.
"""

from __future__ import annotations

import json
from dataclasses import dataclass, fields
from pathlib import Path
from typing import Any

PLACEMENT_FILE = Path(__file__).resolve().parents[3] / "props" / "placement.json"
"""The repository's placement rules."""


class PropsConfigError(ValueError):
    """The placement file is not valid JSON or breaks a rule."""


@dataclass(frozen=True)
class GantryRule:
    """The start gantry over the start line: leg size and the widest span allowed."""

    model: str
    leg_m: float
    max_span_m: float


@dataclass(frozen=True)
class BoardRule:
    """Braking boards before slow corners, counting down to the corner's turn-in (T-91).

    A corner gets boards when it turns `min_turn_deg` or more on a radius of at most
    `max_radius_m` (a corner drivers brake for), and its straight holds at least
    `min_boards` of `distances_m` with `margin_m` to spare (a countdown is never one
    lone board). Corners of at most `hairpin_radius_m` add a `hairpin_distance_m`
    board. The output check fails a board more than `tolerance_m` from its distance.

    Boards stand where real ones do (T-107): `edge_gap_m` from the road edge, on run-off if
    that is what lies there, and not behind the first barrier. The check takes a board back
    onto the road only within `match_window_m` of its slot (T-101), so a section running
    beside it is never mistaken for its own.
    """

    model_format: str
    distances_m: tuple[float, ...]
    min_turn_deg: float
    margin_m: float
    max_radius_m: float
    min_boards: int
    hairpin_radius_m: float
    hairpin_distance_m: float
    tolerance_m: float
    edge_gap_m: float
    match_window_m: float


@dataclass(frozen=True)
class MarshalRule:
    """Marshal posts round the lap, on the outside of the next corner within `corner_look_m`."""

    model: str
    spacing_m: float
    corner_look_m: float


@dataclass(frozen=True)
class ConeRule:
    """Cones beside each marshal post, `offset_m` to its sides."""

    model: str
    per_post: int
    offset_m: float


@dataclass(frozen=True)
class GrandstandRule:
    """Grandstand modules along the main straight, opposite the pit lane."""

    model: str
    count: int
    gap_m: float


@dataclass(frozen=True)
class TecproRule:
    """A Tecpro run at the entry of fast corners (long approach, sharp turn)."""

    model: str
    min_turn_deg: float
    min_approach_m: float


@dataclass(frozen=True)
class HoardingRule:
    """Hoardings round the outside of corners, from the corner's middle on."""

    model: str
    min_turn_deg: float
    count: int
    spacing_m: float


@dataclass(frozen=True)
class PoleRule:
    """Light and camera poles along the main straight, on the pit side."""

    model: str
    spacing_m: float


@dataclass(frozen=True)
class ShadowRule:
    """Soft contact shadows on the ground under each prop (T-60).

    `contact_m`: model parts up to this height count as touching the ground. The
    shadow reaches `margin_ratio` of the contact's shorter side past it, clamped to
    `min_margin_m`..`max_margin_m`; it floats `lift_m` over the probed ground, with
    vertices at most `step_m` apart. `material` is the catalogue material it draws with.
    """

    material: str
    contact_m: float
    margin_ratio: float
    min_margin_m: float
    max_margin_m: float
    lift_m: float
    step_m: float


@dataclass(frozen=True)
class PropSettings:
    """Every placement rule and the shared limits (metres, degrees)."""

    note: str
    clearance_m: float
    edge_gap_m: float
    search_step_m: float
    search_max_m: float
    sample_m: float
    max_rise_m: float
    kink_deg: float
    chunk_m: float
    overhead_m: float
    gantry: GantryRule
    braking_board: BoardRule
    marshal_post: MarshalRule
    cone: ConeRule
    grandstand: GrandstandRule
    tecpro: TecproRule
    hoarding: HoardingRule
    light_pole: PoleRule
    contact_shadow: ShadowRule


def camel(name: str) -> str:
    """The camelCase JSON key of a snake_case field name."""
    head, *rest = name.split("_")
    return head + "".join(part.capitalize() for part in rest)


def parse(cls: type, raw: object, where: str) -> Any:
    """An instance of dataclass `cls` from parsed JSON; PropsConfigError for a bad field."""
    # Step 1: exactly the dataclass's keys.
    if not isinstance(raw, dict):
        raise PropsConfigError(f"{where} must be a JSON object")
    known = {camel(f.name): f for f in fields(cls)}
    missing, unknown = sorted(known.keys() - raw.keys()), sorted(raw.keys() - known.keys())
    if missing or unknown:
        raise PropsConfigError(f"{where}: missing {missing}, unknown {unknown}")
    # Step 2: each value by its field's type; nested rules recurse.
    values = {}
    for key, spec in known.items():
        values[spec.name] = value_of(spec.type, raw[key], f"{where}.{key}")
    return cls(**values)


def value_of(kind: Any, value: object, where: str) -> Any:
    """`value` checked as type `kind` (a name: str, float, int, a float tuple or a rule)."""
    if kind == "str":
        if not isinstance(value, str) or not value:
            raise PropsConfigError(f"{where} must be a non-empty string")
        return value
    if kind in ("float", "int"):
        return number(value, where, whole=kind == "int")
    if kind == "tuple[float, ...]":
        if not isinstance(value, list) or not value:
            raise PropsConfigError(f"{where} must be a non-empty list of numbers")
        return tuple(number(item, where) for item in value)
    return parse(RULES[kind], value, where)


def number(value: object, where: str, whole: bool = False) -> Any:
    """`value` as a float (an int when `whole`) of 0 or more; PropsConfigError otherwise."""
    kinds = (int,) if whole else (int, float)
    if isinstance(value, bool) or not isinstance(value, kinds) or value < 0:
        raise PropsConfigError(f"{where} must be a {'whole ' if whole else ''}number >= 0")
    return int(value) if whole else float(value)


RULES: dict[str, type] = {
    cls.__name__: cls
    for cls in (
        GantryRule,
        BoardRule,
        MarshalRule,
        ConeRule,
        GrandstandRule,
        TecproRule,
        HoardingRule,
        PoleRule,
        ShadowRule,
    )
}
"""Rule dataclasses by name, for nested parsing."""


def load_settings(path: Path = PLACEMENT_FILE) -> PropSettings:
    """Reads and checks the placement file; PropsConfigError for bad JSON or content."""
    try:
        raw = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        raise PropsConfigError(f"{path.name}: {error}") from error
    settings: PropSettings = parse(PropSettings, raw, path.name)
    if min(settings.search_step_m, settings.sample_m, settings.contact_shadow.step_m) <= 0:
        raise PropsConfigError(
            f"{path.name}: searchStepM, sampleM and contactShadow.stepM must be above 0"
        )
    return settings
