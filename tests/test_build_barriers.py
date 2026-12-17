"""Barriers on the physics wall lines (T-30; FR-7, NFR-7)."""

import numpy as np
import pytest

from stb_plus.build import barriers as barriers_module
from stb_plus.build.barrier_parts import (
    CONCRETE,
    FENCE,
    KINDS,
    STEEL,
    TYRE_SPACING_M,
    TYRES,
    _post,
)
from stb_plus.build.barrier_shapes import (
    CONCRETE_SECTION,
    FENCE_GAP_M,
    TYRE_SIDES,
    Placement,
    box,
    perimeter_v,
    section_heights,
    tyre_stack,
)
from stb_plus.build.barriers import (
    WALL_FACE_TOLERANCE_M,
    BarrierReport,
    barrier_meshes,
    build_barriers,
    wall_frame,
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


def test_section_heights_and_perimeter():
    top, bottom = np.array([2.0]), np.array([-0.3])
    heights = section_heights(CONCRETE_SECTION, top, bottom)
    assert heights[0].tolist() == pytest.approx([-0.3, 1.95, 2.0, 2.0, 1.95, -0.3])
    v = perimeter_v(CONCRETE_SECTION, heights)
    assert v[0, 0] == 0.0
    assert v[0, 1] == pytest.approx(2.25)
    assert np.all(np.diff(v[0]) >= 0)


def test_box_is_closed_on_five_sides_and_faces_outward():
    where = Placement(np.zeros(3), np.array([0.0, 0.0, 1.0]), np.array([1.0, 0.0, 0.0]), 1.0)
    post = box(where, 0.2, (0.1, 0.3))
    assert post.positions.shape == (20, 3)
    assert post.triangles.shape == (10, 3)
    # UVs in metres: faces along are 0.2 wide, faces across 0.2 (0.1 to 0.3), all 1 m tall.
    assert post.uvs[:, 0].max() == pytest.approx(0.2)
    assert post.uvs[:16, 1].max() == pytest.approx(1.0)
    assert post.uvs[16:].max() == pytest.approx(0.2)
    assert post.positions[:, 2].min() == pytest.approx(0.1)
    centre = np.array([0.0, 0.5, 0.2])
    corners = post.positions[post.triangles]
    away = corners.mean(axis=1) - centre
    assert np.all(np.sum(face_normals(post) * away, axis=1) > 0)
    assert _post((0.2, (0.1, 0.3)), where).positions.tolist() == post.positions.tolist()


def test_tyre_stack_touches_the_face_and_is_capped():
    where = Placement(np.zeros(3), np.array([0.0, 0.0, 1.0]), np.array([1.0, 0.0, 0.0]), 0.9)
    stack = tyre_stack(where)
    assert stack.positions.shape == (3 * TYRE_SIDES + 3, 3)
    # UVs in metres: u runs the whole way round without wrapping back, v up the side.
    side = stack.uvs[: 2 * (TYRE_SIDES + 1)]
    assert np.all(np.diff(side[: TYRE_SIDES + 1, 0]) > 0)
    assert side[TYRE_SIDES, 0] == pytest.approx(2.0 * np.pi * 0.3)
    assert sorted(set(side[:, 1].tolist())) == [0.0, 0.9]
    corners = stack.uvs[stack.triangles[: 2 * TYRE_SIDES], 0]
    assert np.all(np.ptp(corners, axis=1) < 2.0 * np.pi * 0.3 / 2.0)
    assert stack.positions[:, 2].min() == pytest.approx(0.0)
    assert stack.positions[:, 1].max() == pytest.approx(0.9)
    normals = face_normals(stack)
    cap = normals[-TYRE_SIDES:]
    assert np.all(cap[:, 1] > 0)


def test_concrete_wall_stands_on_the_physics_face_with_its_top_and_foot():
    document = straight_document()
    meshes, report = build_barriers([wall()], track_of(document), [left_line()])
    assert report.passed
    assert report.walls == ("01WALL1",)
    assert report.face_max_m < 1e-9
    (mesh,) = meshes
    assert mesh.name == "polish_barrier_w1_0"
    assert mesh.material == CONCRETE
    # Nothing in front of the face (z = -9, the road is towards +z), top and foot exact.
    assert mesh.positions[:, 2].max() == pytest.approx(-9.0)
    assert mesh.positions[:, 1].max() == pytest.approx(2.0)
    assert mesh.positions[:, 1].min() == pytest.approx(-0.3)
    # UVs in metres: u is the distance along (the wall starts at s = 1), v round it.
    assert mesh.uvs[:, 0].min() == pytest.approx(1.0)
    assert mesh.uvs[:, 1].max() > 2.0


def test_concrete_faces_point_out_of_the_solid_on_both_sides():
    document = straight_document()
    for side, z in (("left", -9.0), ("right", 7.0)):
        line = wall_line("01WALL1", *physics_wall(z))
        (mesh,), _ = build_barriers([wall(side=side)], track_of(document), [line])
        inside = np.array([5.0, 0.8, z - 0.2 if side == "left" else z + 0.2])
        corners = mesh.positions[mesh.triangles]
        normals = face_normals(mesh)
        big = np.linalg.norm(normals, axis=1) > 1e-9
        away = corners.mean(axis=1) - inside
        assert np.all(np.sum(normals[big] * away[big], axis=1) > 0)


def test_every_kind_builds_its_parts():
    document = straight_document(count=12)
    track = track_of(document)
    (frame, _) = wall_frame(wall(sRange=[1.0, 21.0]), track, [left_line()])
    for kind, parts in KINDS.items():
        meshes = barrier_meshes(wall(kind=kind), frame)
        assert {m.material for m in meshes} == {p.material for p in parts}
        for mesh in meshes:
            assert mesh.triangles.max() < len(mesh.positions)
            assert len(mesh.uvs) == len(mesh.positions)
    tyres = barrier_meshes(wall(kind="tyreWall"), frame)
    assert len(tyres[0].positions) == (3 * TYRE_SIDES + 3) * len(
        np.arange(1.0 + TYRE_SPACING_M / 2, 21.0, TYRE_SPACING_M)
    )
    fence, back, fence_posts = barrier_meshes(wall(kind="catchFence"), frame)
    # The back panel stands just behind the front one, never on it.
    assert fence.positions[:, 2].max() == pytest.approx(-9.0)
    assert back.positions[:, 2].max() == pytest.approx(-9.0 - FENCE_GAP_M)
    assert (fence.material, fence_posts.material) == (FENCE, STEEL)
    rail, posts = barrier_meshes(wall(kind="armco"), frame)
    assert {rail.material, posts.material} == {STEEL}
    # The rail's v runs round the W-beam (about 0.7 m of steel), no longer one band.
    assert rail.uvs[:, 1].max() > 0.6


def test_every_part_draws_with_what_it_is_made_of():
    # T-36: the edges pack's materials, which the export adds itself (FR-7, FR-9).
    made_of = {kind: {p.material for p in parts} for kind, parts in KINDS.items()}
    assert made_of == {
        "concrete": {CONCRETE},
        "armco": {STEEL},
        "tyreWall": {TYRES},
        "catchFence": {FENCE, STEEL},
    }


def test_unknown_kind_is_refused():
    (frame, _) = wall_frame(wall(), track_of(straight_document()), [left_line()])
    with pytest.raises(ValueError, match="unknown wall kind"):
        barrier_meshes(wall(kind="hedge"), frame)


def test_a_wall_with_no_physics_wall_under_it_is_a_miss():
    document = straight_document()
    far = wall_line("01WALL1", *physics_wall(-30.0))
    meshes, report = build_barriers([wall()], track_of(document), [far])
    assert report.misses == 6
    assert not report.passed
    # It is still built, from the document's height above the centreline.
    assert meshes[0].positions[:, 1].max() == pytest.approx(2.0)


def test_empty_stretches_are_skipped_and_short_placed_parts_build_nothing():
    document = straight_document()
    track = track_of(document)
    meshes, report = build_barriers(
        [wall(sRange=[30.0, 40.0]), wall(id="w2", kind="tyreWall", sRange=[1.0, 1.2])],
        track,
        [left_line()],
    )
    assert (report.barriers, report.skipped) == (1, 1)
    assert meshes == []


def test_report_fails_beyond_the_face_tolerance():
    report = BarrierReport(1, 0, 0, WALL_FACE_TOLERANCE_M * 2, (), WALL_FACE_TOLERANCE_M)
    assert not report.passed


def test_long_placed_parts_split_into_chunks(monkeypatch):
    monkeypatch.setattr(barriers_module, "EDGE_CHUNK_M", 5.0)
    document = straight_document(count=12)
    (frame, _) = wall_frame(wall(sRange=[1.0, 21.0]), track_of(document), [left_line()])
    meshes = barrier_meshes(wall(kind="tyreWall"), frame)
    assert [m.name for m in meshes] == [f"polish_barrier_w1_{i}" for i in range(4)]


def test_barrier_on_a_tight_bend_is_narrowed_not_folded():
    # Extreme input: a wall inside a 6 m bend with its face 0.3 m from the bend's centre,
    # so the concrete's 0.4 m back would reach past it.
    document = circle_document(radius=6.0, count=48)
    track = track_of(document)
    angles = np.linspace(0, 2 * np.pi, 200, endpoint=False)
    ring = np.c_[0.3 * np.cos(angles), np.zeros(200), -0.3 * np.sin(angles)]
    positions = np.repeat(ring, 2, axis=0)
    positions[1::2, 1] = -0.3
    positions[0::2, 1] = 1.0
    triangles = [[2 * i, 2 * i + 1, (2 * i + 3) % 400] for i in range(200)]
    line = wall_line("01WALL1", positions, np.array(triangles))
    meshes, report = build_barriers([wall(offsetM=0.7, sRange=[0.0, 20.0])], track, [line])
    assert report.misses == 0
    rows = meshes[0].positions.reshape(-1, 6, 3)
    # Every column stops short of the bend's centre instead of crossing it.
    assert np.all(np.linalg.norm(rows[:, :, [0, 2]], axis=2) > 0.02)
