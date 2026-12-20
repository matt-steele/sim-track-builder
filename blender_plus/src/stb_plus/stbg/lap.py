"""The lap data of a handoff: racing line, timing gates, spawns and lighting.

All of it reads the editor's document (the same one the kn5 was built from), except the
racing line's frames, which the build lays on the finished road (`LineFrames`). Lap data
is by distance along the racing line (`stbg` spec, Distance along the lap), never by a
world position alone.
"""

from __future__ import annotations

from typing import Any

import numpy as np

from stb_plus.build import LineFrames
from stb_plus.stbg.constants import (
    DEFAULT_LATITUDE_DEG,
    DEFAULT_START_TIME_H,
    FOG_COLOR,
    GATE_SECTOR,
    GATE_START,
    HAZE_TO_FOG_DENSITY,
    SPAWN_GRID,
    SPAWN_HOTLAP,
    SPAWN_PIT,
)

DEFAULT_EXPOSURE_EV = 0.0
"""Exposure compensation in stops when the look settings do not set one."""
LEVEL = np.array([0.0, 1.0, 0.0])
"""Up vector of a frame with no road under it."""
MIN_STEP_M = 1e-9
"""Samples closer than this along the line are one sample."""
GATE_START_INDEX = 0
"""Index of the start line among the document's timing gates."""


def level_frames(document: dict[str, Any]) -> LineFrames:
    """Frames straight from the document's racing line points: level, no road under them.

    Used when the build has no road to lay them on. Raises ValueError when the document
    has no racing line.
    """
    line = document.get("racingLine") or {}
    points = np.asarray(line.get("positionsM", []), dtype=np.float64).reshape(-1, 3)
    if len(points) < 2:
        raise ValueError("the document has no racing line to take frames from")
    closed = bool(line.get("closed", document["meta"]["closed"]))
    step = np.roll(points, -1, axis=0) - points
    if not closed:
        # why: an open line has nothing past its last point; it keeps the last step's heading.
        step[-1] = step[-2]
    length = np.maximum(np.linalg.norm(step, axis=1, keepdims=True), MIN_STEP_M)
    s = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(points, axis=0), axis=1))]
    count = len(points)
    return LineFrames(
        s,
        points,
        step / length,
        np.tile(LEVEL, (count, 1)),
        np.zeros(count, bool),
        "document",
        closed,
    )


def racing_line(frames: LineFrames) -> dict[str, Any]:
    """The manifest racing line: samples with distance, position, forward and up."""
    keep = np.r_[True, np.diff(frames.s) > MIN_STEP_M]
    s = frames.s[keep]
    samples = [
        {
            "distance_m": float(d),
            "position": [float(v) for v in p],
            "forward": [float(v) for v in f],
            "up": [float(v) for v in u],
        }
        for d, p, f, u in zip(
            s, frames.position[keep], frames.forward[keep], frames.up[keep], strict=True
        )
    ]
    spacing = float(np.mean(np.diff(s))) if len(s) > 1 else 0.0
    return {"spacing_m": spacing, "samples": samples}


def _distance_of(point: np.ndarray, frames: LineFrames) -> float:
    """Distance along the line of the sample nearest `point` in the ground plane."""
    flat = frames.position[:, [0, 2]] - point[[0, 2]]
    return float(frames.s[int(np.argmin(np.einsum("ij,ij->i", flat, flat)))])


def timing(document: dict[str, Any], frames: LineFrames) -> dict[str, Any]:
    """The timing gates: the start line at distance 0, the others where the line passes them."""
    gates = []
    for gate in document.get("timing", {}).get("gates", []):
        left, right = np.asarray(gate["left"], float), np.asarray(gate["right"], float)
        first = int(gate["index"]) == GATE_START_INDEX
        distance = 0.0 if first else _distance_of((left + right) / 2, frames)
        gates.append(
            {
                "id": GATE_START
                if first
                else str(gate.get("id") or f"{GATE_SECTOR}_{gate['index']}"),
                "kind": GATE_START if first else GATE_SECTOR,
                "distance_m": distance,
                "left": [float(v) for v in left],
                "right": [float(v) for v in right],
            }
        )
    return {"gates": gates}


def spawns(document: dict[str, Any]) -> list[dict[str, Any]]:
    """Grid slots, pit boxes and the hot-lap start, each with its position and heading."""
    grid = document.get("grid", {})
    out = []
    for kind, items in (
        (SPAWN_GRID, grid.get("slots", [])),
        (SPAWN_PIT, document.get("pitLane", {}).get("boxes", [])),
        (SPAWN_HOTLAP, [grid["hotlapStart"]] if "hotlapStart" in grid else []),
    ):
        for index, item in enumerate(items):
            out.append(
                {
                    "kind": kind,
                    "index": index,
                    "position": [float(v) for v in item["p"]],
                    "forward": [float(v) for v in item["forward"]],
                }
            )
    return out


def lighting(document: dict[str, Any]) -> dict[str, Any]:
    """The sky the document asks for: time of day, latitude and haze."""
    sky = document.get("sky", {})
    # The environment's look settings (`look.post`): exposure is a top-level field of the
    # manifest's lighting block, the rest passes through as `post`.
    post = dict(document.get("look", {}).get("post", {}))
    exposure_ev = float(post.pop("exposure_ev", DEFAULT_EXPOSURE_EV))
    lit: dict[str, Any] = {
        "time_of_day": "dynamic",
        "start_time_h": float(sky.get("timeH", DEFAULT_START_TIME_H)),
        "latitude_deg": float(sky.get("location", {}).get("latitudeDeg", DEFAULT_LATITUDE_DEG)),
        "sky": {"kind": "procedural", "hdri": None},
        "fog": {"density": float(sky.get("haze", 0.0)) * HAZE_TO_FOG_DENSITY, "color": FOG_COLOR},
        "exposure_ev": exposure_ev,
        "gi_mode": "sdfgi",
    }
    if post:
        lit["post"] = post
    # `look.fog` overrides the haze-derived fog colour and density (a sandy desert horizon).
    lit["fog"].update(document.get("look", {}).get("fog", {}))
    water = document.get("look", {}).get("water")
    if water:
        lit["water"] = dict(water)
    # `look.ground` tunes the ground shader for the whole environment (tint, horizon colour,
    # strata).
    ground = document.get("look", {}).get("ground")
    if ground:
        lit["ground"] = dict(ground)
    return lit
