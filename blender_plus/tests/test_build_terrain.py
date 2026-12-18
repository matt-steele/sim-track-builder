"""Terrain in the build: plan, kn5, checks and export (T-49; FR-8, FR-13, FR-22)."""

import json
from dataclasses import replace
from pathlib import Path

import numpy as np
import pytest

from builders import package_files, write_folder
from stb_plus.build import (
    TERRAIN_GROUP,
    ExportOptions,
    PolishedModel,
    export_track,
    physics_meshes,
    prepare,
    prepare_terrain,
    terrain_licences,
    terrain_objects,
    terrain_problems,
    terrain_report,
    terrain_sources,
    with_terrain,
)
from stb_plus.build.kn5_terrain import (
    HORIZON_GROUP,
    SECTORS,
    restyled_editor_ground,
    sector_of,
    terrain_kn5,
    terrain_vertices,
)
from stb_plus.build.terrain_plan import editor_ground, ground_meshes, seam_normals
from stb_plus.core import Material, TrackPackage, load_package, open_source
from stb_plus.core.source import FolderSource
from stb_plus.ingest import write_artefact
from stb_plus.terrain import TerrainOptions, TerrainSources
from stb_plus.terrain.material import EDITOR_MACRO_NAME, EDITOR_MASK_NAME
from terrain_builders import artefact
from test_build_kn5_export import _document

CHOLLA = Path(__file__).resolve().parents[1] / "contract/fixtures/cholla_ridge"
SMALL = TerrainOptions(reach_m=200.0, paint_px=64)
QUICK = TerrainOptions(paint_px=256)


@pytest.fixture(scope="module")
def cholla():
    """(document, package, terrain part) for Cholla with the document's heights."""
    document = json.loads((CHOLLA / "cholla_ridge.stb-intermediate.json").read_text())
    package = load_package(open_source(CHOLLA / "cholla_ridge_ac.zip"))
    part = prepare_terrain(package, terrain_sources(document, CHOLLA), QUICK, "arid")
    return document, package, part


@pytest.fixture
def demo(tmp_path):
    """(package, terrain part) for the demo package: a 10 m road quad as the ground."""
    package = load_package(FolderSource(write_folder(tmp_path / "demo", package_files())))
    return package, prepare_terrain(package, TerrainSources(), SMALL)


def with_part(package: TrackPackage, part) -> TrackPackage:
    """`package` with the terrain added to its models in memory."""
    models = [PolishedModel(m.file, m.kn5) for m in package.models]
    polished = with_terrain(models, part)
    placed = [replace(m, kn5=p.kn5) for m, p in zip(package.models, polished, strict=True)]
    return replace(package, models=tuple(placed))


def test_cholla_terrain_and_editor_ground_share_the_regions_layers(cholla):
    _, package, part = cholla
    material, editor = part.paint.material, part.paint.editor
    assert part.region == "arid"
    assert material.samplers["txDiffuse"] == "polish_terrain_macro.dds"
    assert editor is not None
    assert editor.material.name == "grass"
    assert editor.model == package.models[0].file
    for sampler in ("txDetailR", "txDetailG", "txDetailB", "txDetailA", "txDetailNM"):
        assert editor.material.samplers[sampler] == material.samplers[sampler]
    # The terrain's own frame holds all of it (the editor's 4,096 m frame does not).
    assert part.paint.uvs.min() >= 0.0
    assert part.paint.uvs.max() <= 1.0
    assert np.allclose(np.linalg.norm(part.seam_normals, axis=1), 1.0)
    assert (part.seam_normals[:, 1] > 0.5).all()
    assert list(terrain_licences(part)) == ["LICENSES/tier2_terrain_arid.txt"]
    assert terrain_licences(None) == {}


def test_the_editors_ground_is_restyled_in_place(cholla):
    _, package, part = cholla
    kn5 = package.models[0].kn5
    editor = part.paint.editor
    before = [m.name for m in kn5.materials]
    restyled = restyled_editor_ground(kn5, editor)
    assert [m.name for m in restyled.materials] == before
    at = before.index("grass")
    assert restyled.materials[at].samplers["txDiffuse"] == EDITOR_MACRO_NAME
    assert restyled.materials[at].samplers["txMask"] == EDITOR_MASK_NAME
    assert restyled.root == kn5.root
    with pytest.raises(ValueError, match="already has"):
        restyled_editor_ground(restyled, editor)
    lost = replace(editor, material=replace(editor.material, name="nope"))
    with pytest.raises(ValueError, match="no material"):
        restyled_editor_ground(kn5, lost)


def test_cholla_terrain_passes_its_checks_in_memory(cholla):
    _, package, part = cholla
    after = with_part(package, part)
    assert terrain_problems(after, expected=True) == []
    assert terrain_problems(package, expected=False) == []
    # A broken texture under the restyled editor ground is caught too.
    kn5 = after.models[0].kn5
    textures = tuple(
        replace(t, data=b"broken") if t.name == EDITOR_MACRO_NAME else t for t in kn5.textures
    )
    broken = replace(after, models=(replace(after.models[0], kn5=replace(kn5, textures=textures)),))
    assert any("grass" in p and "unreadable" in p for p in terrain_problems(broken, True))
    # The editor's ground must be in one of the models.
    elsewhere = replace(
        part, paint=replace(part.paint, editor=replace(part.paint.editor, model="x"))
    )
    with pytest.raises(ValueError, match="no model"):
        with_terrain([PolishedModel(m.file, m.kn5) for m in package.models], elsewhere)


def test_seam_normals_are_the_physics_ground_normals(cholla):
    _, _, part = cholla
    vertices = terrain_vertices(part)
    border = part.build.border_count
    assert np.allclose(vertices[:border, 3:6], part.seam_normals, atol=1e-6)
    tangents = vertices[:border, 8:11].astype(np.float64)
    assert np.abs(np.sum(tangents * part.seam_normals, axis=1)).max() < 1e-5


def test_sectors_cover_every_triangle_once(cholla):
    _, _, part = cholla
    sectors = sector_of(part)
    assert sectors.min() >= 0
    assert sectors.max() < SECTORS
    group = terrain_kn5(
        load_package(open_source(CHOLLA / "cholla_ridge_ac.zip")).models[0].kn5, part
    )
    meshes = [n for n in group.root.children[-1].children]
    assert sum(len(m.mesh.indices) for m in meshes) == part.build.triangles.size
    assert all(not m.mesh.cast_shadows and m.mesh.renderable for m in meshes)


def test_demo_ground_has_no_editor_material_and_falls_back(demo):
    package, part = demo
    ground = ground_meshes(physics_meshes(package))
    assert editor_ground(package, ground) is None
    assert part.paint.material.samplers["txDiffuse"] == "polish_terrain_macro.dds"
    after = with_part(package, part)
    assert terrain_problems(after, expected=True) == []


def test_seam_normals_default_to_up_where_nothing_matches(demo):
    package, _ = demo
    ground = ground_meshes(physics_meshes(package))
    normals = seam_normals(ground, np.array([[500.0, 0.0, 500.0]]))
    assert normals.tolist() == [[0.0, 1.0, 0.0]]


def test_terrain_objects_tag_the_terrain(demo, tmp_path):
    package, part = demo
    plan = prepare(_document(), package)
    assert terrain_objects(plan) == []
    data, band = terrain_objects(replace(plan, terrain=part))
    assert data.tags == {"stb_role": "terrain", "stb_material": "polish_terrain"}
    assert data.uvs.shape == (len(data.vertices), 2)
    assert band.tags == {"stb_role": "horizon", "stb_material": "polish_horizon"}
    assert band.uvs.shape == (len(band.vertices), 2)


def test_terrain_sources_read_the_artefact_folder(tmp_path):
    write_artefact(artefact(), tmp_path / "art")
    sources = terrain_sources({}, tmp_path, tmp_path / "art")
    assert sources.heights is None
    assert sources.artefact is not None
    assert sources.artefact.heights.shape == (41, 41)
    assert terrain_sources({}, tmp_path) == TerrainSources()
    assert sources.shape is None
    # The document's relief, points and curves come as the next-best heights.
    relief = {"heightM": 6.0, "featureM": 120.0, "roughness": 0.5, "seed": 1}
    shaped = terrain_sources({"terrain": {"relief": relief}}, tmp_path)
    assert shaped.shape is not None
    assert shaped.shape.relief == (6.0, 120.0, 0.5, 1)


def test_with_terrain_keeps_models_without_terrain_and_refuses_misfits(demo):
    package, part = demo
    models = [PolishedModel(m.file, m.kn5) for m in package.models]
    assert with_terrain(models, None) == models
    assert with_terrain([], part) == []
    borrowing = replace(part, paint=replace(part.paint, material=replace(
        part.paint.material, samplers={**part.paint.material.samplers, "txDiffuse": "nope.dds"}
    )))  # fmt: skip
    with pytest.raises(ValueError, match="lacks"):
        terrain_kn5(models[0].kn5, borrowing)
    once = terrain_kn5(models[0].kn5, part)
    with pytest.raises(ValueError, match="already has"):
        terrain_kn5(once, part)


def test_checks_flag_cracks_overlaps_and_bad_materials(demo):
    package, part = demo
    after = with_part(package, part)
    assert terrain_problems(package, expected=True) == [
        f"0 {TERRAIN_GROUP} groups in the output, expected 1",
        f"0 {HORIZON_GROUP} groups in the output, expected 1",
    ]
    assert terrain_problems(after, expected=False) == [
        f"unexpected {TERRAIN_GROUP} group",
        f"unexpected {HORIZON_GROUP} group",
    ]
    # A crack: the seam moved 1 m outwards.
    moved = part.build.positions.copy()
    moved[: part.build.border_count, 0] += 1.0
    cracked = replace(part, build=replace(part.build, positions=moved))
    assert any("seam" in p for p in terrain_problems(with_part(package, cracked), True))
    # An overlap: the whole terrain shrunk towards the ground's centre.
    shrunk = part.build.positions.copy()
    shrunk[:, [0, 2]] = 5.0 + (shrunk[:, [0, 2]] - 5.0) * 0.001
    overlapping = replace(part, build=replace(part.build, positions=shrunk))
    assert any("overlap" in p for p in terrain_problems(with_part(package, overlapping), True))
    # A crack between the terrain and the horizon: the band's inner ring moved 1 m up.
    band = part.horizon
    lifted = band.build.positions.copy()
    lifted[: band.build.border_count, 1] += 1.0
    gap = replace(part, horizon=replace(band, build=replace(band.build, positions=lifted)))
    assert any("horizon seam" in p for p in terrain_problems(with_part(package, gap), True))
    # A custom shader, a missing texture and an unreadable one.
    kn5 = after.models[0].kn5
    at = [m.name for m in kn5.materials].index("polish_terrain")
    material: Material = kn5.materials[at]
    bad = replace(material, shader="myShader", samplers={**material.samplers, "txMask": "gone.dds"})
    textures = tuple(
        replace(t, data=b"broken") if t.name == material.samplers["txDetailG"] else t
        for t in kn5.textures
    )
    materials = (*kn5.materials[:at], bad, *kn5.materials[at + 1 :])
    broken = replace(kn5, materials=materials, textures=textures)
    problems = terrain_problems(
        replace(after, models=(replace(after.models[0], kn5=broken),)), True
    )
    assert any("not stock" in p for p in problems)
    assert any("gone.dds missing" in p for p in problems)
    assert any("unreadable" in p for p in problems)
    # An empty group.
    root = kn5.root
    groups = [replace(g, children=()) if g.name == TERRAIN_GROUP else g for g in root.children]
    hollow = replace(kn5, root=replace(root, children=tuple(groups)))
    hollowed = replace(after, models=(replace(after.models[0], kn5=hollow),))
    assert terrain_problems(hollowed, True) == [f"{TERRAIN_GROUP} has no meshes"]


def test_export_track_writes_and_checks_the_terrain(tmp_path):
    root = write_folder(tmp_path / "src" / "demo", package_files())
    options = ExportOptions(terrain=TerrainSources())
    report = export_track(_document(), root, tmp_path / "out", options)
    assert report["passed"], report["export"]["problems"]
    assert (tmp_path / "out" / "demo" / "LICENSES" / "tier2_terrain_temperate.txt").is_file()
    written = load_package(open_source(tmp_path / "out" / "demo"))
    names = {g.name for g in written.models[0].kn5.root.children}
    assert {TERRAIN_GROUP, HORIZON_GROUP} <= names
    assert report["terrain"]["built"]
    assert report["terrain"]["seamPassed"]
    assert not report["terrain"]["realData"]
    assert report["terrain"]["heightSources"] == {"near": "border heights", "far": "flat"}
    erosion = report["terrain"]["erosion"]
    assert erosion["side"] >= 64
    assert erosion["cellM"] <= 8.0


def test_terrain_report_says_what_was_built_and_whether_it_fits(demo):
    _, part = demo
    assert terrain_report(None, []) == {"built": False}
    line = terrain_report(part, ["something else"])
    assert line["vertices"] == len(part.build.positions)
    assert line["horizonTriangles"] == len(part.horizon.build.triangles)
    assert line["seamPassed"]
    assert not terrain_report(part, ["horizon seam: 3 terrain edge vertices"])["seamPassed"]
    alone = terrain_report(replace(part, horizon=None), [])
    assert alone["horizonTriangles"] == 0


def test_the_relief_map_side_is_the_presets_cap_within_the_paint(demo):
    # SMALL paints at 64 texels with the default (2048) cap: the map stays at the paint's side.
    _, part = demo
    assert (part.paint_px, part.relief_px) == (64, 64)
