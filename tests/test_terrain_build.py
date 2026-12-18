"""The terrain mesh round the editor's ground: shared border, rings, heights (FR-18)."""

import json
from pathlib import Path

import numpy as np
import pytest

from stb_plus.build import physics_meshes
from stb_plus.core import load_package, open_source
from stb_plus.terrain import (
    HeightModel,
    TerrainOptions,
    TerrainSources,
    build_terrain,
    detailed_distances,
    ground_border,
    heightmap_field,
    ring_distances,
)
from terrain_builders import artefact, sheet

CHOLLA = Path(__file__).resolve().parents[1] / "contract/fixtures/cholla_ridge"


def doubled_areas(positions, triangles):
    a, b, c = (positions[triangles[:, k]] for k in range(3))
    return np.cross(b - a, c - a)[:, 1]


def test_ring_steps_grow_and_end_at_the_reach():
    rings = ring_distances(4.0, 2.0, 30.0)
    assert [d for d, _ in rings] == [4.0, 12.0, 30.0]
    assert ring_distances(4.0, 1.0, 8.0) == [(4.0, 4.0), (8.0, 4.0)]


@pytest.mark.parametrize(
    ("first", "growth", "reach"), [(0.0, 1.2, 9.0), (1.0, 0.9, 9.0), (1.0, 1.2, 0.0)]
)
def test_ring_steps_refuse_bad_settings(first, growth, reach):
    with pytest.raises(ValueError, match="ring steps"):
        ring_distances(first, growth, reach)


def test_flat_square_ground_gets_a_flat_ring_sharing_its_border():
    ground = sheet((0.0, 40.0, -40.0, 0.0), 8, height=5.0)
    built = build_terrain(
        [ground], TerrainSources(), TerrainOptions(reach_m=100.0, relief_detail=False, erosion=None)
    )
    border = ground_border([ground])
    assert built.border_count == len(border)
    assert {tuple(p) for p in built.positions[: built.border_count]} == {tuple(p) for p in border}
    assert np.allclose(built.positions[:, 1], 5.0)
    assert np.all(doubled_areas(built.positions, built.triangles) > 0.0)
    assert built.distance_m.max() == pytest.approx(100.0)
    assert built.rings == len(detailed_distances(5.0, TerrainOptions(reach_m=100.0)))


def test_far_ground_takes_the_artefact_heights_relative_to_the_border():
    ground = sheet((0.0, 40.0, -40.0, 0.0), 4, height=5.0)
    source = artefact(origin=(-2000.0, -2000.0), spacing=100.0, shape=(41, 41), height=700.0)
    source.heights[20:, :] = 720.0  # the north half is 20 m higher
    options = TerrainOptions(
        reach_m=1000.0,
        heights=HeightModel(hold_m=10.0, blend_m=50.0),
        relief_detail=False,
        erosion=None,
    )
    built = build_terrain([ground], TerrainSources(artefact=source), options)
    far = built.distance_m > 100.0
    north = -built.positions[:, 2] > 300.0
    south = -built.positions[:, 2] < -300.0
    # The border sits on the south half's edge row (north 0..40), so its median is 720.
    assert np.allclose(built.positions[far & north, 1], 5.0)
    assert np.allclose(built.positions[far & south, 1], -15.0)
    assert built.land_cover.classes_at(np.array([0.0]), np.array([0.0]))[0] == 60


def test_cholla_terrain_meets_the_physics_ground_and_faces_up():
    document = json.loads((CHOLLA / "cholla_ridge.stb-intermediate.json").read_text())
    package = load_package(open_source(CHOLLA / "cholla_ridge_ac.zip"))
    pieces = [
        (m.world_positions(), m.node.mesh.indices.reshape(-1, 3))
        for m in physics_meshes(package)
        if m.surface != "WALL"
    ]
    built = build_terrain(pieces, TerrainSources(heights=heightmap_field(document, CHOLLA)))
    border = built.positions[: built.border_count]
    physics = {tuple(p) for p, _ in pieces for p in p}
    assert all(tuple(p) in physics for p in border)
    assert np.all(doubled_areas(built.positions, built.triangles) > 0.0)
    # Every vertex but the border's is used, and the mesh stays under 65,536 per chunk later.
    assert len(np.unique(built.triangles)) == len(built.positions)
    assert len(built.positions) < 40_000
    # The ring next to the border continues it: its rise from the nearest border vertex
    # is the document's own rise there, give or take 0.5 m.
    distance = built.distance_m
    ring = built.positions[distance == distance[distance > 0].min()]
    gaps = np.sum((ring[:, None, [0, 2]] - border[None, :, [0, 2]]) ** 2, axis=2)
    nearest = border[np.argmin(gaps, axis=1)]
    field = heightmap_field(document, CHOLLA)
    rise = field.bilinear(ring[:, 0], ring[:, 2]) - field.bilinear(nearest[:, 0], nearest[:, 2])
    assert np.abs(ring[:, 1] - nearest[:, 1] - rise).max() < 0.5


def test_rings_stay_fine_where_the_documents_heights_count():
    options = TerrainOptions(reach_m=1000.0, detail_m=10.0)
    rings = detailed_distances(4.0, options)
    steps = {round(d, 6): s for d, s in rings}
    near = [s for d, s in rings if d <= 400.0]
    assert max(near) <= 10.0 + 1e-9
    assert 400.0 in steps  # a ring exactly where the document's heights stop counting
    assert rings[-1][0] == pytest.approx(1000.0)
    assert next(s for d, s in rings if d > 400.0) > 10.0  # then growing again
    # A reach inside the detailed zone ends there, with no sliver ring.
    short = detailed_distances(4.0, TerrainOptions(reach_m=25.0))
    assert short[-1][0] == pytest.approx(25.0)
    assert min(s for _, s in short) >= 4.0
