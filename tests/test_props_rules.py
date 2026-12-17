"""Placement rules file, track reading and the slots each rule asks for (T-57; FR-25)."""

import json
from pathlib import Path

import numpy as np
import pytest

from props_oval import LAP_M, STRAIGHT_M, document, oval_track, rows
from stb_plus.props import PLACEMENT_FILE, PropsConfigError, load_settings, track_from
from stb_plus.props.config import BoardRule, camel, number, parse, value_of
from stb_plus.props.slots import (
    FACE_ONCOMING,
    all_slots,
    board_slots,
    every,
    grandstand_slots,
    hoarding_slots,
    marshal_slots,
    pole_slots,
    tecpro_slots,
)
from stb_plus.props.track import (
    DEFAULT_PIT_SIDE,
    LEFT,
    RIGHT,
    corners,
    main_straight,
    opposite,
    outside,
    pit_side,
    start_distance,
)


def write(tmp_path: Path, change) -> Path:
    raw = json.loads(PLACEMENT_FILE.read_text(encoding="utf-8"))
    change(raw)
    path = tmp_path / "placement.json"
    path.write_text(json.dumps(raw), encoding="utf-8")
    return path


def test_the_repository_rules_load():
    settings = load_settings()
    assert settings.braking_board.distances_m == (300.0, 200.0, 100.0, 50.0)
    assert settings.cone.per_post == 2
    assert settings.edge_gap_m == 3.0  # FIA Appendix O art. 10: panels at least 3 m back


@pytest.mark.parametrize(
    ("change", "message"),
    [
        (lambda r: r.pop("clearanceM"), "missing"),
        (lambda r: r.update(extra=1), "unknown"),
        (lambda r: r.update(clearanceM=-1), r"number >= 0"),
        (lambda r: r.update(clearanceM=True), r"number >= 0"),
        (lambda r: r["cone"].update(perPost=1.5), "whole number"),
        (lambda r: r["gantry"].update(model=""), "non-empty string"),
        (lambda r: r["brakingBoard"].update(distancesM=[]), "non-empty list"),
        (lambda r: r.update(gantry=[]), "JSON object"),
        (lambda r: r.update(sampleM=0), "above 0"),
    ],
)
def test_bad_rules_are_refused_naming_the_field(tmp_path, change, message):
    with pytest.raises(PropsConfigError, match=message):
        load_settings(write(tmp_path, change))


def test_bad_json_is_refused(tmp_path):
    path = tmp_path / "placement.json"
    path.write_text("{", encoding="utf-8")
    with pytest.raises(PropsConfigError, match=r"placement\.json"):
        load_settings(path)


def test_parsing_helpers():
    assert camel("max_span_m") == "maxSpanM"
    assert number(2, "x", whole=True) == 2
    assert value_of("tuple[float, ...]", [1, 2], "x") == (1.0, 2.0)
    rule = parse(
        BoardRule, {"modelFormat": "b{}", "distancesM": [1], "minTurnDeg": 1, "marginM": 0}, "b"
    )
    assert rule.model_format == "b{}"


def test_track_reads_corners_start_pit_and_main_straight():
    track = oval_track()
    assert track.start_s == pytest.approx(200.0)
    assert track.pit_side == RIGHT
    assert track.main == (0.0, STRAIGHT_M)
    assert [c.direction for c in track.corners] == ["right", "right"]
    assert track.corners[0].approach_m == pytest.approx(STRAIGHT_M)
    assert track.wrap(LAP_M + 5.0) == pytest.approx(5.0)
    assert track.gap(LAP_M - 10.0, 10.0) == pytest.approx(20.0)
    assert track.on_main(100.0)
    assert not track.on_main(STRAIGHT_M + 50.0)


def test_frames_point_out_and_forward():
    frame = oval_track().frame(100.0, LEFT)
    np.testing.assert_allclose(frame.edge, [100.0, -106.0], atol=1e-9)
    np.testing.assert_allclose(frame.normal, [0.0, -1.0], atol=1e-9)
    np.testing.assert_allclose(frame.forward, [1.0, 0.0], atol=1e-9)


def test_track_defaults_without_gate_or_pit_and_open_tracks():
    track = oval_track(pit=False, gate=False)
    assert track.start_s == 0.0
    assert track.pit_side == DEFAULT_PIT_SIDE
    s, edges = rows()
    doc = document() | {"meta": {"closed": False}}
    open_track = track_from(doc, s, edges, 15.0)
    assert open_track.wrap(-5.0) == 0.0
    assert open_track.gap(10.0, 30.0) == 20.0
    assert start_distance({}, s, edges.mean(axis=1)) == 0.0
    assert pit_side({}, edges[:, 1], edges[:, 0]) == DEFAULT_PIT_SIDE
    assert main_straight({}, 5.0, LAP_M) == (5.0, 5.0)
    assert outside(LEFT) == RIGHT
    assert opposite(RIGHT) == LEFT


def test_kinks_do_not_end_the_approach():
    doc = {
        "elements": [
            {"kind": "corner", "turnDeg": 90.0, "direction": "left", "sRange": [0.0, 50.0]},
            {"kind": "corner", "turnDeg": 5.0, "direction": "right", "sRange": [100.0, 110.0]},
            {"kind": "corner", "turnDeg": 90.0, "direction": "left", "sRange": [400.0, 450.0]},
        ]
    }
    found = corners(doc, 1000.0, 15.0)
    assert found[2].approach_m == pytest.approx(350.0)
    assert corners({"elements": doc["elements"][:1]}, 1000.0, 15.0)[0].approach_m == 1000.0


def test_slots_follow_the_rules():
    settings, track = load_settings(), oval_track()
    boards = board_slots(settings, track)
    assert len(boards) == 8
    assert all(b.facing == FACE_ONCOMING and b.side == LEFT for b in boards)
    assert len(marshal_slots(settings, track)) == 6
    stands = grandstand_slots(settings, track, 21.0)
    assert len(stands) == 4
    assert {s.side for s in stands} == {LEFT}
    assert {s.side for s in pole_slots(settings, track)} == {RIGHT}
    assert len(tecpro_slots(settings, track)) == 2
    assert len(hoarding_slots(settings, track)) == 6
    assert len(all_slots(settings, track, 21.0)) == 8 + 6 + 4 + 2 + 6 + len(
        pole_slots(settings, track)
    )
    assert every(0.0, 10.0, 5.0) == [0.0, 5.0, 10.0]
    assert every(0.0, 10.0, 0.0) == []
    assert every(5.0, 1.0, 1.0) == []


def test_marshal_posts_alternate_where_no_corner_is_ahead():
    settings, track = load_settings(), oval_track()
    lone = type(settings.marshal_post)("marshal_post", 250.0, 0.0)
    posts = marshal_slots(type(settings)(**{**settings.__dict__, "marshal_post": lone}), track)
    assert [p.side for p in posts[:2]] == [LEFT, RIGHT]
