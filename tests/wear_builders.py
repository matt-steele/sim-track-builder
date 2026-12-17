"""Shared builders for the road wear tests: a circular lap and its racing line."""

import numpy as np

from stb_plus.build import road_grid
from stb_plus.core import AiLine

RADIUS = 60.0
HALF_WIDTH = 6.0
LINE_POINTS = 360


def circle_document(*, count=180, radius=RADIUS, left_turn=True):
    """A closed circular lap at y = 1, turning left (or right), 12 m wide."""
    sign = -1.0 if left_turn else 1.0
    theta = np.linspace(0.0, 2.0 * np.pi, count, endpoint=False)
    samples = []
    for i, t in enumerate(theta):
        p = [radius * np.cos(t), 1.0, sign * radius * np.sin(t)]
        forward = [-np.sin(t), 0.0, sign * np.cos(t)]
        samples.append(
            {
                "s": float(i * 2.0 * np.pi * radius / count),
                "p": p,
                "forward": forward,
                "halfWidthLeft": HALF_WIDTH,
                "halfWidthRight": HALF_WIDTH,
            }
        )
    return {"meta": {"closed": True}, "centreline": {"samples": samples}}


def circle_grid(**kwargs):
    """The road grid of `circle_document` (design heights; flat)."""
    return road_grid(circle_document(**kwargs))


def circle_line(*, speed=20.0, offset=0.0, left_turn=True, speeds=None):
    """An AI line round the circle, `offset` metres outward of the middle, at `speed`."""
    sign = -1.0 if left_turn else 1.0
    count = LINE_POINTS
    theta = np.linspace(0.0, 2.0 * np.pi, count, endpoint=False)
    r = RADIUS + offset
    positions = np.stack([r * np.cos(theta), np.ones(count), sign * r * np.sin(theta)], axis=1)
    detail = np.zeros((count, 18))
    detail[:, 0] = speed if speeds is None else speeds
    distances = theta * r
    return AiLine(positions, distances, detail)
