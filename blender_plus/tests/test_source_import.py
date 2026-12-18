"""The import's scene records: every document input, with its id, in Blender's frame."""

from __future__ import annotations

import copy
import json
from pathlib import Path
from typing import Any

import numpy as np
import pytest

from stb_plus.source import READERS, field_use, source_scene
from stb_plus.source.road import centreline, element_span, span

FIXTURES = Path(__file__).resolve().parents[1] / "contract/fixtures"
DOCUMENTS = sorted(FIXTURES.glob("*/*.stb-intermediate.json"))


def _load(path: Path) -> dict[str, Any]:
    return dict(json.loads(path.read_text(encoding="utf-8")))


def _minimal() -> dict[str, Any]:
    samples = [
        {
            "s": float(i),
            "p": [float(i), 0.0, 0.0],
            "forward": [1.0, 0.0, 0.0],
            "halfWidthLeft": 5.0,
            "halfWidthRight": 4.0,
        }
        for i in range(5)
    ]
    return {
        "schema": {"name": "stb-intermediate", "version": "0.1.4"},
        "meta": {"trackId": "t", "closed": False},
        "centreline": {"samples": samples},
    }


@pytest.mark.parametrize("path", DOCUMENTS, ids=lambda p: p.parent.name)
def test_every_listed_item_comes_with_its_id(path: Path) -> None:
    document = _load(path)
    scene = source_scene(document, path.parent)
    names = {curve.name for curve in scene.curves} | {marker.name for marker in scene.markers}
    for key, kind in (
        ("elements", "element"),
        ("kerbs", "kerb"),
        ("walls", "wall"),
        ("areas", "area"),
        ("scenery", "tree band"),
    ):
        for item in document.get(key, []):
            assert f"{kind} {item['id']}" in names
    for box in document["pitLane"]["boxes"]:
        assert f"pit box {box['name']}" in names
    for gate in document["timing"]["gates"]:
        assert f"timing gate {gate['index']}" in names


@pytest.mark.parametrize("path", DOCUMENTS, ids=lambda p: p.parent.name)
def test_bulky_arrays_become_attributes_and_the_rest_stays_in_the_record(path: Path) -> None:
    document = _load(path)
    scene = source_scene(document, path.parent)
    curves = {curve.name: curve for curve in scene.curves}
    line = curves["centreline"]
    samples = document["centreline"]["samples"]
    assert len(line.points) == len(samples)
    assert line.cyclic == document["meta"]["closed"]
    # kn5 (x, y, z) is Blender (x, -z, y).
    assert np.allclose(
        line.points[3], [samples[3]["p"][0], -samples[3]["p"][2], samples[3]["p"][1]]
    )
    assert len(line.record["profileCounts"]) == len(samples)
    racing = curves["racing line"]
    count = document["racingLine"]["count"]
    assert racing.points.shape == (count, 3)
    assert {len(v) for v in racing.attributes.values()} == {count}
    assert "positionsM" not in racing.record
    assert scene.settings["sky"] == document["sky"]
    assert "relief" in scene.settings["terrain"]
    assert "heightmap" not in scene.settings["terrain"]


def test_cholla_heightmap_is_an_image_south_row_first() -> None:
    path = FIXTURES / "cholla_ridge/cholla_ridge.stb-intermediate.json"
    document = _load(path)
    (image,) = source_scene(document, path.parent).images
    grid = document["terrain"]["heightmap"]
    assert image.values is not None
    assert image.values.shape == (grid["rows"], grid["cols"])
    assert image.values.dtype == np.float32


def test_a_minimal_document_imports_with_the_rest_reported_absent() -> None:
    scene = source_scene(_minimal(), Path("."))
    assert [curve.kind for curve in scene.curves] == ["centreline"]
    assert scene.markers == []
    assert scene.images == []
    summary = scene.summary()
    assert "racingLine" in summary["absentFields"]
    assert summary["problems"] == []
    # A missing side is derived as up x forward: left of +x (east) is north.
    side = scene.curves[0].attributes["side"][0]
    assert np.allclose(side, [0.0, 1.0, 0.0])


def test_a_closed_range_wraps_past_the_start_line() -> None:
    document = _minimal() | {"meta": {"trackId": "t", "closed": True}}
    line = centreline(document)
    assert list(span(line, [3.0, 1.0])) == [3, 4, 0, 1]
    assert list(span(line, [1.0, 2.0])) == [1, 2]


def test_an_element_without_a_range_follows_its_tags_across_the_start() -> None:
    document = _minimal()
    for sample, tag in zip(document["centreline"]["samples"], "aabba", strict=True):
        sample["element"] = tag
    line = centreline(document)
    assert list(element_span(line, {"id": "a"})) == [4, 0, 1]
    assert list(element_span(line, {"id": "b"})) == [2, 3]


def test_walls_sit_beyond_the_edge_and_bands_run_the_lap_without_a_range() -> None:
    document = _minimal() | {
        "walls": [{"id": "w", "side": "right", "offsetM": 2.0, "sRange": [0.0, 4.0]}],
        "scenery": [{"id": "t", "side": "left", "fromRoadM": 10.0}],
    }
    curves = {curve.name: curve for curve in source_scene(document, Path(".")).curves}
    # Right of east is south: Blender -y, at half width 4 plus 2.
    assert np.allclose(curves["wall w"].points[:, 1], -6.0)
    assert np.allclose(curves["tree band t"].points[:, 1], 15.0)
    assert len(curves["tree band t"].points) == 5


def test_structures_are_boxes_turned_clockwise_from_north() -> None:
    document = _minimal() | {
        "structures": [
            {
                "id": "g",
                "kind": "grandstand",
                "position": [1.0, 2.0, 3.0],
                "rotationDeg": 90.0,
                "widthM": 20.0,
                "depthM": 8.0,
                "heightM": 6.0,
                "meshes": ["GS"],
            }
        ],
    }
    (marker,) = source_scene(document, Path(".")).markers
    assert marker.kind == "structure"
    assert np.allclose(marker.location, [1.0, -3.0, 5.0])
    assert marker.forward is not None
    assert np.allclose(marker.forward, [1.0, 0.0, 0.0])
    assert marker.size == (20.0, 8.0, 6.0)


def test_terrain_points_and_curves_stand_at_their_heights() -> None:
    document = _minimal() | {
        "terrain": {
            "points": [{"id": "p", "x": 1.0, "z": 2.0, "heightM": 3.0, "radiusM": 50.0}],
            "curves": [
                {
                    "id": "c",
                    "points": [
                        {"x": 0.0, "z": 0.0, "heightM": 1.0},
                        {"x": 5.0, "z": 0.0, "heightM": 2.0},
                    ],
                }
            ],
            "relief": {"heightM": 3.0},
        }
    }
    scene = source_scene(document, Path("."))
    (point,) = scene.markers
    assert np.allclose(point.location, [1.0, -2.0, 3.0])
    assert point.size == (50.0,) * 3
    curve = next(c for c in scene.curves if c.kind == "terrain curve")
    assert np.allclose(curve.points[:, 2], [1.0, 2.0])
    assert scene.settings["terrain"] == {"relief": {"heightM": 3.0}}


def test_broken_or_missing_images_are_problems_not_errors(tmp_path: Path) -> None:
    document = _minimal() | {
        "terrain": {
            "heightmap": {
                "cols": 2,
                "rows": 2,
                "spacingM": 1.0,
                "originM": [0.0, 0.0],
                "file": "h.bin",
                "format": "f32le",
            }
        },
        "aerialPhoto": {"file": "../a.png"},
    }
    scene = source_scene(document, tmp_path)
    assert scene.images == []
    assert len(scene.problems) == 2


def test_an_aerial_photo_beside_the_document_is_referenced(tmp_path: Path) -> None:
    (tmp_path / "a.png").write_bytes(b"png")
    document = _minimal() | {"aerialPhoto": {"file": "a.png", "widthM": 10.0}}
    (image,) = source_scene(document, tmp_path).images
    assert image.path == tmp_path / "a.png"
    assert image.values is None
    assert image.record["widthM"] == 10.0


def test_fields_no_stage_reads_are_listed() -> None:
    document = _minimal() | {"sky": {"timeH": 12.0}, "pitLane": {"boxes": [], "path": []}}
    use = field_use(document)
    assert "sky" in use.unused
    assert "pitLane.boxes" in use.unused
    assert use.read["centreline.samples"] == "road"
    assert "pitLane.path" in use.read
    assert set(use.read) <= set(READERS)


def test_the_document_is_not_changed() -> None:
    path = DOCUMENTS[0]
    document = _load(path)
    before = copy.deepcopy(document)
    source_scene(document, path.parent)
    assert document == before
