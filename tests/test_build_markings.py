"""Painted line layout (Painted lines slice, T-56; FR-9): stripes in road places."""

import json
from pathlib import Path

import numpy as np
import pytest

from stb_plus.build import road_grid
from stb_plus.build.markings import (
    BLEND_DASH_M,
    BLEND_LINE_WIDTH_M,
    EDGE_LINE_WIDTH_M,
    FULL_WIDTH,
    GRID_BAR,
    GRID_FRONT_M,
    LAUNCH,
    START_LINE_WIDTH_M,
    Stripe,
    box_stripes,
    edge_lines,
    grid_boxes,
    launch_stripes,
    pit_joins,
    road_frame,
    road_markings,
    start_line,
)
from wear_builders import HALF_WIDTH, RADIUS, circle_document

PACKET = Path(__file__).resolve().parents[1] / "contract" / "fixtures" / "cholla_ridge_r2"


def straight_document(length=200.0, step=2.0, closed=False):
    """A straight road along -x at y = 1, 12 m wide (left is +z), like Cholla's main straight."""
    count = int(length / step) + 1
    samples = [
        {
            "s": i * step,
            "p": [-i * step, 1.0, 0.0],
            "forward": [-1.0, 0.0, 0.0],
            "halfWidthLeft": HALF_WIDTH,
            "halfWidthRight": HALF_WIDTH,
        }
        for i in range(count)
    ]
    return {"meta": {"closed": closed}, "centreline": {"samples": samples}}


def point(s, x, y=1.0):
    """The world point `s` along the straight road and `x` from its right edge."""
    return [-s, y, x - HALF_WIDTH]


def test_road_frame_places_points_along_and_across():
    frame = road_frame(road_grid(straight_document()))
    s, x, rise = frame.places(np.array([point(50.3, 2.0), point(120.0, 11.5, y=3.0)]))
    assert s.tolist() == pytest.approx([50.3, 120.0])
    assert x.tolist() == pytest.approx([2.0, 11.5])
    assert rise.tolist() == pytest.approx([0.0, 2.0])
    assert frame.width == pytest.approx(np.full(len(frame.width), 2 * HALF_WIDTH))


def test_road_frame_on_a_lap_closes_at_the_lap_length():
    grid = road_grid(circle_document())
    frame = road_frame(grid)
    assert len(frame.s) == grid.shape[0] + 1
    assert frame.s[-1] == pytest.approx(2 * np.pi * RADIUS, rel=1e-3)
    assert np.allclose(np.linalg.norm(frame.forward, axis=1), 1.0)


def test_edge_lines_are_solid_except_where_the_pit_joins():
    stripes = edge_lines((0.0, 100.0), {False: [(20.0, 30.0)], True: []})
    right = [s for s in stripes if not s.from_left]
    assert [(s.s0, s.s1, s.dash) for s in right] == [
        (0.0, 20.0, None),
        (20.0, 30.0, BLEND_DASH_M),
        (30.0, 100.0, None),
    ]
    assert right[1].x1 == BLEND_LINE_WIDTH_M
    assert right[0].x1 == EDGE_LINE_WIDTH_M
    assert [(s.s0, s.s1) for s in stripes if s.from_left] == [(0.0, 100.0)]
    # A join at the very start or end leaves no zero-length solid stripe.
    edge = edge_lines((0.0, 100.0), {True: [(0.0, 10.0), (90.0, 100.0)]})
    assert [(s.s0, s.s1) for s in edge if s.from_left] == [(0.0, 10.0), (10.0, 90.0), (90.0, 100.0)]


def pit_path(points, half=5.0):
    return [
        {"p": p, "forward": [-1.0, 0.0, 0.0], "halfWidthLeft": half, "halfWidthRight": half}
        for p in points
    ]


def test_pit_joins_find_where_the_pit_lane_meets_an_edge_but_not_a_bridge():
    frame = road_frame(road_grid(straight_document()))
    # Pit lane on the right: alongside the edge from 40 to 60 m, off it elsewhere,
    # then crossing over the road on a bridge (6 m up) at 120 to 140 m.
    alongside = [point(s, -5.0) for s in range(40, 61, 2)]
    away = [point(s, -20.0) for s in range(70, 101, 2)]
    bridge = [
        point(s, x, y=7.0) for s, x in zip(range(120, 141, 2), np.linspace(-5, 17, 11), strict=True)
    ]
    joins = pit_joins({"path": pit_path(alongside + away + bridge)}, frame)
    assert joins[False] == [(pytest.approx(40.0), pytest.approx(60.0))]
    assert joins[True] == []
    assert pit_joins(None, frame) == {}
    assert pit_joins({"path": []}, frame) == {}


def test_start_line_crosses_the_road_at_gate_zero():
    frame = road_frame(road_grid(straight_document()))
    timing = {
        "gates": [
            {"index": 1, "left": point(150, 12), "right": point(150, 0)},
            {"index": 0, "left": point(80, 12), "right": point(80, 0)},
        ]
    }
    (line,) = start_line(timing, frame)
    assert (line.s0 + line.s1) / 2 == pytest.approx(80.0)
    assert line.s1 - line.s0 == pytest.approx(START_LINE_WIDTH_M)
    assert (line.x0, line.x1) == (0.0, FULL_WIDTH)
    assert start_line(None, frame) == []
    assert start_line({"gates": [timing["gates"][0]]}, frame) == []


def test_box_stripes_bracket_the_slot_ahead_of_the_car():
    bar, *arms = box_stripes(100.0, 3.0, 1.0)
    assert (bar.s0 + bar.s1) / 2 == pytest.approx(100.0 + GRID_FRONT_M)
    assert bar.x1 - bar.x0 == pytest.approx(GRID_BAR[0])
    assert all(arm.s1 == pytest.approx(100.0 + GRID_FRONT_M) for arm in arms)
    assert all(arm.s0 < arm.s1 for arm in arms)
    back, *_ = box_stripes(100.0, 3.0, -1.0)
    assert (back.s0 + back.s1) / 2 == pytest.approx(100.0 - GRID_FRONT_M)


def test_launch_stripes_start_at_the_rear_tyres_and_run_forward():
    axle, length, half_track, _ = LAUNCH
    left, right = launch_stripes(100.0, 3.0, 1.0)
    assert left.rear == pytest.approx(100.0 - axle)
    assert (left.stripe.s0, left.stripe.s1) == (
        pytest.approx(100.0 - axle),
        pytest.approx(100.0 - axle + length),
    )
    assert (left.stripe.x0 + left.stripe.x1) / 2 == pytest.approx(3.0 - half_track)
    assert (right.stripe.x0 + right.stripe.x1) / 2 == pytest.approx(3.0 + half_track)
    reverse, _ = launch_stripes(100.0, 3.0, -1.0)
    assert reverse.stripe.s1 == pytest.approx(100.0 + axle)


def test_grid_boxes_follow_each_slot_and_its_heading():
    frame = road_frame(road_grid(straight_document()))
    slots = [
        {"name": "AC_START_0", "p": point(60, 9), "forward": [-1.0, 0.0, 0.0]},
        {"name": "AC_START_1", "p": point(52, 3), "forward": [1.0, 0.0, 0.0]},
    ]
    boxes, launches = grid_boxes({"slots": slots}, frame)
    assert len(boxes) == 6
    assert len(launches) == 4
    assert (boxes[0].s0 + boxes[0].s1) / 2 == pytest.approx(60.0 + GRID_FRONT_M)
    assert (boxes[3].s0 + boxes[3].s1) / 2 == pytest.approx(52.0 - GRID_FRONT_M)
    assert grid_boxes(None, frame) == ([], [])


def test_road_markings_on_a_lap_have_both_edges_the_line_and_the_grid():
    document = circle_document()
    samples = document["centreline"]["samples"]
    first, side = np.asarray(samples[0]["p"]), np.array([1.0, 0.0, 0.0])
    document["timing"] = {
        "gates": [{"index": 0, "left": list(first - side * 6), "right": list(first + side * 6)}]
    }
    document["grid"] = {"slots": [{"p": samples[-3]["p"], "forward": samples[-3]["forward"]}]}
    markings = road_markings(document, road_grid(document))
    assert markings.lap_m == pytest.approx(2 * np.pi * RADIUS, rel=1e-3)
    edges = [s for s in markings.stripes if s.x1 == EDGE_LINE_WIDTH_M]
    assert {s.from_left for s in edges} == {False, True}
    starts = [s for s in markings.stripes if s.x1 == FULL_WIDTH]
    assert len(starts) == 1
    assert abs((starts[0].s0 + starts[0].s1) / 2) < 0.01
    assert len(markings.launches) == 2
    assert isinstance(markings.stripes[0], Stripe)


def test_cholla_markings_dash_the_pit_entry_and_exit_and_skip_the_bridge():
    document = json.loads((PACKET / "cholla_ridge.stb-intermediate.json").read_text())
    markings = road_markings(document, road_grid(document))
    dashed = sorted((s.from_left, round(s.s0), round(s.s1)) for s in markings.stripes if s.dash)
    # Entry on the right after the last corner, exit on the left after the bridge.
    assert dashed == [(False, 3082, 3115), (True, 390, 432)]
    boxes = [s for s in markings.stripes if abs(s.x1 - s.x0 - GRID_BAR[0]) < 1e-9]
    assert len(boxes) == len(document["grid"]["slots"])
