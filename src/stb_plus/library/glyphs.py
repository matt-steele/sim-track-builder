"""Stroke digits for generated signs: each digit a few polylines, drawn as thick anti-aliased lines.

Own work, so signs need no font file or licence. A digit lives in a box 0.6 wide and
1 tall (x right, y down, both in digit heights); `draw_text` scales and places a
string of digits on an image and returns the coverage (0 to 1) of every pixel.
"""

from __future__ import annotations

from itertools import pairwise

import numpy as np

DIGIT_WIDTH = 0.6
"""Width of one digit's box, in digit heights."""
DIGIT_GAP = 0.18
"""Space between neighbouring digits, in digit heights."""
ARC_POINTS = 32
"""Points per arc when an arc is flattened into a polyline."""


def arc(
    centre: tuple[float, float], radii: tuple[float, float], turn: tuple[float, float]
) -> list[tuple[float, float]]:
    """Points along an elliptic arc from angle `turn[0]` to `turn[1]` (degrees, 0 = +x, y down)."""
    angles = np.radians(np.linspace(turn[0], turn[1], ARC_POINTS))
    return [(centre[0] + radii[0] * np.cos(a), centre[1] + radii[1] * np.sin(a)) for a in angles]


DIGITS: dict[str, list[list[tuple[float, float]]]] = {
    "0": [arc((0.3, 0.5), (0.25, 0.46), (0, 360))],
    "1": [[(0.12, 0.2), (0.34, 0.04), (0.34, 0.96)]],
    "2": [[*arc((0.3, 0.29), (0.24, 0.24), (195, 375)), (0.06, 0.96), (0.56, 0.96)]],
    "3": [arc((0.29, 0.27), (0.22, 0.22), (200, 450)), arc((0.29, 0.72), (0.25, 0.24), (270, 520))],
    "4": [[(0.44, 0.96), (0.44, 0.04), (0.04, 0.7), (0.58, 0.7)]],
    "5": [[(0.54, 0.04), (0.12, 0.04), (0.08, 0.46), *arc((0.3, 0.68), (0.25, 0.27), (235, 495))]],
    "6": [arc((0.3, 0.68), (0.25, 0.28), (0, 360)), [(0.06, 0.62), (0.2, 0.25), (0.42, 0.04)]],
    "7": [[(0.04, 0.04), (0.56, 0.04), (0.22, 0.96)]],
    "8": [arc((0.3, 0.27), (0.21, 0.23), (0, 360)), arc((0.3, 0.73), (0.25, 0.23), (0, 360))],
    "9": [arc((0.3, 0.32), (0.25, 0.28), (0, 360)), [(0.54, 0.38), (0.4, 0.75), (0.18, 0.96)]],
}
"""Each digit's polylines in its box."""


def text_width(text: str) -> float:
    """Width of `text` in digit heights."""
    return len(text) * DIGIT_WIDTH + max(len(text) - 1, 0) * DIGIT_GAP


def draw_text(
    shape: tuple[int, int], text: str, box: tuple[float, float, float], stroke: float
) -> np.ndarray:
    """Coverage (h, w) float of digits `text` drawn on an image of `shape` (h, w).

    `box` is (centre x, centre y, digit height) in pixels; `stroke` is the line width
    as a share of the digit height. Raises KeyError for a character with no glyph.
    """
    # Step 1: every stroke segment in pixels, digits laid out left to right.
    cx, cy, height = box
    left = cx - text_width(text) * height / 2.0
    segments = []
    for index, char in enumerate(text):
        x0 = left + index * (DIGIT_WIDTH + DIGIT_GAP) * height
        for line in DIGITS[char]:
            points = np.array(line) * height + [x0, cy - height / 2.0]
            segments += list(pairwise(points))
    # Step 2: distance from each pixel centre to the nearest segment, then a soft edge.
    rows, cols = np.mgrid[0 : shape[0], 0 : shape[1]] + 0.5
    nearest = np.full(shape, np.inf)
    for start, end in segments:
        nearest = np.minimum(nearest, _segment_distance(cols, rows, start, end))
    coverage: np.ndarray = np.clip(stroke * height / 2.0 - nearest + 0.5, 0.0, 1.0)
    return coverage


def _segment_distance(
    x: np.ndarray, y: np.ndarray, start: np.ndarray, end: np.ndarray
) -> np.ndarray:
    """Distance from points (x, y) to the segment from `start` to `end`."""
    direction = end - start
    length2 = float(direction @ direction) or 1.0
    t = np.clip(((x - start[0]) * direction[0] + (y - start[1]) * direction[1]) / length2, 0.0, 1.0)
    return np.asarray(
        np.hypot(x - (start[0] + t * direction[0]), y - (start[1] + t * direction[1]))
    )
