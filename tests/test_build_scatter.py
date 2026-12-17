"""Scatter in the build plan, the kn5 and the written package (T-41; FR-8, FR-13, FR-22)."""

from dataclasses import replace
from types import SimpleNamespace

import numpy as np
import pytest

from builders import MeshSpec, kn5_bytes, package_files, sample_tree, write_folder
from stb_plus.build import (
    ROAD_GROUP,
    GroundExtras,
    export_package,
    physics_meshes,
    prepare,
    prepare_terrain,
    scatter_licences,
    scatter_objects,
    scatter_site,
    terrain_extras,
    track_scatter,
    with_scatter,
    with_terrain_scatter,
)
from stb_plus.build.edge_mesh import EdgeMesh
from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.kn5_scatter import scatter_kn5, scatter_material, scatter_node
from stb_plus.build.scatter_site import barrier_points, wall_points
from stb_plus.core import load_package, open_source
from stb_plus.core.source import FolderSource
from stb_plus.scatter import (
    BandMix,
    ScatterLook,
    Site,
    build_scatter,
    load_scatter_pack,
    regional_scatter,
)
from stb_plus.terrain import TerrainOptions, TerrainSources
from test_build_kn5_export import _document

GRASS = MeshSpec(
    "1GRASS0",
    [[-40, 0, -40], [50, 0, -40], [50, 0, 50], [-40, 0, 50]],
    [0, 2, 1, 0, 3, 2],
    material_id=1,
)
WALL = MeshSpec(
    "1WALL0", [[-40, 0, 30], [50, 0, 30], [50, 2, 30], [-40, 2, 30]], [0, 1, 2, 0, 2, 3], 2
)


def _package(tmp_path, extra=(GRASS, WALL)):
    files = package_files()
    tree = sample_tree()
    tree.children += list(extra)
    files["demo.kn5"] = kn5_bytes(tree, materials=("road", "grass", "wall_concrete"))
    return load_package(FolderSource(write_folder(tmp_path / "demo", files)))


def test_the_site_stands_on_grass_and_keeps_off_every_other_surface(tmp_path):
    plan = prepare(_document(), _package(tmp_path))
    site = scatter_site(plan.grid, physics_meshes(_package(tmp_path)))
    assert site.ground.probe(np.array([20.0]), np.array([20.0])).hit.all()
    assert site.keepout.probe(np.array([5.0]), np.array([5.0])).hit.all()
    assert not site.keepout.probe(np.array([20.0]), np.array([20.0])).hit.any()
    assert len(site.edges) == 2 * len(plan.grid.s)
    assert np.abs(site.walls[:, 1] - 30.0).max() < 1e-9


def test_prepare_scatters_the_grass_clear_of_the_road_and_the_wall(tmp_path):
    plan = prepare(_document(), _package(tmp_path))
    scatter = plan.scatter
    assert scatter is not None
    assert scatter.counts["grass"] > 0
    assert scatter.problems() == []
    for mesh in scatter.meshes:
        assert not (np.abs(mesh.positions[:, 2] - 30.0) < 0.5).any()
    objects = scatter_objects(plan)
    assert [o.name for o in objects] == [m.name for m in scatter.meshes]
    assert objects[0].tags["stb_role"] == "scatter"
    assert scatter_objects(replace(plan, scatter=None)) == []


def test_no_grass_means_no_scatter(tmp_path):
    package = _package(tmp_path, extra=())
    plan = prepare(_document(), package)
    assert plan.scatter.meshes == []
    assert scatter_licences(plan.scatter) == {}
    models = [PolishedModel(m.file, m.kn5) for m in package.models]
    assert with_scatter(models, plan.scatter) is models
    assert with_scatter(models, None) is models


def test_wall_points_lie_along_every_edge_at_most_a_step_apart():
    triangle = np.array([[[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [10.0, 3.0, 0.0]]])
    points = wall_points(triangle)
    xs = np.sort(points[:, 0])
    assert xs[0] == 0.0
    assert xs[-1] == 10.0
    assert np.diff(xs).max() <= 1.0 + 1e-9
    assert len(wall_points(np.zeros((0, 3, 3)))) == 0


def _written(tmp_path):
    package = _package(tmp_path)
    plan = prepare(_document(), package)
    source = FolderSource(tmp_path / "demo")
    report = export_package(plan, package, source, tmp_path / "out")
    return plan, report, load_package(open_source(report.folder))


def test_export_adds_one_group_per_kind_with_stock_materials_and_the_licence(tmp_path):
    plan, report, after = _written(tmp_path)
    assert report.passed, report.problems
    assert report.scatter == plan.scatter.counts
    assert report.as_dict()["scatter"] == plan.scatter.counts
    kn5 = after.models[0].kn5
    names = [child.name for child in kn5.root.children]
    kinds = list(dict.fromkeys(m.kind for m in plan.scatter.meshes))
    scatter_groups = [n for n in names if n.startswith("polish_scatter_")]
    assert scatter_groups == [f"polish_scatter_{k}" for k in kinds]
    assert names.index(ROAD_GROUP) < names.index(f"polish_scatter_{kinds[0]}")
    scatter_materials = [m for m in kn5.materials if m.name.startswith("polish_scatter_")]
    shaders = {m.name: m.shader for m in scatter_materials}
    assert set(shaders.values()) <= {"ksPerPixel", "ksPerPixelNM", "ksPerPixelAT"}
    textures = {t.name for t in kn5.textures}
    for material in scatter_materials:
        assert set(material.samplers.values()) <= textures
        assert material.alpha_tested == (material.shader == "ksPerPixelAT")
    # An untagged track with no land cover gets the registry's default pack.
    assert report.scatter_pack == {
        "pack": "tier2_scatter_temperate",
        "region": "temperate",
        "reason": "default",
    }
    assert report.as_dict()["scatterPack"] == report.scatter_pack
    assert (report.folder / "LICENSES" / "tier2_scatter_temperate.txt").is_file()
    group = next(c for c in kn5.root.children if c.name == f"polish_scatter_{kinds[0]}")
    assert group.children[0].mesh.lod_out > 0  # the preset's distance for the group


def test_scatter_goes_only_into_the_model_holding_the_road(tmp_path):
    plan = prepare(_document(), _package(tmp_path))
    bare = PolishedModel("other.kn5", replace(_package(tmp_path).models[0].kn5))
    with pytest.raises(ValueError, match="no model holds"):
        with_scatter([bare], plan.scatter)


def test_scatter_kn5_refuses_names_it_would_clash_with(tmp_path):
    plan = prepare(_document(), _package(tmp_path))
    kn5 = _package(tmp_path).models[0].kn5
    once = scatter_kn5(kn5, plan.scatter)
    with pytest.raises(ValueError, match="already has"):
        scatter_kn5(once, plan.scatter)


def test_scatter_materials_follow_their_looks():
    plain = scatter_material(ScatterLook("pebble"))
    assert (plain.shader, plain.alpha_tested) == ("ksPerPixel", False)
    assert plain.samplers == {"txDiffuse": "polish_scatter_pebble.dds"}
    assert plain.properties["ksSpecular"] < 0.1
    rock = scatter_material(ScatterLook("rock", "ksPerPixelNM", normal="rockNormal"))
    assert rock.samplers == {
        "txDiffuse": "polish_scatter_rock.dds",
        "txNormal": "polish_scatter_rockNormal.dds",
    }
    assert rock.sampler_slots == {"txDiffuse": 0, "txNormal": 1}
    leaf = scatter_material(ScatterLook("shrub", "ksPerPixelAT", alpha_ref=0.5))
    assert leaf.alpha_tested is True
    assert leaf.properties["ksAlphaRef"] == 0.5


def test_scatter_nodes_keep_their_own_normals_and_shadow_setting(tmp_path):
    plan = prepare(_document(), _package(tmp_path))
    mesh = plan.scatter.meshes[0]
    assert scatter_node(mesh, 3, shadows=False).mesh.cast_shadows is False
    node = scatter_node(mesh, 3)
    assert node.mesh.cast_shadows is True
    assert node.mesh.material_id == 3
    assert len(node.mesh.indices) == 3 * len(mesh.triangles)
    up = np.tile([0.0, 1.0, 0.0], (len(mesh.positions), 1))
    own = scatter_node(replace(mesh, normals=up), 3).mesh.vertices
    np.testing.assert_allclose(own[:, 3:6], up)
    worked_out = scatter_node(replace(mesh, normals=None), 3).mesh.vertices
    assert not np.allclose(worked_out[:, 3:6], up)


def test_track_scatter_takes_land_cover(tmp_path):
    package = _package(tmp_path)
    plan = prepare(_document(), package)
    meshes = physics_meshes(package)

    def nothing_grows(x, z):
        return np.full(len(x), 50, dtype=np.uint8)

    site = scatter_site(plan.grid, meshes, GroundExtras(np.zeros((0, 3, 3)), nothing_grows))
    assert build_scatter(load_scatter_pack(), site).meshes == []
    # The plan's scatter also keeps clear of the placed props, so it can only have fewer.
    alone = track_scatter(plan.grid, meshes).counts
    assert all(plan.scatter.counts[kind] <= count for kind, count in alone.items())


def test_barrier_vertices_are_kept_clear_like_walls(tmp_path):
    package = _package(tmp_path)
    plan = prepare(_document(), package)
    meshes = physics_meshes(package)
    post = EdgeMesh(
        "polish_barrier_x", "w", "wall_concrete",
        np.array([[20.0, 0.0, 20.0], [20.2, 1.0, 20.0], [20.0, 1.0, 20.2]]),
        np.zeros((3, 2)), np.array([[0, 1, 2]]),
    )  # fmt: skip
    site = scatter_site(plan.grid, meshes, None, [post])
    assert len(site.walls) == len(scatter_site(plan.grid, meshes).walls) + 1
    assert len(barrier_points([])) == 0
    built = track_scatter(plan.grid, meshes, [post])
    for mesh in built.meshes:
        gaps = np.hypot(mesh.positions[:, 0] - 20.0, mesh.positions[:, 2] - 20.0)
        assert gaps.min() > 0.5


def test_with_terrain_the_scatter_also_stands_on_the_terrain(tmp_path):
    package = _package(tmp_path)
    plan = prepare(_document(), package)
    assert with_terrain_scatter(plan, package) is plan
    part = prepare_terrain(package, TerrainSources(), TerrainOptions(reach_m=200.0, paint_px=64))
    grown = with_terrain_scatter(replace(plan, terrain=part), package)
    assert sum(grown.scatter.counts.values()) > sum(plan.scatter.counts.values())
    # Some instances stand beyond the editor's 90 m ground square, on the terrain.
    points = np.concatenate([m.positions for m in grown.scatter.meshes])
    assert (np.abs(points[:, [0, 2]] - 5.0).max(axis=1) > 46.0).any()
    assert grown.scatter.problems() == []
    extras = terrain_extras(part.build)
    assert extras.triangles.shape == (len(part.build.triangles), 3, 3)
    assert extras.classes_at is not None


def test_the_terrain_scatter_keeps_clear_of_the_props_footprints(tmp_path):
    package = _package(tmp_path)
    plan = prepare(_document(), package)
    part = prepare_terrain(package, TerrainSources(), TerrainOptions(reach_m=200.0, paint_px=64))
    grown = with_terrain_scatter(replace(plan, terrain=part), package)
    # A prop footprint (a 4 m square, sampled every metre) where scatter stood before.
    points = np.concatenate([m.positions for m in grown.scatter.meshes])
    spot = points[np.abs(points[:, [0, 2]] - 5.0).max(axis=1) > 60.0][0][[0, 2]]
    square = np.stack(np.meshgrid(np.arange(-2.0, 2.5), np.arange(-2.0, 2.5)), -1)
    occupied = square.reshape(-1, 2) + spot
    props = SimpleNamespace(placement=SimpleNamespace(occupied=occupied))
    kept = with_terrain_scatter(replace(plan, terrain=part, props=props), package)
    for mesh in kept.scatter.meshes:
        gaps = np.hypot(*(mesh.positions[:, None, [0, 2]] - occupied[None]).transpose(2, 0, 1))
        assert gaps.min() > 0.5


def _tagged(*tags):
    document = _document()
    document["meta"]["details"] = {"tags": list(tags)}
    return document


def test_the_track_s_tags_pick_its_scatter_pack(tmp_path):
    package = _package(tmp_path)
    desert = prepare(_tagged("circuit", "desert"), package).scatter
    assert desert.choice.summary() == {
        "pack": "tier2_scatter_desert",
        "region": "arid",
        "reason": "tags",
    }
    assert desert.pack.style.name == "tier2_scatter_desert"
    coastal = prepare(_tagged("coastal"), package).scatter
    assert coastal.pack.style.name == "tier2_scatter_temperate"
    assert prepare(_document(), package).scatter.choice.reason == "default"


def test_untagged_tracks_take_their_pack_from_the_land_cover_at_the_road(tmp_path):
    package = _package(tmp_path)
    plan = prepare(_document(), package)
    meshes = physics_meshes(package)

    def bare(x, z):
        return np.full(len(x), 60, dtype=np.uint8)

    site = scatter_site(plan.grid, meshes, GroundExtras(np.zeros((0, 3, 3)), bare))
    built = regional_scatter((), site)
    assert (built.choice.region, built.choice.reason) == ("arid", "land cover")
    # Tags still come first.
    assert regional_scatter(("coastal",), site).choice.region == "temperate"
    # No land cover at all: the default.
    plain = Site(site.ground, site.keepout, site.edges, site.edge_s, site.walls)
    assert regional_scatter((), plain).choice.reason == "default"


def test_the_terrain_scatter_keeps_the_pack_the_tags_picked(tmp_path):
    package = _package(tmp_path)
    plan = prepare(_tagged("desert"), package)
    part = prepare_terrain(package, TerrainSources(), TerrainOptions(reach_m=200.0, paint_px=64))
    grown = with_terrain_scatter(replace(plan, terrain=part), package)
    assert (grown.scatter.choice.region, grown.scatter.choice.reason) == ("arid", "tags")
    # Without a first scatter there are no tags to keep: no land cover data, the default.
    bare = with_terrain_scatter(replace(plan, terrain=part, scatter=None), package)
    assert bare.scatter.choice.reason == "default"


def test_the_terrain_scatter_carries_the_tree_bands_and_their_mix(tmp_path):
    package = _package(tmp_path)
    plan = prepare(_document(), package)
    part = prepare_terrain(package, TerrainSources(), TerrainOptions(reach_m=200.0, paint_px=64))

    def nowhere(edge, distance):
        return BandMix(np.zeros(len(edge)), np.zeros((len(edge), 4)))

    marked = replace(plan.scatter.site, in_band=lambda edge, distance: edge > 0, band_mix=nowhere)
    grown = with_terrain_scatter(
        replace(plan, terrain=part, scatter=replace(plan.scatter, site=marked)), package
    )
    assert grown.scatter.site.in_band is marked.in_band
    assert grown.scatter.site.band_mix is nowhere
