"""Trackside props placed by real-track rules on the built ground (T-57; FR-25, NFR-7)."""

from dataclasses import replace

import numpy as np
import pytest

from props_oval import FOOTPRINTS, STRAIGHT_M, oval_site, oval_track
from stb_plus.props import Sites, load_settings, place_props
from stb_plus.props.check import along, board_problems, inside_boards
from stb_plus.props.fit import Ask, Footprint, first_fit, gaps, near, ray, to_world, yaw_of
from stb_plus.props.place import (
    PlacedProp,
    Placement,
    _Placer,
    numbered,
    place_gantry,
    span_top,
)
from stb_plus.scatter import GroundProbe


def placed():
    return place_props(load_settings(), oval_track(), oval_site(), FOOTPRINTS)


def test_every_rule_places_props_and_the_result_repeats():
    first, second = placed(), placed()
    counts = first.counts()
    for rule in ("start_gantry", "braking_board", "marshal_post", "cone", "grandstand"):
        assert counts.get(rule, 0) > 0, rule
    for rule in ("tecpro", "hoarding", "light_pole"):
        assert counts.get(rule, 0) > 0, rule
    assert len(first.props) == len(second.props)
    for a, b in zip(first.props, second.props, strict=True):
        np.testing.assert_array_equal(a.position, b.position)


def test_no_footprint_sample_is_over_keep_out_or_near_the_road():
    site, settings = oval_site(), load_settings()
    gantry_leg = Footprint(-0.3, 0.3, -0.3, 0.3)
    for prop in placed().props:
        if prop.rule == "start_gantry":
            continue
        footprint = FOOTPRINTS[prop.model]
        world = to_world(footprint.samples(0.25), prop.position[None, [0, 2]], prop.yaw)[0]
        assert not site.keepout.probe(world[:, 0], world[:, 1]).hit.any(), prop
        gap = settings.braking_board.edge_gap_m if prop.rule == "braking_board" else None
        assert gaps(world[None], site.edges)[0] >= (gap or settings.edge_gap_m) - 1e-9
    assert gantry_leg.reach_m == pytest.approx(np.hypot(0.3, 0.3))


def test_props_stand_behind_the_wall_and_clear_of_it():
    for prop in placed().props:
        x, z = prop.position[0], prop.position[2]
        if 150 <= x <= 260 and z < -100 and prop.rule != "start_gantry":
            # The wall is at z = -114 on the left of the main straight.
            assert z < -114 - load_settings().clearance_m, prop


def test_braking_boards_face_oncoming_cars_on_the_outside():
    boards = [p for p in placed().props if p.rule == "braking_board"]
    # The 400 m straight takes 300, 200 and 100 m boards before each 100 m radius corner.
    assert sorted(p.model for p in boards) == sorted(
        f"distance_board_{d}" for d in (300, 200, 100) for _ in range(2)
    )
    first = [p for p in boards if p.position[2] < 0]
    for board in first:
        # Main straight runs +x: the board's +z points along +x, outside is the left (-z).
        assert board.yaw == pytest.approx(np.pi / 2)
        assert board.position[2] < -106
    s_of = {p.model: p.s for p in first}
    assert s_of["distance_board_300"] == pytest.approx(STRAIGHT_M - 300)


def test_the_gantry_spans_the_start_line_with_legs_off_the_road():
    gantry = [p for p in placed().props if p.rule == "start_gantry"]
    assert len(gantry) == 1
    prop = gantry[0]
    # Left leg behind the wall (z < -115), right leg before the pit lane (z < -86).
    assert prop.position[0] == pytest.approx(200.0, abs=0.01)
    assert 12.0 < prop.span_m < 40.0
    assert prop.yaw == pytest.approx(np.pi / 2, abs=1e-6)


def test_the_gantry_stands_on_the_road_its_legs_reaching_lower_ground():
    # Larkspur: the road at the start line is 0.6 m above the ground the legs stand on.
    flat = next(p for p in placed().props if p.rule == "start_gantry")
    assert (flat.position[1], flat.drop_m) == (0.0, 0.0)
    site = oval_site()
    raised = replace(site, keepout=GroundProbe(site.keepout.triangles + np.array([0.0, 0.6, 0.0])))
    props = place_props(load_settings(), oval_track(), raised, FOOTPRINTS).props
    gantry = next(p for p in props if p.rule == "start_gantry")
    assert gantry.position[1] == pytest.approx(0.6)
    assert gantry.drop_m == pytest.approx(0.6)


def test_span_top_is_the_highest_keep_out_between_two_points():
    site = oval_site()
    left, right = np.array([200.0, 0.0, -120.0]), np.array([200.0, 0.0, -90.0])
    assert span_top(site, left, right) == pytest.approx(0.0)
    far = np.array([700.0, 0.0, 300.0])
    assert span_top(site, far, far + 1.0) == -np.inf


def test_the_gantry_is_skipped_when_a_leg_finds_no_ground():
    settings = load_settings()
    placer = _Placer(settings, oval_site(), FOOTPRINTS)
    track = oval_track()
    narrow = type(settings.gantry)(settings.gantry.model, settings.gantry.leg_m, 5.0)
    placer.settings = type(settings)(**{**settings.__dict__, "gantry": narrow})
    place_gantry(placer, track)
    assert placer.result.skipped == {"start_gantry": 1}


def test_grandstands_are_opposite_the_pit_and_lights_on_its_side():
    props = placed().props
    stands = [p for p in props if p.rule == "grandstand"]
    poles = [p for p in props if p.rule == "light_pole"]
    assert stands
    assert poles
    assert all(p.position[2] < -106 for p in stands)  # pit is on the right (+z)
    assert all(p.position[2] > -94 for p in poles)
    # Front faces the road: +z points away from it, out to -z.
    assert all(abs(abs(p.yaw) - np.pi) < 1e-6 for p in stands)


def test_marshal_posts_have_cones_and_slots_without_room_are_counted():
    result = placed()
    posts = [p for p in result.props if p.rule == "marshal_post"]
    cones = [p for p in result.props if p.rule == "cone"]
    assert len(posts) == 6  # every 250 m from 125 m on a 1,428 m lap
    assert len(cones) == 2 * len(posts) - result.skipped.get("cone", 0)
    crowded = place_props(load_settings(), oval_track(), oval_site(), FOOTPRINTS)
    assert crowded.counts() == result.counts()
    empty = Placement()
    empty.props.append(PlacedProp("x", "cone", np.zeros(3), 0.0, 0.0))
    assert empty.counts() == {"x": 1}


def test_first_fit_refuses_keep_out_slopes_and_obstacles():
    site, settings = oval_site(), load_settings()
    track = oval_track()
    frame = track.frame(250.0, "left")
    post = FOOTPRINTS["marshal_post"]
    ask = Ask(ray(frame, settings), yaw_of(frame.normal), post, frame)
    fitted = first_fit(ask, site, site.walls, settings)
    assert fitted is not None
    assert fitted.position[2] < -114
    # Obstacles over the whole ray leave no room.
    blocked = first_fit(ask, site, ray(frame, settings), settings)
    assert blocked is None
    # No barrier rule: the first spot past the edge gap.
    free = first_fit(Ask(ask.origins, ask.yaw, post, None), site, np.zeros((0, 2)), settings)
    assert free is not None
    assert free.position[2] > fitted.position[2]


def test_footprint_helpers():
    box = Footprint(-1.0, 1.0, 0.0, 2.0)
    samples = box.samples(1.0)
    assert len(samples) == 9
    assert box.reach_m == pytest.approx(np.hypot(1.0, 2.0))
    turned = to_world(np.array([[1.0, 0.0], [0.0, 1.0]]), np.zeros((1, 2)), np.pi / 2)[0]
    np.testing.assert_allclose(turned, [[0.0, -1.0], [1.0, 0.0]], atol=1e-12)
    assert yaw_of(np.array([1.0, 0.0])) == pytest.approx(np.pi / 2)
    points = np.array([[0.0, 0.0], [10.0, 0.0]])
    assert len(near(points, np.zeros(2), 5.0)) == 1
    assert len(near(np.zeros((0, 2)), np.zeros(2), 5.0)) == 0


def test_props_are_numbered_per_rule_in_lap_order_from_the_start_line():
    # T-61: post 1 is the first one after the start line; the count wraps the lap.
    track = oval_track()
    props = placed().props
    posts = sorted((p for p in props if p.rule == "marshal_post"), key=lambda p: p.variant)
    assert [p.variant for p in posts] == list(range(len(posts)))
    after = [(p.s - track.start_s) % track.lap_m for p in posts]
    assert after == sorted(after)
    around = (track.start_s - 1.0, track.start_s + 1.0)
    made = [PlacedProp("x", "m", np.zeros(3), 0.0, s) for s in around]
    assert [p.variant for p in numbered(made, track)] == [1, 0]
    open_track = replace(track, closed=False)
    assert [p.variant for p in numbered(made, open_track)] == [0, 1]


def test_every_placed_board_measures_its_number_to_the_turn_in():
    # T-91: measured on the built road from where the board really stands.
    settings, track = load_settings(), oval_track()
    boards = [p for p in placed().props if p.rule == "braking_board"]
    assert board_problems(placed().props, track, settings) == []
    assert along(track, boards[0].position[[0, 2]]) == pytest.approx(boards[0].s, abs=0.01)
    # A 200 m board 20 m late is reported with where it stands and what it measures.
    moved = boards[0].position + np.array([120.0, 0.0, 0.0])
    late = replace(boards[0], model="distance_board_200", position=moved)
    problems = board_problems([late], track, settings)
    assert len(problems) == 1
    assert "stands 180.0 m before the next corner, not 200 m" in problems[0]
    # No corners to count down to: nothing to check.
    bare = replace(track, corners=())
    assert board_problems([late], bare, settings) == []


def verge_placed():
    sites = Sites(oval_site(), oval_site(verge=True))
    return place_props(load_settings(), oval_track(), sites, FOOTPRINTS)


def test_boards_stand_at_the_edge_on_run_off_and_nothing_else_does():
    # T-107: the left of the main straight has run-off 0 to 7 m out, wall at 8 m.
    settings, site = load_settings(), oval_site()
    placement = verge_placed()
    on_straight = [
        p
        for p in placement.props
        if p.rule == "braking_board" and 100 < p.position[0] < 380 and p.position[2] < 0
    ]
    assert on_straight
    for board in on_straight:
        # Edge at z = -106: in front of the wall (-114) and within a metre or so of the gap.
        assert -113 < board.position[2] < -106 - settings.braking_board.edge_gap_m + 1e-6
    # Every other prop still keeps off the run-off, which is keep-out on the main site.
    for prop in placement.props:
        if prop.rule in ("braking_board", "start_gantry"):
            continue
        world = to_world(
            FOOTPRINTS[prop.model].samples(0.25), prop.position[None, [0, 2]], prop.yaw
        )
        assert not site.keepout.probe(world[0, :, 0], world[0, :, 1]).hit.any(), prop
    assert placement.counts()["braking_board"] == placed().counts()["braking_board"]


def test_boards_on_run_off_still_measure_their_number():
    track, settings = oval_track(), load_settings()
    props = verge_placed().props
    assert board_problems(props, track, settings) == []


def test_along_ignores_a_section_beside_the_board_outside_the_window():
    track = oval_track()
    # A point on the far straight: nearest to it is the far straight's own row.
    point = np.array([200.0, 100.0])
    nearest = along(track, point)
    assert abs(nearest - (STRAIGHT_M + np.pi * 100 + 200)) < 5
    # With the board's slot on the first straight, the far straight is out of the window.
    windowed = along(track, point, (200.0, 50.0))
    assert 150 < windowed < 250


def test_a_board_with_no_road_near_its_slot_is_a_miss_and_reported():
    track, settings = oval_track(), load_settings()
    assert np.isnan(along(track, np.array([200.0, 100.0]), (200.0, -1.0)))
    board = next(p for p in verge_placed().props if p.rule == "braking_board")
    assert board_problems([board], track, settings) == []
    lost = replace(board, position=board.position + np.array([0.0, 0.0, 1e6]))
    assert (
        board_problems(
            [lost],
            track,
            replace(settings, braking_board=replace(settings.braking_board, match_window_m=-1.0)),
        )
        != []
    )


def test_boards_turned_off_the_axes_still_match_the_footprint_test():
    foot = Footprint(-0.9, 0.9, -0.25, 0.25)
    board = PlacedProp("braking_board", "distance_board_100", np.zeros(3), 0.7, 0.0, feet=(foot,))
    s, c = np.sin(0.7), np.cos(0.7)
    inside = np.array([[0.1 * s, 0.5, 0.1 * c], [0.8 * c, 0.5, -0.8 * s]])
    outside = np.array([[0.1 * s, 0.5, 0.1 * c + 3.0], [0.5 * s, 0.5, 0.5 * c]])
    assert inside_boards(inside, [board]).all()
    assert not inside_boards(outside, [board]).any()
