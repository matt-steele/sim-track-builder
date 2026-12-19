"""Decal meshes: draped quads facing up, lit with the ground's slope, merged per area."""

import numpy as np

from decal_builders import decal_settings, footprints
from scatter_site import grid_triangles, site
from stb_plus.decals import decal_meshes, place_decals
from stb_plus.decals import mesh as mesh_module
from stb_plus.decals.mesh import KIND, chunk_numbers
from stb_plus.decals.mesh import grid_triangles as decal_grid
from stb_plus.decals.place import empty_placement
from stb_plus.scatter import GroundProbe

SITE = site()


def _meshes(settings=None, x=30.0, z=30.0, ground=None):
    """The decal meshes round a ring at (x, z) on the synthetic site."""
    settings = settings or decal_settings()
    placed = place_decals(settings, footprints(x, z), SITE)
    return decal_meshes(placed, settings, ground or SITE.ground, SITE.keepout), placed


def test_meshes_are_scatter_meshes_of_the_decal_kind_with_everything_per_vertex():
    meshes, placed = _meshes()
    assert sum(m.instances for m in meshes) == len(placed)
    for mesh in meshes:
        assert mesh.kind == KIND == "decal"
        assert mesh.texture == "decal"
        assert mesh.lod_out_m == 200.0
        assert mesh.layout is None
        assert len(mesh.positions) == len(mesh.uvs) == len(mesh.normals) == mesh.instances * 9
        assert mesh.triangles.max() < len(mesh.positions)
        assert len(mesh.triangles) == mesh.instances * 8


def test_decals_lie_just_above_level_ground_facing_up():
    (mesh, *_), _ = _meshes()
    assert np.allclose(mesh.positions[:, 1], 0.01)
    assert np.allclose(mesh.normals, [0.0, 1.0, 0.0], atol=1e-9)
    corners = mesh.positions[mesh.triangles]
    face = np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])
    assert (face[:, 1] > 0.0).all()


def test_decals_follow_a_slope_and_lean_their_normals_with_it():
    tilted = GroundProbe(grid_triangles((-100, 100), (-100, 100), 10.0, lambda x, z: 0.3 * x))
    (mesh, *_), _ = _meshes(ground=tilted)
    assert np.allclose(mesh.positions[:, 1], 0.3 * mesh.positions[:, 0] + 0.01, atol=1e-6)
    expected = np.array([-0.3, 1.0, 0.0]) / np.linalg.norm([-0.3, 1.0, 0.0])
    assert np.allclose(mesh.normals, expected, atol=1e-6)


def test_uvs_stay_inside_each_decals_atlas_cell_with_the_gutter():
    (mesh, *_), _ = _meshes()
    assert mesh.uvs[:, 0].min() >= 0.0
    assert mesh.uvs[:, 0].max() <= 1.0
    inset = 0.05 * 0.5
    assert mesh.uvs[:, 0].min() >= inset - 1e-9
    assert mesh.uvs[:, 0].max() <= 1.0 - inset + 1e-9


def test_decals_are_merged_per_plan_area_and_split_when_indices_run_out(monkeypatch):
    spread = {"rock": np.concatenate([footprints(20.0)["rock"], footprints(50.0)["rock"]])}
    settings = decal_settings()
    placed = place_decals(settings, spread, SITE)
    meshes = decal_meshes(placed, settings, SITE.ground, SITE.keepout)
    assert len({m.chunk for m in meshes}) >= 2
    assert len({m.name for m in meshes}) == len(meshes)
    monkeypatch.setattr(mesh_module, "MAX_MESH_VERTICES", 9 * 2)
    parts = decal_meshes(placed, settings, SITE.ground, SITE.keepout)
    assert len(parts) > len(meshes)
    assert max(m.instances for m in parts) <= 2
    assert any(m.name.count("_") > meshes[0].name.count("_") for m in parts)


def test_decals_with_a_corner_over_no_ground_or_the_road_are_dropped():
    # A ring right at the road's edge: decals reaching onto it are dropped, none sit on it.
    (mesh, *_), _ = _meshes(x=30.0, z=6.0)
    assert (mesh.positions[:, 2] > 5.0).all()
    assert decal_meshes(*_empty(), SITE.ground, SITE.keepout) == []


def _empty():
    """An empty placement and its settings."""
    return empty_placement(), decal_settings()


def test_chunk_numbers_rank_plan_areas_and_the_grid_is_wound_up():
    ring = np.concatenate([footprints(30.0, 10.0)["rock"], footprints(50.0, 10.0)["rock"]])
    placed = place_decals(decal_settings(), {"rock": ring}, SITE)
    numbers = chunk_numbers(placed, 20.0)
    assert set(numbers) == {0, 1}
    assert decal_grid(2).shape == (8, 3)
