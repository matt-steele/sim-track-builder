"""Polished road from every road physics mesh: the lap road, then copies of the rest.

Matt's rule (19 Dec 2026): the lap road is laid on the lap's own physics; a pit lane,
spur or joining road is drawn by a copy of its own physics mesh; an editor mesh is
hidden only where polished road covers it, and keeps drawing (with a warning) otherwise.
The fixture is an A-to-B road with a pit lane lifted 2 cm that overlaps the lap road's
edge, a pit limiter zone and a spur off the end of the road.
"""

import numpy as np
import pytest

from builders import DummySpec, MeshSpec, kn5_bytes, package_files, sample_tree, write_folder
from runoff_builders import straight_edges
from stb_plus.build import ExportOptions, driving_surface, export_package, physics_meshes, prepare
from stb_plus.build.choices import without_stages
from stb_plus.build.conform import conform
from stb_plus.build.export_notes import build_warnings
from stb_plus.build.road import road_grid
from stb_plus.build.road_cover import (
    covered_road,
    grid_cover,
    kept_road_notes,
    lane_areas,
    lap_meshes,
    road_surfaces,
    uncovered,
    with_lanes,
)
from stb_plus.core import load_package, open_source
from stb_plus.core.source import FolderSource
from stb_plus.runoff import LANE, RunoffBuild
from test_build_kn5_export import _document

PIT_LIFT_M = 0.02
"""The editor's pit lane lift over the ground it lies on (and the lap road it joins)."""


def _quad(name, box, y=0.0):
    """A flat physics quad over `box` (x0, x1, z0, z1) at height `y`."""
    x0, x1, z0, z1 = box
    corners = [[x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1]]
    return MeshSpec(name, corners, [0, 1, 2, 0, 2, 3])


def _package(tmp_path, *extra):
    """The demo package (its 1ROAD0 under the lap road) with `extra` meshes at the root."""
    files = package_files()
    tree = sample_tree()
    tree.children.extend(extra)
    files["demo.kn5"] = kn5_bytes(tree)
    source = FolderSource(write_folder(tmp_path / "src" / "demo", files))
    return source, load_package(source)


PIT_LANE = _quad("2ROAD1", (0, 10, 6.5, 9), PIT_LIFT_M)
"""The pit lane's ROAD part, 2 cm up, overlapping the lap road's edge (z 6.5 to 7)."""
LIMITER = _quad("3PIT2", (0, 10, 9, 11), PIT_LIFT_M)
"""The pit lane's limiter zone (PIT surface) beyond it."""
SPUR = _quad("4ROAD3", (10, 14, 4, 6))
"""A spur off the end of the A-to-B road (the lap road ends at x = 7)."""


def test_the_lap_road_stays_on_its_own_physics_where_the_pit_lane_overlaps(tmp_path):
    _, package = _package(tmp_path, PIT_LANE)
    meshes = physics_meshes(package)
    design = road_grid(_document())
    # Before the split, the edge in the overlap took the pit lane 2 cm up and the quads
    # straddled the step (the 0.010 m Cholla failure); the lap's own physics keeps it flat.
    _, mixed = conform(design, driving_surface(meshes))
    assert mixed.after_max_m == pytest.approx(PIT_LIFT_M / 2)
    road, others = road_surfaces(meshes, grid_cover(design))
    grid, report = conform(design, road, 0.01, others)
    assert report.passed, report.problems
    assert report.after_max_m == pytest.approx(0.0, abs=1e-9)
    assert np.allclose(grid.positions[:, :, 1], 0.0)


def test_only_meshes_the_lap_road_mostly_covers_are_the_laps_own(tmp_path):
    _, package = _package(tmp_path, PIT_LANE, LIMITER, SPUR)
    meshes = physics_meshes(package)
    cover = grid_cover(road_grid(_document()))
    assert [m.node.name for m in lap_meshes(meshes, cover)] == ["1ROAD0"]
    pit = next(m for m in meshes if m.node.name == "2ROAD1")
    assert uncovered(pit, cover).tolist() == [True, True]


def test_without_a_lap_mesh_every_driving_surface_is_the_road(tmp_path):
    _, package = _package(tmp_path)
    meshes = physics_meshes(package)
    far = _document()
    for sample in far["centreline"]["samples"]:
        sample["p"] = [100.0 + sample["s"], 0.3, 100.0]
    road, others = road_surfaces(meshes, grid_cover(road_grid(far)))
    assert others is None
    assert road.hit(5.0, 5.0) is not None


def test_copies_draw_every_other_road_mesh_and_what_the_lap_leaves_of_its_own(tmp_path):
    _, package = _package(tmp_path, PIT_LANE, LIMITER, SPUR)
    meshes = physics_meshes(package)
    grid = road_grid(_document())
    areas = lane_areas(meshes, grid_cover(grid))
    # The demo's 1ROAD0 is a 10 m quad of which the lap road covers the middle: each of
    # its two triangles has its centre under the road, so no part of it is copied.
    assert [(a.name, a.surface, len(a.indices)) for a in areas] == [
        ("2ROAD1", "ROAD", 6),
        ("3PIT2", "PIT", 6),
        ("4ROAD3", "ROAD", 6),
    ]
    assert covered_road(meshes, grid_cover(grid)) == ["1ROAD0"]
    runoff = with_lanes(RunoffBuild(()), meshes, grid, straight_edges())
    (surface,) = runoff.surfaces
    assert surface.style == LANE
    assert runoff.hidden == ("2ROAD1", "3PIT2", "4ROAD3")
    assert with_lanes(RunoffBuild(()), meshes[:1], grid, straight_edges()) == RunoffBuild(())


def test_a_lap_mesh_the_road_half_covers_has_its_uncovered_triangles_copied(tmp_path):
    wide = MeshSpec(
        "5ROAD4",
        [[1, 0, 3], [7, 0, 3], [7, 0, 7], [1, 0, 7], [7, 0, 20], [1, 0, 20]],
        [0, 1, 2, 0, 2, 3, 3, 2, 4, 3, 4, 5],
    )
    _, package = _package(tmp_path, wide)
    meshes = [m for m in physics_meshes(package) if m.node.name == "5ROAD4"]
    cover = grid_cover(road_grid(_document()))
    assert lap_meshes(meshes, cover) == meshes
    (area,) = lane_areas(meshes, cover)
    assert area.indices.tolist() == [3, 2, 4, 3, 4, 5]
    assert covered_road(meshes, cover) == []


def test_a_build_with_a_pit_lane_and_a_spur_hides_all_road_and_passes(tmp_path):
    source, package = _package(tmp_path, PIT_LANE, LIMITER, SPUR)
    plan = prepare(_document(), package)
    assert plan.conform.passed, plan.conform.problems
    report = export_package(plan, package, source, tmp_path / "out")
    assert report.passed, report.problems
    assert {"1ROAD0", "2ROAD1", "3PIT2", "4ROAD3"} <= set(report.hidden)
    assert report.warnings == []
    assert report.as_dict()["warnings"] == []
    after = load_package(open_source(report.folder))
    names = [n.name for m in after.models for n, _ in m.kn5.root.walk()]
    assert {f"{LANE.prefix}2ROAD1", f"{LANE.prefix}3PIT2", f"{LANE.prefix}4ROAD3"} <= set(names)


def test_without_the_copies_uncovered_road_keeps_drawing_with_a_warning(tmp_path):
    source, package = _package(tmp_path, PIT_LANE, SPUR)
    plan = without_stages(prepare(_document(), package), frozenset({"runoff"}))
    report = export_package(plan, package, source, tmp_path / "out")
    assert report.passed, report.problems
    assert "2ROAD1" not in report.hidden
    assert "1ROAD0" in report.hidden
    assert report.warnings == [
        "road mesh 2ROAD1 keeps the editor's surface: no polished road covers it",
        "road mesh 4ROAD3 keeps the editor's surface: no polished road covers it",
    ]
    meshes = physics_meshes(package)
    assert build_warnings(plan, meshes, frozenset(report.hidden)) == report.warnings
    assert kept_road_notes(meshes, frozenset({"1ROAD0", "2ROAD1", "4ROAD3"})) == []
    assert ExportOptions().choices.skip == frozenset()


def test_the_conform_falls_back_where_the_lap_has_no_road(tmp_path):
    _, package = _package(tmp_path, DummySpec("kerbs", children=[_quad("6KERB5", (0, 10, -2, 0))]))
    meshes = physics_meshes(package)
    document = _document()
    for sample in document["centreline"]["samples"]:
        sample["halfWidthLeft"] = 6.0  # why: the left edge reaches z = -1, over the kerb only
    design = road_grid(document)
    road, others = road_surfaces(meshes, grid_cover(design))
    _, report = conform(design, road, 0.01, others)
    assert report.misses == 0
    assert report.passed, report.problems
