"""The import helpers one by one: each curve, marker and image from a small document item."""

from __future__ import annotations

from pathlib import Path
from typing import Any

import numpy as np
import pytest

from stb_plus.source.images import aerial_photo, heightmap
from stb_plus.source.lines import (
    pit_path,
    racing_line,
    racing_record,
    terrain_curves,
    timing_gates,
)
from stb_plus.source.markers import ac_marker, ac_markers, terrain_points
from stb_plus.source.road import centreline, edge, level_sides


def _sample(s: float, **extra: Any) -> dict[str, Any]:
    return {
        "s": s,
        "p": [s, 0.0, 0.0],
        "forward": [1.0, 0.0, 0.0],
        "halfWidthLeft": 5.0,
        "halfWidthRight": 4.0,
    } | extra


def _document(*samples: dict[str, Any]) -> dict[str, Any]:
    return {"meta": {"closed": False}, "centreline": {"samples": list(samples)}}


def test_a_banked_side_is_levelled_and_scaled_to_one_metre() -> None:
    # A 30 degree bank tilts the side vector up, and an editor may not normalise it.
    banked = [0.0, 1.0, -np.sqrt(3.0)]
    sides = level_sides([{"side": banked}, {}], np.array([[1.0, 0.0, 0.0], [1.0, 0.5, 0.0]]))
    assert np.allclose(sides[:, 1], 0.0)
    assert np.allclose(np.linalg.norm(sides, axis=1), 1.0)
    # The second is derived from a climbing forward: still level and unit length.
    assert np.allclose(sides, [[0.0, 0.0, -1.0], [0.0, 0.0, -1.0]])


def test_a_zero_or_vertical_side_is_derived_from_forward_not_nan() -> None:
    forward = np.array([[1.0, 0.0, 0.0], [1.0, 0.0, 0.0]])
    sides = level_sides([{"side": [0.0, 0.0, 0.0]}, {"side": [0.0, 2.0, 0.0]}], forward)
    assert np.allclose(sides, [[0.0, 0.0, -1.0], [0.0, 0.0, -1.0]])


def test_an_edge_on_a_banked_sample_sits_a_full_half_width_out_in_plan() -> None:
    line = centreline(_document(_sample(0.0, side=[0.0, 1.0, -1.0]), _sample(1.0)))
    left = edge(line, np.arange(2), "left", 1.0)
    # kn5 left of +x is -z; half width 5 plus 1, at the centreline's height.
    assert np.allclose(left, [[0.0, 0.0, -6.0], [1.0, 0.0, -6.0]])
    right = edge(line, np.arange(2), "right", 0.0)
    assert np.allclose(right[:, 2], 4.0)


def test_the_racing_line_keeps_its_loads_per_point_and_the_rest_as_record() -> None:
    line = {
        "count": 2,
        "closed": True,
        "positionsM": [[0.0, 1.0, 2.0], [3.0, 4.0, 5.0]],
        "speedMs": [10.0, 20.0],
        "lateralG": [0.5, -0.5],
        "longitudinalG": [0.0, 1.0],
    }
    (curve,) = racing_line({"racingLine": line})
    assert (curve.name, curve.kind, curve.cyclic) == ("racing line", "racing line", True)
    assert np.allclose(curve.points, [[0.0, -2.0, 1.0], [3.0, -5.0, 4.0]])
    assert np.allclose(curve.attributes["speed_ms"], [10.0, 20.0])
    assert np.allclose(curve.attributes["lateral_g"], [0.5, -0.5])
    assert np.allclose(curve.attributes["longitudinal_g"], [0.0, 1.0])
    assert curve.record == {"count": 2, "closed": True}
    assert racing_line({}) == []


def test_the_racing_line_comes_back_from_its_curve_as_the_document_record() -> None:
    points = np.array([[0.0, 0.0, 0.0], [3.0, 0.0, 4.0], [3.0, 0.0, 0.0]])
    loads = {"speed_ms": [1.0, 2.0, 3.0], "lateral_g": [0.1, 0.2, 0.3], "longitudinal_g": [0, 0, 0]}
    record = {"count": 3, "closed": True, "spacingM": 4.02, "other": "kept"}
    line = racing_record(record, points, {k: np.array(v) for k, v in loads.items()})
    assert line["spacingM"] == 4.02  # the same points: the record's spacing stands
    assert line["positionsM"] == points.reshape(-1).tolist()
    assert (line["speedMs"], line["other"]) == ([1.0, 2.0, 3.0], "kept")
    (curve,) = racing_line({"racingLine": line})
    assert np.allclose(curve.attributes["lateral_g"], [0.1, 0.2, 0.3])
    # A person scaled the curve: the spacing is measured again.
    scaled = racing_record(record, points * 2.0, {k: np.array(v) for k, v in loads.items()})
    assert scaled["spacingM"] == 8.0
    # A person deleted a point: the spacing becomes the lap's length over its steps.
    short = racing_record(record, points[:2], {k: np.array(v[:2]) for k, v in loads.items()})
    assert (short["count"], short["spacingM"]) == (2, 5.0)
    opened = racing_record(
        {**record, "closed": False}, points[:2], {k: np.array(v[:2]) for k, v in loads.items()}
    )
    assert opened["spacingM"] == 5.0


def test_the_pit_lane_path_has_widths_and_forward_but_not_its_boxes() -> None:
    path = [
        {"p": [0.0, 0.0, 0.0], "forward": [1.0, 0.0, 0.0], "halfWidthLeft": 3.0},
        {"p": [1.0, 0.0, 0.0], "forward": [0.0, 0.0, -1.0], "halfWidthRight": 2.0},
    ]
    pit = {"speedLimitKmh": 60, "path": path, "boxes": [{"name": "PIT_0"}]}
    (curve,) = pit_path({"pitLane": pit})
    assert (curve.kind, curve.cyclic) == ("pit lane", False)
    assert np.allclose(curve.attributes["half_width_left"], [3.0, 0.0])
    assert np.allclose(curve.attributes["half_width_right"], [0.0, 2.0])
    # kn5 -z (north) is Blender +y.
    assert np.allclose(curve.attributes["forward"][1], [0.0, 1.0, 0.0])
    assert curve.record == {"speedLimitKmh": 60}
    assert pit_path({}) == pit_path({"pitLane": {"path": []}}) == []


def test_terrain_curves_lift_each_plan_point_to_its_height() -> None:
    points = [{"x": 1.0, "z": 2.0, "heightM": 7.0}, {"x": 3.0, "z": -4.0, "heightM": 8.0}]
    (curve,) = terrain_curves({"terrain": {"curves": [{"id": "r", "points": points}]}})
    assert (curve.name, curve.kind) == ("terrain curve r", "terrain curve")
    assert np.allclose(curve.points, [[1.0, -2.0, 7.0], [3.0, 4.0, 8.0]])
    assert curve.record["id"] == "r"
    assert terrain_curves({}) == []


def test_a_timing_gate_runs_from_its_left_end_to_its_right() -> None:
    gate = {"index": 0, "kind": "start", "left": [0.0, 0.0, -5.0], "right": [0.0, 0.0, 4.0]}
    (curve,) = timing_gates({"timing": {"gates": [gate]}})
    assert curve.name == "timing gate 0"
    assert np.allclose(curve.points, [[0.0, 5.0, 0.0], [0.0, -4.0, 0.0]])
    assert curve.record == gate
    assert timing_gates({}) == []


def test_ac_markers_face_their_forward_and_keep_their_names() -> None:
    slot = {"name": "AC_PIT_0", "p": [1.0, 2.0, 3.0], "forward": [0.0, 0.0, -1.0]}
    marker = ac_marker(slot, "grid slot")
    assert (marker.name, marker.kind) == ("grid slot AC_PIT_0", "grid slot")
    assert np.allclose(marker.location, [1.0, -3.0, 2.0])
    assert marker.forward is not None
    assert np.allclose(marker.forward, [0.0, 1.0, 0.0])
    assert ac_marker({"name": "X", "p": [0.0, 0.0, 0.0]}, "pit box").forward is None


def test_ac_markers_list_slots_then_the_hotlap_start_then_pit_boxes() -> None:
    def item(name: str) -> dict[str, Any]:
        return {"name": name, "p": [0.0, 0.0, 0.0]}

    document = {
        "grid": {"slots": [item("A"), item("B")], "hotlapStart": item("H")},
        "pitLane": {"boxes": [item("P")]},
    }
    kinds = [(m.kind, m.record["name"]) for m in ac_markers(document)]
    assert kinds == [
        ("grid slot", "A"),
        ("grid slot", "B"),
        ("hotlap start", "H"),
        ("pit box", "P"),
    ]
    assert ac_markers({}) == []


def test_terrain_points_are_spheres_of_their_radius() -> None:
    point = {"id": "h", "x": 4.0, "z": 5.0, "heightM": -2.0, "radiusM": 30.0}
    (marker,) = terrain_points({"terrain": {"points": [point]}})
    assert (marker.name, marker.size, marker.forward) == ("terrain point h", (30.0,) * 3, None)
    assert np.allclose(marker.location, [4.0, -5.0, -2.0])
    assert terrain_points({}) == []


def _heightmap_document(file: str) -> dict[str, Any]:
    grid = {"cols": 2, "rows": 3, "spacingM": 1.0, "originM": [0.0, 0.0], "format": "f32le"}
    return {"terrain": {"heightmap": grid | {"file": file}}}


def test_a_heightmap_sidecar_becomes_float_values_rows_by_cols(tmp_path: Path) -> None:
    np.arange(6, dtype="<f4").tofile(tmp_path / "h.bin")
    (image,), problems = heightmap(_heightmap_document("h.bin"), tmp_path)
    assert problems == []
    assert (image.kind, image.path) == ("heightmap", None)
    assert image.values is not None
    assert image.values.shape == (3, 2)
    assert image.values.dtype == np.float32
    assert image.record["file"] == "h.bin"
    assert heightmap({}, tmp_path) == ([], [])


def test_a_short_heightmap_sidecar_is_a_problem(tmp_path: Path) -> None:
    np.arange(2, dtype="<f4").tofile(tmp_path / "h.bin")
    images, problems = heightmap(_heightmap_document("h.bin"), tmp_path)
    assert images == []
    assert [p.startswith("heightmap not imported:") for p in problems] == [True]


@pytest.mark.parametrize("file", ["", ".", "..", "sub/a.png", "../a.png", "gone.png"])
def test_an_aerial_photo_not_plainly_beside_the_document_is_a_problem(
    tmp_path: Path, file: str
) -> None:
    (tmp_path / "sub").mkdir()
    (tmp_path / "sub/a.png").write_bytes(b"png")
    images, problems = aerial_photo({"aerialPhoto": {"file": file}}, tmp_path)
    assert images == []
    assert len(problems) == 1
    assert aerial_photo({}, tmp_path) == ([], [])


def test_an_aerial_photo_beside_the_document_is_referenced(tmp_path: Path) -> None:
    (tmp_path / "a.png").write_bytes(b"png")
    record = {"file": "a.png", "metresPerPixel": 0.5}
    (image,), problems = aerial_photo({"aerialPhoto": record}, tmp_path)
    assert problems == []
    assert (image.name, image.kind, image.values) == ("aerial photo", "aerial photo", None)
    assert image.path == tmp_path / "a.png"
    assert image.record == record
