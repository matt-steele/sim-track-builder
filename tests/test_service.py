"""Service roads: routed behind the barriers, laid on the ground, drawn as run-off (T-64, T-84).

Covers FR-25 (trackside detail from real-track rules), FR-22 (the road's own check,
proven on broken input) and FR-9 (CC0 library asphalt).
"""

from dataclasses import replace

import numpy as np
import pytest

from stb_plus.runoff import SERVICE, RoadMesh, TrackEdges, service_surface
from stb_plus.scatter import GroundProbe
from stb_plus.service import SETTINGS, RouteSite, build_service, route
from stb_plus.service.ribbon import (
    chunk_rows,
    cross_sections,
    grid_triangles,
    kn5_vertices,
    upward,
)
from stb_plus.service.route import (
    bridged,
    first_offsets,
    kept_rows,
    lap_length,
    outer_sides,
    outward,
    resampled,
    runs,
    signed_area,
    smoothed,
    tangents,
    windows,
)
from stb_plus.service.run import piece_problems


def _sheet(half: float, y: float = 0.0, tilt: float = 0.0) -> np.ndarray:
    """Two triangles of a square sheet of half-side `half` round the origin, y = y + tilt * x."""
    corners = [[-half, -half], [half, -half], [half, half], [-half, half]]
    p = np.array([[x, y + tilt * x, z] for x, z in corners])
    return np.array([[p[0], p[2], p[1]], [p[0], p[3], p[2]]])


def _ring(radius: float, half_width: float, rows: int = 200):
    """(edges (rows, 2, 2), s) of a circular closed road; column 0 is the outer edge."""
    angle = np.linspace(0.0, 2 * np.pi, rows, endpoint=False)
    unit = np.stack([np.cos(angle), np.sin(angle)], axis=1)
    edges = np.stack([unit * (radius + half_width), unit * (radius - half_width)], axis=1)
    return edges, angle * radius


def _road_ring(radius: float, half_width: float) -> np.ndarray:
    """Triangles of a flat ring of road between the two radii (keep-out)."""
    edges, _ = _ring(radius, half_width, 100)
    inner, outer = edges[:, 1], edges[:, 0]
    tris = []
    for i in range(len(edges)):
        j = (i + 1) % len(edges)
        a, b, c, d = outer[i], outer[j], inner[j], inner[i]
        tris += [[a, b, c], [a, c, d]]
    flat = np.array(tris)
    return np.concatenate([flat[..., :1], np.zeros((*flat.shape[:2], 1)), flat[..., 1:]], axis=2)


def _site(walls=None, ground=None, keepout=None) -> RouteSite:
    edges, _ = _ring(100.0, 6.0)
    return RouteSite(
        edges,
        True,
        GroundProbe(ground if ground is not None else _sheet(400.0)),
        GroundProbe(keepout if keepout is not None else _road_ring(100.0, 6.0)),
        np.zeros((0, 2)) if walls is None else walls,
    )


def test_plan_helpers_tangents_area_and_sides():
    square = np.array([[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]])
    assert signed_area(square) == pytest.approx(1.0)
    assert np.allclose(np.linalg.norm(tangents(square, closed=True), axis=1), 1.0)
    assert np.allclose(tangents(np.array([[0.0, 0.0], [2.0, 0.0]]), closed=False), [[1, 0], [1, 0]])
    edges, _ = _ring(100.0, 6.0)
    assert outer_sides(edges, True) == [0]
    assert outer_sides(edges[:, ::-1], True) == [1]
    assert outer_sides(edges, False) == [0, 1]
    # Normals point away from the centre on the outer side.
    normals = outward(edges, 0, True)
    assert (np.einsum("ij,ij->i", normals, edges[:, 0]) > 0).all()


def test_first_offsets_find_the_first_free_band_past_the_minimum():
    site = _site()
    offsets = first_offsets(site, 0, SETTINGS)
    assert np.allclose(offsets, SETTINGS.min_offset_m)
    # A wall ring 20 m out pushes the road past it and its clearance.
    angle = np.linspace(0.0, 2 * np.pi, 800, endpoint=False)
    wall = np.stack([np.cos(angle), np.sin(angle)], axis=1) * (106.0 + 16.0)
    pushed = first_offsets(_site(walls=wall), 0, SETTINGS)
    assert (pushed > 16.0 + SETTINGS.width_m / 2 + SETTINGS.clear_m).all()
    # No ground beyond the road: no offset at all.
    nothing = first_offsets(_site(ground=_road_ring(100.0, 6.0)), 0, SETTINGS)
    assert np.isnan(nothing).all()


def test_windows_wrap_and_smoothing_keeps_the_peaks_and_gaps():
    s = np.arange(0.0, 100.0, 10.0)
    near = windows(s, 15.0, 100.0)
    assert set(near[0]) == {0, 1, 9}
    assert set(windows(s, 15.0, None)[0]) == {0, 1}
    offsets = np.array([10.0, 10, 10, 30, 10, 10, 10, np.nan, 10, 10])
    out = smoothed(offsets, windows(s, 10.0, None))
    assert np.isnan(out[7])
    assert out[3] == pytest.approx(30.0)
    assert out[2] > 10.0
    assert out[0] == pytest.approx(10.0)


def test_runs_bridged_and_resampled():
    mask = np.array([True, True, False, True, True, False, False, False, True])
    assert [list(r) for r in runs(mask, closed=False)] == [[0, 1], [3, 4], [8]]
    # Closed: the stretch over the seam stays whole.
    assert [list(r) for r in runs(mask, closed=True)] == [[3, 4], [8, 0, 1]]
    assert list(runs(np.ones(3, bool), closed=True)[0]) == [0, 1, 2, 0]
    assert bridged(mask, 1, closed=False).tolist() == [True] * 5 + [False] * 3 + [True]
    assert bridged(np.zeros(3, bool), 5, closed=True).tolist() == [False] * 3
    assert not bridged(np.array([False, True]), 5, closed=False)[0]
    line = resampled(np.array([[0.0, 0.0], [0.0, 0.0], [10.0, 0.0]]), 3.0)
    assert len(line) == 5
    assert np.allclose(np.diff(line[:, 0]), 2.5)


def test_kept_rows_drop_steep_folded_and_blocked_rows():
    site = _site()
    line = site.edges[:, 0] + outward(site.edges, 0, True) * 20.0
    assert kept_rows(site, 0, line, SETTINGS).all()
    # A road that must turn more than it can (the fold test) is kept nowhere.
    assert not kept_rows(site, 0, line, replace(SETTINGS, min_turn=1.01)).any()
    # Steep ground everywhere (x tilt 0.5) fails the grade on most rows.
    steep = _site(ground=_sheet(400.0, tilt=0.5))
    assert not kept_rows(steep, 0, line, SETTINGS).all()
    gentle = kept_rows(steep, 0, line, replace(SETTINGS, max_grade=1.0, max_slope=1.0))
    assert gentle.all()
    # Ground steeper than `max_slope` carries no road, whatever the grade along it.
    assert not kept_rows(steep, 0, line, replace(SETTINGS, max_grade=1.0)).any()
    # A NaN offset row is never kept.
    holed = line.copy()
    holed[5] = np.nan
    assert not kept_rows(site, 0, holed, SETTINGS)[5]


def test_lap_length_closes_the_lap_and_is_none_when_open():
    site = _site()
    _, s = _ring(100.0, 6.0)
    assert lap_length(site, s) == pytest.approx(2 * np.pi * 100.0, rel=1e-3)
    assert lap_length(replace(site, closed=False), s) is None


def test_route_lays_a_closed_ring_behind_the_road():
    site = _site()
    _, s = _ring(100.0, 6.0)
    (piece,) = route(site, s, SETTINGS)
    radius = np.linalg.norm(piece, axis=1)
    assert np.allclose(radius, 106.0 + SETTINGS.min_offset_m, atol=0.5)
    steps = np.linalg.norm(np.diff(piece, axis=0), axis=1)
    assert steps.max() <= SETTINGS.step_m + 1e-6
    # Too short a road is dropped.
    assert route(site, s, replace(SETTINGS, min_piece_m=1e5)) == []


def test_cross_sections_stand_on_the_ground_with_the_lift_and_sink_their_skirts():
    ground = GroundProbe(_sheet(50.0, y=3.0, tilt=0.1))
    line = np.array([[0.0, 0.0], [0.0, 10.0], [0.0, 20.0]])
    sections = cross_sections(line, ground, SETTINGS)
    assert sections.shape == (3, SETTINGS.columns + 2, 3)
    road = sections[:, 1:-1]
    assert np.allclose(np.ptp(road[0, :, 0]), SETTINGS.width_m)
    assert np.allclose(np.ptp(sections[0, :, 0]), SETTINGS.width_m + 2 * SETTINGS.skirt_m)
    under = 3.0 + 0.1 * sections[..., 0]
    gap = sections[..., 1] - under
    assert gap[:, 1:-1].min() >= SETTINGS.lift_m - 1e-9
    assert gap[:, 1:-1].max() <= SETTINGS.lift_m + 0.1 * SETTINGS.footprint_m + 1e-9
    # The road's edges sit on the ground at their own spot, even uphill on a cross slope.
    assert gap[:, [1, -2]] == pytest.approx(np.full((3, 2), SETTINGS.lift_m))
    assert gap[:, [0, -1]] == pytest.approx(np.full((3, 2), -SETTINGS.sink_m))
    with pytest.raises(ValueError, match="no ground"):
        cross_sections(line + 500.0, ground, SETTINGS)


def test_grid_triangles_upward_vertices_and_chunks():
    triangles = grid_triangles(3, 2)
    assert triangles.shape == (4, 3)
    flat = np.array([[0, 0, 0], [1, 0, 0], [0, 0, 1], [1, 0, 1], [0, 0, 2], [1, 0, 2]], float)
    wound = upward(flat, triangles)
    p = flat[wound]
    assert (np.cross(p[:, 1] - p[:, 0], p[:, 2] - p[:, 0])[:, 1] > 0).all()
    vertices = kn5_vertices(flat.reshape(3, 2, 3))
    assert vertices.shape == (6, 11)
    assert np.allclose(vertices[:, 3:6], [0, 1, 0])
    assert np.allclose(vertices[:, 8:11], [1, 0, 0])
    assert [list(r) for r in chunk_rows(7, 2.0, 4.0)] == [[0, 1, 2], [2, 3, 4], [4, 5, 6]]
    assert [list(r) for r in chunk_rows(2, 2.0, 30.0)] == [[0, 1]]


def test_build_service_makes_meshes_the_runoff_draws():
    site = _site()
    _, s = _ring(100.0, 6.0)
    build = build_service(site, s)
    assert len(build.lines) == len(build.sections) == 1
    assert build.length_m == pytest.approx(2 * np.pi * (106.0 + SETTINGS.min_offset_m), rel=0.01)
    assert [r.name for r in build.roads][:2] == ["polish_service_000", "polish_service_001"]
    assert build.triangles.shape[1:] == (3, 3)
    assert len(build.centre.points) == len(build.lines[0])
    assert build.problems(site.ground, GroundProbe(_road_ring(100.0, 6.0))) == []
    surface = service_surface(list(build.roads), build.centre)
    assert surface is not None
    assert surface.style is SERVICE
    assert all(m.source == "" for m in surface.meshes)
    assert surface.material.id == "asphalt_sealed"
    uv = np.concatenate([m.vertices[:, 6:8] for m in surface.meshes])
    assert ((uv > 0) & (uv < 1)).all()
    # Nothing to route: no roads, no surface.
    empty = build_service(_site(ground=_road_ring(100.0, 6.0)), s)
    assert empty.roads == ()
    assert empty.length_m == 0
    assert len(empty.centre.points) == 0
    assert empty.triangles.shape == (0, 3, 3)
    assert service_surface([], TrackEdges(np.zeros((0, 2)), np.zeros(0))) is None


def test_piece_problems_flag_off_ground_floating_skirts_and_keepout():
    ground = GroundProbe(_sheet(20.0))
    keepout = GroundProbe(_sheet(2.0, y=0.0))
    section = np.array(
        [[[9.0, -0.05, 10.0], [10.0, 0.04, 10.0], [12.0, 0.04, 10.0], [13.0, -0.05, 10.0]]]
    )
    assert piece_problems(section, 0, (ground, GroundProbe(np.zeros((0, 3, 3))))) == []
    probes = (ground, keepout)
    assert "above the ground" in piece_problems(section + np.array([0, 1.0, 0]), 0, probes)[0]
    assert "off the ground" in piece_problems(section + np.array([50.0, 0, 0]), 1, probes)[0]
    proud = section.copy()
    proud[0, 0, 1] = 0.1
    assert "skirts" in piece_problems(proud, 3, probes)[0]
    deep = section.copy()
    deep[0, -1, 1] = -1.0
    assert "skirts" in piece_problems(deep, 3, probes)[0]
    over = section - np.array([10.0, 0.0, 10.0])
    assert "drivable" in piece_problems(over, 2, (ground, keepout))[-1]


def test_road_mesh_chunks_join_into_one_runoff_mesh():
    vertices = kn5_vertices(np.array([[[0, 0, 0], [1, 0, 0]], [[0, 0, 1], [1, 0, 1]]], dtype=float))
    road = RoadMesh(
        "polish_service_000",
        (vertices, vertices + np.array([5.0, 0, 0] + [0.0] * 8)),
        (
            upward(vertices[:, :3], grid_triangles(2, 2)).reshape(-1),
            upward(vertices[:, :3], grid_triangles(2, 2)).reshape(-1),
        ),
    )
    surface = service_surface([road], TrackEdges(np.array([[0.0, 0.0], [6.0, 0.0]]), np.zeros(2)))
    (mesh,) = surface.meshes
    assert len(mesh.vertices) == 8
    assert mesh.indices.max() == 7
