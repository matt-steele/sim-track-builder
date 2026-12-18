"""Placed points as markers: grid slots, pit boxes, terrain points and structures."""

from __future__ import annotations

import math
from collections.abc import Mapping
from typing import Any

import numpy as np

from stb_plus.source.records import SourceMarker, position


def ac_marker(item: Mapping[str, Any], kind: str) -> SourceMarker:
    """An `AC_*` marker (grid slot, hotlap start, pit box) facing its `forward`."""
    forward = position(item["forward"]) if "forward" in item else None
    return SourceMarker(f"{kind} {item['name']}", kind, position(item["p"]), forward, None, item)


def ac_markers(document: Mapping[str, Any]) -> list[SourceMarker]:
    """The grid slots, the hotlap start and the pit boxes."""
    grid, pit = document.get("grid", {}), document.get("pitLane", {})
    markers = [ac_marker(slot, "grid slot") for slot in grid.get("slots", [])]
    if "hotlapStart" in grid:
        markers.append(ac_marker(grid["hotlapStart"], "hotlap start"))
    return markers + [ac_marker(box, "pit box") for box in pit.get("boxes", [])]


def terrain_points(document: Mapping[str, Any]) -> list[SourceMarker]:
    """The editor's terrain hills and hollows: spheres of their radius at their height."""
    markers = []
    for point in document.get("terrain", {}).get("points", []):
        at = position([point["x"], point["heightM"], point["z"]])
        radius = float(point["radiusM"])
        name = f"terrain point {point['id']}"
        markers.append(SourceMarker(name, "terrain point", at, None, (radius,) * 3, point))
    return markers


def structure(item: Mapping[str, Any]) -> SourceMarker:
    """A placed structure as a box: centre, front direction and extents.

    `rotationDeg` turns clockwise seen from above; at 0 the front faces north, the
    width runs east-west.
    """
    turn = math.radians(float(item["rotationDeg"]))
    # Blender is x east, y north: clockwise from above is a negative turn about Z.
    forward = np.array([math.sin(turn), math.cos(turn), 0.0])
    height = float(item["heightM"])
    centre = position(item["position"]) + np.array([0.0, 0.0, height / 2.0])
    size = (float(item["widthM"]), float(item["depthM"]), height)
    return SourceMarker(f"structure {item['id']}", "structure", centre, forward, size, item)


def structures(document: Mapping[str, Any]) -> list[SourceMarker]:
    """Every placed structure."""
    return [structure(item) for item in document.get("structures", [])]
