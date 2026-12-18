"""The other curves: racing line, pit lane path, areas, terrain curves and timing gates."""

from __future__ import annotations

from collections.abc import Mapping
from typing import Any

import numpy as np

from stb_plus.source.records import SourceCurve, positions, without

LOADS = {"speedMs": "speed_ms", "lateralG": "lateral_g", "longitudinalG": "longitudinal_g"}
"""Racing line arrays and the attribute each becomes."""


def racing_line(document: Mapping[str, Any]) -> list[SourceCurve]:
    """The racing line with speed and g per point (none when the document has none)."""
    line = document.get("racingLine")
    if not line:
        return []
    attributes = {name: np.asarray(line[key], dtype=np.float64) for key, name in LOADS.items()}
    record = without(line, "positionsM", *LOADS)
    points = positions(line["positionsM"])
    closed = bool(line.get("closed", False))
    return [SourceCurve("racing line", "racing line", points, closed, attributes, record)]


def pit_path(document: Mapping[str, Any]) -> list[SourceCurve]:
    """The pit lane path with its half widths per point (none without a pit lane)."""
    path = document.get("pitLane", {}).get("path", [])
    if not path:
        return []
    attributes = {
        "half_width_left": np.array([sample.get("halfWidthLeft", 0.0) for sample in path]),
        "half_width_right": np.array([sample.get("halfWidthRight", 0.0) for sample in path]),
        "forward": positions([sample["forward"] for sample in path]),
    }
    record = without(document["pitLane"], "path", "boxes")
    points = positions([sample["p"] for sample in path])
    return [SourceCurve("pit lane", "pit lane", points, False, attributes, record)]


def areas(document: Mapping[str, Any]) -> list[SourceCurve]:
    """Each area's resolved outer edge (closed) and its seam with the road (open)."""
    curves = []
    for area in document.get("areas", []):
        resolved = area.get("resolved", {})
        record = without(area, "resolved")
        outer = positions(resolved.get("outer", [p["p"] for p in area.get("outline", [])]))
        curves.append(SourceCurve(f"area {area['id']}", "area", outer, True, {}, record))
        if resolved.get("seam"):
            seam = positions(resolved["seam"])
            name = f"area seam {area['id']}"
            curves.append(SourceCurve(name, "area seam", seam, False, {}, {"id": area["id"]}))
    return curves


def terrain_curves(document: Mapping[str, Any]) -> list[SourceCurve]:
    """The editor's terrain ridges and valleys: plan points lifted to their heights."""
    curves = []
    for curve in document.get("terrain", {}).get("curves", []):
        points = [[p["x"], p["heightM"], p["z"]] for p in curve["points"]]
        record = dict(curve)
        name = f"terrain curve {curve['id']}"
        curves.append(SourceCurve(name, "terrain curve", positions(points), False, {}, record))
    return curves


def timing_gates(document: Mapping[str, Any]) -> list[SourceCurve]:
    """Each timing gate as a two-point line, left end first."""
    gates = document.get("timing", {}).get("gates", [])
    return [
        SourceCurve(
            f"timing gate {gate['index']}",
            "timing gate",
            positions([gate["left"], gate["right"]]),
            False,
            {},
            dict(gate),
        )
        for gate in gates
    ]
