"""The centreline and everything placed along it as curves: elements, kerbs, walls, bands.

Items placed by distance (`sRange`) follow the centreline samples in that range, at the
road edge on their side (plus a wall's offset, or a tree band's distance from the road),
wrapping past the start line on a closed track.
"""

from __future__ import annotations

from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from typing import Any

import numpy as np

from stb_plus.source.records import SourceCurve, positions, without

UP = np.array([0.0, 1.0, 0.0])
"""kn5 up."""

SAMPLE_ARRAYS = ("s", "p", "forward", "side", "halfWidthLeft", "halfWidthRight", "crossSlope")
"""Centreline sample fields stored as per-point attributes."""


@dataclass(frozen=True)
class Centreline:
    """The document's centreline samples as arrays (kn5 frame)."""

    s: np.ndarray
    p: np.ndarray
    forward: np.ndarray
    side: np.ndarray
    half_left: np.ndarray
    half_right: np.ndarray
    cross_slope: np.ndarray
    elements: tuple[str, ...]
    closed: bool


def level_sides(samples: Sequence[Mapping[str, Any]], forward: np.ndarray) -> np.ndarray:
    """Unit left vectors, level: each `side`, else UP x forward, with its height dropped.

    Matches the road build's left vector, so an edge sits a road half width out in
    plan on a banked or sloping sample instead of drifting in by the bank's cosine.
    """
    derived = np.cross(UP, forward)
    side = np.array(
        [sample.get("side", derived[i]) for i, sample in enumerate(samples)], dtype=np.float64
    ).reshape(-1, 3)
    side[:, 1] = 0.0
    return np.asarray(side / np.linalg.norm(side, axis=1, keepdims=True))


def centreline(document: Mapping[str, Any]) -> Centreline:
    """The samples as arrays; `side` is level and unit length (see `level_sides`)."""
    samples = document["centreline"]["samples"]
    forward = np.array([sample["forward"] for sample in samples], dtype=np.float64)
    side = level_sides(samples, forward)
    return Centreline(
        s=np.array([sample["s"] for sample in samples], dtype=np.float64),
        p=np.array([sample["p"] for sample in samples], dtype=np.float64),
        forward=forward,
        side=side,
        half_left=np.array([sample["halfWidthLeft"] for sample in samples]),
        half_right=np.array([sample["halfWidthRight"] for sample in samples]),
        cross_slope=np.array([sample.get("crossSlope", 0.0) for sample in samples]),
        elements=tuple(str(sample.get("element", "")) for sample in samples),
        closed=bool(document["meta"].get("closed", False)),
    )


def centreline_curve(line: Centreline, document: Mapping[str, Any]) -> SourceCurve:
    """The centreline with its widths, banking, distance, frame and element per point."""
    ids = [str(element["id"]) for element in document.get("elements", [])]
    index = np.array([ids.index(e) if e in ids else -1 for e in line.elements], dtype=np.int32)
    samples = document["centreline"]["samples"]
    profiles = [sample.get("profile", []) for sample in samples]
    record = without(document["centreline"], "samples") | {
        "profileCounts": [len(profile) for profile in profiles],
        "profileU": [float(point["u"]) for profile in profiles for point in profile],
        "profileH": [float(point["h"]) for profile in profiles for point in profile],
    }
    attributes = {
        "s": line.s,
        "half_width_left": line.half_left,
        "half_width_right": line.half_right,
        "cross_slope": line.cross_slope,
        "forward": positions(line.forward),
        "side": positions(line.side),
        "element": index,
    }
    return SourceCurve(
        "centreline", "centreline", positions(line.p), line.closed, attributes, record
    )


def span(line: Centreline, s_range: Sequence[float]) -> np.ndarray:
    """Sample indices from `s_range[0]` to `s_range[1]`, past the start line if it wraps."""
    start, end = float(s_range[0]), float(s_range[1])
    if start <= end:
        return np.flatnonzero((line.s >= start) & (line.s <= end))
    return np.concatenate([np.flatnonzero(line.s >= start), np.flatnonzero(line.s <= end)])


def element_span(line: Centreline, element: Mapping[str, Any]) -> np.ndarray:
    """An element's samples: by its `sRange`, else by the samples tagged with its id."""
    if "sRange" in element:
        return span(line, element["sRange"])
    tagged = np.flatnonzero(np.array(line.elements) == str(element["id"]))
    gaps = np.flatnonzero(np.diff(tagged) > 1)
    # why: an element across the start line is tagged at both ends of the lap.
    return np.roll(tagged, -int(gaps[0]) - 1) if len(gaps) else tagged


def edge(line: Centreline, picked: np.ndarray, side: str, beyond_m: float) -> np.ndarray:
    """kn5 points at the road edge on `side`, `beyond_m` further out, for `picked` samples."""
    left = side == "left"
    half = (line.half_left if left else line.half_right)[picked] + beyond_m
    sign = 1.0 if left else -1.0
    return np.asarray(line.p[picked] + line.side[picked] * (sign * half)[:, None])


def along(line: Centreline, item: Mapping[str, Any], kind: str, beyond_m: float) -> SourceCurve:
    """An item placed by `sRange` and `side` as a curve at the edge, with `s` per point."""
    # why: an item with no range runs the whole lap.
    picked = span(line, item["sRange"]) if "sRange" in item else np.arange(len(line.s))
    points = edge(line, picked, str(item.get("side", "left")), beyond_m)
    name = f"{kind} {item['id']}"
    return SourceCurve(name, kind, positions(points), False, {"s": line.s[picked]}, dict(item))


def placed_curves(document: Mapping[str, Any], line: Centreline) -> list[SourceCurve]:
    """Elements, kerbs, walls and tree bands as curves, each with its document item."""
    curves = []
    for element in document.get("elements", []):
        picked = element_span(line, element)
        curves.append(
            SourceCurve(
                f"element {element['id']}",
                "element",
                positions(line.p[picked]),
                False,
                {"s": line.s[picked]},
                dict(element),
            )
        )
    curves += [along(line, kerb, "kerb", 0.0) for kerb in document.get("kerbs", [])]
    walls = document.get("walls", [])
    curves += [along(line, wall, "wall", float(wall.get("offsetM", 0.0))) for wall in walls]
    bands = document.get("scenery", [])
    curves += [along(line, band, "tree band", float(band.get("fromRoadM", 0.0))) for band in bands]
    return curves
