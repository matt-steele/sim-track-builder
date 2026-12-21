"""Barriers planned on the physics wall lines, and taken back from the scene (T-30, T-120)."""

from dataclasses import replace

import numpy as np
import pytest

from barrier_scene import placed_read, scene_reads, swept_read
from stb_plus.build import barrier_reads as reads_module
from stb_plus.build.barrier_frames import part_values
from stb_plus.build.barrier_parts import (
    ARMCO_BEAM_HEIGHT_M,
    ARMCO_BEAMS,
    ARMCO_POST_SPACING_M,
    CONCRETE,
    CRASH,
    CRASH_AD,
    CRASH_DEPTH_M,
    FENCE,
    FENCE_GAP_M,
    KINDS,
    LAYER_DEPTH_M,
    MAX_LAYERS,
    SECTIONS,
    STANDOFF,
    STEEL,
    TYRE_FACING_GAP_M,
    TYRE_RADIUS_M,
    TYRE_ROW_PITCH_M,
    TYRE_ROWS,
    TYRES,
    URETHANE,
    parts_for,
)
from stb_plus.build.barrier_reads import fit_barriers
from stb_plus.build.barriers import (
    FREE_REACH_M,
    WALL_FACE_TOLERANCE_M,
    BarrierReport,
    barrier_plan,
    keepout_points,
)
from stb_plus.build.edge_frames import track_of
from stb_plus.build.wall_lines import probe, wall_line, wall_lines
from test_build_edge_frames import circle_document, straight_document


def physics_wall(z, top=2.0, bottom=-0.3):
    """Positions and triangles of an editor-style vertical strip along x at `z`, 1 m apart."""
    xs = np.arange(-10.0, 40.5, 1.0)
    positions = []
    for value in xs:
        positions += [[value, top, z], [value, bottom, z]]
    triangles = []
    for i in range(len(xs) - 1):
        a, b, c, d = 2 * i, 2 * i + 1, 2 * i + 2, 2 * i + 3
        triangles += [[a, b, d], [a, d, c]]
    return np.array(positions), np.array(triangles)


def wall(**extra):
    base = {
        "id": "w1",
        "side": "left",
        "kind": "concrete",
        "offsetM": 3.0,
        "heightM": 1.0,
        "sRange": [1.0, 9.0],
    }
    return base | extra


def left_line():
    # Left of +X travel is -Z; a left wall 3 m beyond a 6 m half width stands at z = -9.
    return wall_line("01WALL1", *physics_wall(-9.0))


def face_normals(mesh):
    corners = mesh.positions[mesh.triangles]
    return np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])


def test_wall_line_groups_stations_and_reads_top_foot_and_segments():
    line = left_line()
    assert len(line.plan) == 51
    assert line.top.tolist() == [2.0] * 51
    assert line.bottom.tolist() == [-0.3] * 51
    assert len(line.segments) == 50


def test_wall_lines_keep_only_wall_meshes(monkeypatch):
    class Node:
        def __init__(self, name, mesh):
            self.name, self.mesh = name, mesh

    class Mesh:
        indices = np.array([0, 1, 2], dtype=np.uint16)

    class Physics:
        def __init__(self, surface, mesh):
            self.surface, self.node = surface, Node("01X", mesh)

        def world_positions(self):
            return np.array([[0.0, 1.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 0.0]])

    meshes = [Physics("WALL", Mesh()), Physics("ROAD", Mesh()), Physics("WALL", None)]
    (line,) = wall_lines(meshes)
    assert len(line.plan) == 2
    assert line.segments.tolist() == [[0, 1]]


def test_probe_finds_the_nearest_face_and_interpolates_its_heights():
    positions, triangles = physics_wall(-9.0, top=2.0)
    positions[positions[:, 0] > 10, 1] += 1.0  # the far end of the wall is a metre taller
    line = wall_line("01WALL1", positions, triangles)
    other = wall_line("02WALL2", *physics_wall(-20.0))
    found = probe([other, line], 10.5, -9.2)
    assert found.name == "01WALL1"
    assert found.distance_m == pytest.approx(0.2)
    assert found.top == pytest.approx(2.5)
    assert probe([wall_line("03WALL3", positions[:1], np.zeros((0, 3), int))], 0, 0) is None


def _plan(walls, document=None, lines=None):
    document = document or straight_document()
    return barrier_plan(walls, track_of(document), [left_line()] if lines is None else lines)


def test_a_wall_frame_stands_on_the_physics_face_with_its_top_and_foot():
    plan = _plan([wall()])
    assert plan.report.passed
    assert plan.report.walls == ("01WALL1",)
    assert plan.report.face_max_m < 1e-9
    (planned,) = plan.frames
    assert (planned.element, planned.kind) == ("w1", "concrete")
    frame = planned.frame
    assert frame.face[:, 2] == pytest.approx(-9.0)
    assert frame.out[:, 2] == pytest.approx(-1.0)
    assert (frame.top, frame.bottom) == (pytest.approx(2.0), pytest.approx(-0.3))
    assert frame.s[0] == pytest.approx(1.0)
    assert frame.reach == pytest.approx(FREE_REACH_M)


def test_the_shipped_concrete_wall_is_the_read_back_grid_capped():
    plan = _plan([wall()])
    (mesh,), report = fit_barriers(plan, scene_reads(plan))
    assert report == plan.report
    assert mesh.name == "polish_barrier_w1_0"
    assert mesh.material == CONCRETE
    # Nothing in front of the face (z = -9, the road is towards +z), top and foot exact.
    assert mesh.positions[:, 2].max() == pytest.approx(-9.0)
    assert (mesh.positions[:, 1].max(), mesh.positions[:, 1].min()) == pytest.approx((2.0, -0.3))
    # The grid's quads, then a four-triangle fan over each end.
    stations = len(plan.frames[0].frame.s)
    assert len(mesh.triangles) == 2 * 5 * (stations - 1) + 2 * 4


def test_shipped_faces_point_out_of_the_solid_on_both_sides():
    for side, z in (("left", -9.0), ("right", 7.0)):
        line = wall_line("01WALL1", *physics_wall(z))
        plan = _plan([wall(side=side)], lines=[line])
        (mesh,), _ = fit_barriers(plan, scene_reads(plan))
        inside = np.array([5.0, 0.8, z - 0.2 if side == "left" else z + 0.2])
        corners = mesh.positions[mesh.triangles]
        normals = face_normals(mesh)
        big = np.linalg.norm(normals, axis=1) > 1e-9
        away = corners.mean(axis=1) - inside
        assert np.all(np.sum(normals[big] * away[big], axis=1) > 0)


def test_every_kind_ships_its_parts():
    document = straight_document(count=12)
    walls = [wall(id=kind, kind=kind, sRange=[1.0, 21.0]) for kind in KINDS]
    plan = _plan(walls, document)
    meshes, report = fit_barriers(plan, scene_reads(plan))
    assert report.unread == 0
    for kind, parts in KINDS.items():
        made = [m for m in meshes if m.element == kind]
        assert {m.material for m in made} == {p.material for p in parts}
        for mesh in made:
            assert mesh.triangles.max() < len(mesh.positions)
            assert len(mesh.uvs) == len(mesh.positions)
    fence, back = (m for m in meshes if m.element == "catchFence" and m.material == FENCE)
    # The back panel stands just behind the front one, never on it.
    assert fence.positions[:, 2].max() == pytest.approx(-9.0)
    assert back.positions[:, 2].max() == pytest.approx(-9.0 - FENCE_GAP_M)


def test_every_part_draws_with_what_it_is_made_of():
    # T-36: the edges pack's materials, which the export adds itself (FR-7, FR-9).
    made_of = {kind: {p.material for p in parts} for kind, parts in KINDS.items()}
    assert made_of == {
        "concrete": {CONCRETE},
        "armco": {STEEL},
        "tyreWall": {URETHANE, TYRES},
        "catchFence": {FENCE, STEEL},
    }
    depths = {kind: max(p.depth_m for p in parts) for kind, parts in KINDS.items()}
    assert depths["tyreWall"] == pytest.approx(2.0)
    assert depths["concrete"] == pytest.approx(0.4)


def test_armco_is_three_butted_w_beams_about_three_feet_high():
    section = SECTIONS["armco"]
    # Front and back each hold three beams' points, sharing the joints (5 + 2 * 4).
    assert len(section) == 2 * (ARMCO_BEAMS * 4 + 1)
    # The lowest point is three beam heights down, and posts stand every 10 ft.
    assert section[:, 1].max() == pytest.approx(ARMCO_BEAMS * ARMCO_BEAM_HEIGHT_M)
    assert section[:, 1].min() == 0.0
    assert pytest.approx(3.0) == ARMCO_POST_SPACING_M


def test_each_part_tells_its_group_what_to_build():
    rail, posts = KINDS["armco"]
    assert part_values(rail, "left", 2.0) == {"Section": 1.0, "Flip": 0.0, "Tile": 2.0}
    assert part_values(rail, "right", 2.0)["Flip"] == 1.0
    front, back, _ = KINDS["catchFence"]
    assert part_values(front, "left", 1.0)["Section"] == 2.0
    assert part_values(back, "left", 1.0)["Flip"] == 1.0
    assert part_values(back, "right", 1.0)["Flip"] == 0.0
    assert part_values(posts, "right", 0.5) == {
        "Shape": 0.0, "Spacing": 3.0, "Along": 0.1, "Near": 0.06, "Far": 0.21,
        "Tile": 0.5, "Phase": 0.5,
    }  # fmt: skip
    assert part_values(KINDS["tyreWall"][1], "left", 1.0)["Shape"] == 1.0
    # Rows alternate their first stack by half a spacing, and a facing is swept.
    phases = [part_values(r, "left", 1.0)["Phase"] for r in KINDS["tyreWall"][1:]]
    assert phases == [0.5, 1.0, 0.5, 1.0]
    assert part_values(KINDS["tyreWall"][0], "left", 1.0)["Section"] == 4.0


def test_unknown_kind_is_refused():
    with pytest.raises(ValueError, match="unknown wall kind"):
        _plan([wall(kind="hedge")])


def test_a_wall_with_no_physics_wall_under_it_is_a_miss():
    far = wall_line("01WALL1", *physics_wall(-30.0))
    plan = _plan([wall()], lines=[far])
    assert plan.report.misses == 6
    assert not plan.report.passed
    # It is still planned, from the document's height above the centreline.
    assert plan.frames[0].frame.top == pytest.approx(2.0)


def test_empty_stretches_are_skipped_and_short_placed_parts_build_nothing():
    plan = _plan([wall(sRange=[30.0, 40.0]), wall(id="w2", kind="tyreWall", sRange=[1.0, 1.2])])
    assert (plan.report.barriers, plan.report.skipped) == (1, 1)
    meshes, report = fit_barriers(plan, scene_reads(plan))
    # The short wall's rows of stacks build nothing; only its plain facing remains.
    assert [m.name for m in meshes] == ["polish_barrier_w2_facing_0"]
    assert report.passed


def test_report_fails_beyond_the_face_tolerance_or_with_an_unbuilt_part():
    report = BarrierReport(1, 0, 0, WALL_FACE_TOLERANCE_M * 2, (), WALL_FACE_TOLERANCE_M)
    assert not report.passed
    assert not replace(report, face_max_m=0.0, unread=1).passed


def test_a_planned_part_the_scene_did_not_build_fails_the_report():
    plan = _plan([wall(kind="armco")])
    rail, posts = scene_reads(plan)
    meshes, report = fit_barriers(plan, [rail])
    assert {m.name for m in meshes} == {"polish_barrier_w1_rail_0"}
    assert (report.unread, report.passed) == (1, False)
    # A read of the wrong kind for its part is no build either.
    wrong = swept_read(plan.frames[0], KINDS["armco"][0])
    _, report = fit_barriers(plan, [rail, replace(wrong, part="posts")])
    assert report.unread == 1
    assert fit_barriers(plan, [rail, posts])[1].passed


def test_long_placed_parts_split_into_chunks(monkeypatch):
    monkeypatch.setattr(reads_module, "EDGE_CHUNK_M", 5.0)
    plan = _plan([wall(kind="tyreWall", sRange=[1.0, 21.0])], straight_document(count=12))
    (planned,) = plan.frames
    read = placed_read(planned, planned.parts[1])
    meshes, _ = fit_barriers(plan, [read])
    assert [m.name for m in meshes] == [f"polish_barrier_w1_tyres_0_{i}" for i in range(4)]
    assert sum(len(m.triangles) for m in meshes) == len(read.triangles)
    for mesh in meshes:
        assert mesh.triangles.max() == len(mesh.positions) - 1


def test_the_scatter_keeps_clear_of_the_face_and_how_deep_the_parts_reach():
    plan = _plan([wall(kind="tyreWall")])
    points = keepout_points(plan)
    # The face, then the far side of each of the four rows of stacks.
    fars = {
        round(-9.0 - TYRE_FACING_GAP_M - k * TYRE_ROW_PITCH_M - 2.0 * TYRE_RADIUS_M, 6)
        for k in range(TYRE_ROWS)
    }
    assert set(np.round(points[:, 1], 6)) == {-9.0, *fars}
    # Stations and mid-chords along the wall, at each depth.
    assert len(points) == (1 + TYRE_ROWS) * (2 * len(plan.frames[0].frame.s) - 1)
    assert keepout_points(None).shape == (0, 2)
    assert keepout_points(_plan([wall(sRange=[30.0, 40.0])])).shape == (0, 2)


def test_barrier_on_a_tight_bend_is_narrowed_not_folded():
    # Extreme input: a wall inside a 6 m bend with its face 0.3 m from the bend's centre,
    # so the concrete's 0.4 m back would reach past it.
    document = circle_document(radius=6.0, count=48)
    angles = np.linspace(0, 2 * np.pi, 200, endpoint=False)
    ring = np.c_[0.3 * np.cos(angles), np.zeros(200), -0.3 * np.sin(angles)]
    positions = np.repeat(ring, 2, axis=0)
    positions[1::2, 1] = -0.3
    positions[0::2, 1] = 1.0
    triangles = [[2 * i, 2 * i + 1, (2 * i + 3) % 400] for i in range(200)]
    line = wall_line("01WALL1", positions, np.array(triangles))
    plan = _plan([wall(offsetM=0.7, sRange=[0.0, 20.0])], document, [line])
    assert plan.report.misses == 0
    assert plan.frames[0].frame.reach.max() < 0.4
    (mesh,), _ = fit_barriers(plan, scene_reads(plan))
    rows = mesh.positions.reshape(-1, 6, 3)
    # Every column stops short of the bend's centre instead of crossing it.
    assert np.all(np.linalg.norm(rows[:, :, [0, 2]], axis=2) > 0.02)


def test_each_layer_is_a_crash_block_then_standoffs_and_the_rails_move_back():
    parts = {p.part: p for p in parts_for("armco", 2)}
    assert list(parts) == ["crash_0", "standoff_0", "crash_1", "standoff_1", "rail", "posts"]
    # Layer k stands LAYER_DEPTH_M deeper than k - 1: crash, then standoffs behind it.
    assert SECTIONS["crash_1"][:, 0].min() == pytest.approx(LAYER_DEPTH_M)
    assert SECTIONS["crash_1"][:, 0].max() == pytest.approx(LAYER_DEPTH_M + CRASH_DEPTH_M)
    assert parts["standoff_1"].size[1:] == pytest.approx(
        (LAYER_DEPTH_M + CRASH_DEPTH_M, 2 * LAYER_DEPTH_M)
    )
    # The rails and posts start behind the last layer.
    assert parts["rail"].section == "armco_2"
    assert SECTIONS["armco_2"][:, 0].min() == pytest.approx(2 * LAYER_DEPTH_M)
    assert parts["posts"].size[1] > 2 * LAYER_DEPTH_M
    assert {parts[p].material for p in ("crash_0", "crash_1")} == {CRASH}
    assert {parts[p].material for p in ("standoff_0", "standoff_1")} == {STANDOFF}


def test_the_ad_surface_goes_on_the_outermost_crash_block_only():
    parts = {p.part: p for p in parts_for("armco", 3, ad=True)}
    assert parts["crash_0"].material == CRASH_AD
    assert parts["crash_1"].material == parts["crash_2"].material == CRASH
    # Without layers there is nothing to put an ad on.
    assert parts_for("armco", 0, ad=True) == KINDS["armco"]


def test_layers_belong_to_a_metal_barrier_within_the_limit():
    assert parts_for("concrete") == KINDS["concrete"]
    for kind, layers in (("tyreWall", 1), ("armco", MAX_LAYERS + 1), ("armco", -1)):
        with pytest.raises(ValueError, match="diffusion layers"):
            parts_for(kind, layers)


def test_a_layered_barrier_is_planned_shipped_and_kept_clear_of_by_its_full_depth():
    document = straight_document(count=12)
    plan = _plan([wall(kind="armco", layers=3, adSurface=True, sRange=[1.0, 21.0])], document)
    assert (plan.frames[0].layers, plan.frames[0].ad) == (3, True)
    meshes, report = fit_barriers(plan, scene_reads(plan))
    assert report.unread == 0
    assert {m.material for m in meshes} == {CRASH_AD, CRASH, STANDOFF, STEEL}
    # The scatter keeps clear of the rails behind all three layers.
    reach = {round(-9.0 - d, 6) for d in (0.0, 3 * LAYER_DEPTH_M + 0.21)}
    assert reach <= set(np.round(keepout_points(plan)[:, 1], 6))
    with pytest.raises(ValueError, match="diffusion layers"):
        _plan([wall(kind="concrete", layers=1)])
