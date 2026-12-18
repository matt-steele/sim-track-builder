"""Writing the polished package and checking it read back (FR-13, FR-22).

The checks are run on good output and on deliberately broken output, each of which
must be flagged (dev bible: prove a validator on known-bad input).
"""

import json
from dataclasses import replace

import numpy as np
import pytest

from builders import package_files, write_folder
from stb_plus.build import (
    ATLAS_PX,
    ROAD_GROUP,
    ExportOptions,
    RoadLook,
    default_look,
    export_package,
    export_track,
    licence_files,
    output_problems,
    physics_meshes,
    prepare,
    remove_earlier_export,
    worn_look,
)
from stb_plus.build.export import CSP_ALIASES
from stb_plus.build.output_check import coverage_problems, road_problems
from stb_plus.core import decode_dds, load_package, open_source, parse_ini, read_kn5
from stb_plus.core.source import FolderSource
from stb_plus.csp import EXT_CONFIG, ext_config
from stb_plus.presets import Preset, default_preset, load_presets
from stb_plus.surface import RECIPE
from test_build_kn5_export import _document

HIDDEN = frozenset({"1ROAD0"})
ADDED = licence_files(default_look())


@pytest.fixture
def exported(tmp_path):
    """(source package, written package, report) for the demo track."""
    source = FolderSource(write_folder(tmp_path / "src" / "demo", package_files()))
    package = load_package(source)
    report = export_package(prepare(_document(), package), package, source, tmp_path / "out")
    return package, load_package(open_source(report.folder)), report


def test_export_writes_every_file_and_passes(exported):
    before, after, report = exported
    assert report.passed, report.problems
    assert report.folder.name == "demo"
    assert report.hidden == ["1ROAD0"]
    assert report.as_dict()["roadChunks"] == 1
    assert report.as_dict()["aoBaked"] is False
    added = ADDED | {EXT_CONFIG: (report.folder / EXT_CONFIG).read_bytes()}
    assert sorted(f.path for f in after.files) == sorted(
        [f.path for f in before.files] + list(added)
    )
    assert list(added) == ["LICENSES/tier1_asphalt.txt", "extension/ext_config.ini"]
    assert output_problems(before, after, HIDDEN, added) == []
    # T-71: the report gives each kn5's size and what the texture trim saved.
    budget = report.as_dict()["budget"]
    kn5 = report.folder / next(iter(budget["kn5Bytes"]))
    assert budget["kn5Bytes"] == {kn5.name: kn5.stat().st_size}
    assert budget["trimmedTextureBytes"] >= 0


def test_export_writes_the_csp_config_for_the_polished_road(exported):
    # T-33, FR-15: the polished road's material takes rain like asphalt under CSP; the
    # editor's road material also draws the demo's trees, so no list names it.
    _, after, report = exported
    text = (report.folder / EXT_CONFIG).read_bytes().decode("ascii")
    sections = {s.name: s.values for s in parse_ini(text)}
    road = after.models[0].kn5.materials[-1].name
    assert sections == {"RAIN_FX": {"PUDDLES_MATERIALS": road, "SOAKING_MATERIALS": road}}
    assert text == ext_config(after, [m.kn5 for m in after.models], CSP_ALIASES)


def test_export_keeps_a_csp_config_the_source_already_has(tmp_path):
    # T-33, FR-15: a source package's own ext_config.ini passes through unchanged.
    files = package_files() | {EXT_CONFIG: b"[RAIN_FX]\r\nPUDDLES_MATERIALS=mine\r\n"}
    source = FolderSource(write_folder(tmp_path / "src" / "demo", files))
    package = load_package(source)
    report = export_package(prepare(_document(), package), package, source, tmp_path / "out")
    assert report.passed, report.problems
    assert (report.folder / EXT_CONFIG).read_bytes() == files[EXT_CONFIG]


def test_export_writes_baked_ao_into_the_road_diffuse(tmp_path):
    # T-21, FR-10: a baked atlas reaches the kn5 as the road material's diffuse.
    source = FolderSource(write_folder(tmp_path / "src" / "demo", package_files()))
    package = load_package(source)
    ao = np.full((ATLAS_PX, ATLAS_PX), 200, dtype=np.uint8)
    plan = replace(prepare(_document(), package), look=RoadLook(default_look().pack, ao))
    report = export_package(plan, package, source, tmp_path / "out")
    assert report.passed, report.problems
    assert report.as_dict()["aoBaked"] is True
    kn5 = read_kn5((report.folder / "demo.kn5").read_bytes())
    diffuse = {t.name: t.data for t in kn5.textures}[kn5.materials[-1].samplers["txDiffuse"]]
    (top, *_) = decode_dds(diffuse)
    # The road has wear (Road surface slice): the diffuse is the wear colour times the AO.
    wear = worn_look(plan.look, plan.grid, source).wear
    assert top.shape == (*wear.colour.shape[:2], 4)
    expected = wear.colour.astype(float) * 200 / 255
    assert np.abs(top[:, :, :3].astype(float) - expected).mean() <= 4
    # FR-35: the painted lines ride in the same diffuse's alpha, so the road's chunks keep
    # one material between them and the lines and wear add no mesh or draw call.
    assert top[:, :, 3].max() >= round(RECIPE.paint_alpha * 255) - 4
    (road,) = (n for n, _ in kn5.root.walk() if n.name == ROAD_GROUP)
    chunks = [n.mesh for n, _ in road.walk() if n.mesh is not None]
    assert chunks
    assert {m.material_id for m in chunks} == {len(kn5.materials) - 1}


def test_export_refuses_an_existing_folder(exported, tmp_path):
    before, _, report = exported
    source = FolderSource(tmp_path / "src" / "demo")
    with pytest.raises(FileExistsError):
        export_package(prepare(_document(), before), before, source, report.folder.parent)


def _with_root(package, change):
    """The package with its only model's root node passed through `change`."""
    model = package.models[0]
    kn5 = replace(model.kn5, root=change(model.kn5.root))
    return replace(package, models=(replace(model, kn5=kn5),))


def _swap_child(name, change):
    """A root change that replaces the child called `name` with `change(child)`."""

    def apply(root):
        children = tuple(change(c) if c.name == name else c for c in root.children)
        return replace(root, children=children)

    return apply


def test_flags_a_drawn_replaced_mesh_and_a_changed_physics_record(exported):
    before, after, _ = exported
    drawn = _with_root(
        after, _swap_child("1ROAD0", lambda n: replace(n, mesh=replace(n.mesh, visible=True)))
    )
    assert "physics mesh 1ROAD0 is replaced but still drawn" in output_problems(
        before, drawn, HIDDEN, ADDED
    )
    moved = _with_root(after, _swap_child("1ROAD0", lambda n: replace(n, raw=n.raw + b"x")))
    assert "physics mesh 1ROAD0 changed" in output_problems(before, moved, HIDDEN, ADDED)


def test_flags_changed_markers_and_a_missing_road(exported):
    before, after, _ = exported
    marker = _with_root(after, _swap_child("TREES_0", lambda n: replace(n, raw=b"other")))
    assert "node TREES_0 changed or missing" in output_problems(before, marker, HIDDEN, ADDED)
    no_road = _with_root(after, lambda r: replace(r, children=r.children[:-1]))
    assert f"no {ROAD_GROUP} group in the output" in output_problems(before, no_road, HIDDEN, ADDED)


def test_flags_physical_oversized_and_misplaced_road_chunks(exported):
    before, after, _ = exported
    group = after.models[0].kn5.root.children[-1]
    chunk = group.children[0]

    def with_chunk(new):
        return _with_root(after, _swap_child(ROAD_GROUP, lambda g: replace(g, children=(new,))))

    physical = with_chunk(replace(chunk, name="1ROAD_polish"))
    assert "road chunk 1ROAD_polish would be physical" in road_problems(physical, [])
    big = np.zeros((70000, 11), dtype=np.float32)
    oversized = with_chunk(replace(chunk, mesh=replace(chunk.mesh, vertices=big)))
    assert "road chunk polish_road_000 has 70000 vertices" in road_problems(oversized, [])
    shifted = chunk.mesh.vertices.copy()
    shifted[:, 0] += 100.0
    away = replace(chunk, mesh=replace(chunk.mesh, vertices=shifted))
    problems = output_problems(before, with_chunk(away), HIDDEN, ADDED)
    assert any("hidden triangles uncovered" in p for p in problems)


def test_flags_a_non_stock_shader_and_missing_or_broken_textures(exported):
    # FR-13: stock shaders only; every road sampler's texture embedded and readable.
    _, after, _ = exported
    model = after.models[0]
    road = model.kn5.materials[-1]
    custom = replace(road, shader="ksMyShader")
    textures = tuple(
        replace(t, data=b"junk") if t.name == road.samplers["txMaps"] else t
        for t in model.kn5.textures
        if t.name != road.samplers["txDiffuse"]
    )
    kn5 = replace(model.kn5, materials=(*model.kn5.materials[:-1], custom), textures=textures)
    broken = replace(after, models=(replace(model, kn5=kn5),))
    problems = "\n".join(road_problems(broken, []))
    assert "uses ksMyShader, not stock" in problems
    assert "txDiffuse texture polish_road_ao.dds missing" in problems
    assert "polish_road_maps.dds unreadable" in problems


def test_coverage_passes_when_the_road_covers_the_hidden_mesh(exported):
    _, after, _ = exported
    hidden = [m for m in physics_meshes(after) if m.node.name in HIDDEN]
    chunks = list(after.models[0].kn5.root.children[-1].children)
    # The demo road (x 1..7, z 3..7) covers both triangle centres of the 10 m quad.
    assert coverage_problems(chunks, hidden) == []


def test_flags_missing_changed_and_unexpected_files(exported):
    before, after, _ = exported
    files = list(after.files)
    changed = replace(files[-1], sha256="0" * 64)
    extra = replace(files[0], path="extra.txt")
    broken = replace(after, files=(*files[1:-1], changed, extra))
    problems = output_problems(before, broken, HIDDEN, ADDED)
    assert f"file {files[0].path} missing" in problems
    assert "unexpected file extra.txt" in problems
    assert f"file {files[-1].path} changed" in problems


def test_export_track_writes_nothing_when_the_road_does_not_fit(tmp_path):
    source = write_folder(tmp_path / "src" / "demo", package_files())
    document = _document()
    for sample in document["centreline"]["samples"]:
        sample["p"][0] += 50.0  # off the physics road
    report = export_track(document, source, tmp_path / "out")
    assert report == {"conform": report["conform"], "export": None, "passed": False}
    assert not (tmp_path / "out").exists()


def test_export_track_reports_a_passing_export(tmp_path):
    source = write_folder(tmp_path / "src" / "demo", package_files())
    report = export_track(_document(), source, tmp_path / "out")
    assert report["passed"] is True
    assert report["export"]["folder"] == "demo"
    json.dumps(report)
    written = read_kn5((tmp_path / "out" / "demo" / "demo.kn5").read_bytes())
    assert written.root.children[-1].name == ROAD_GROUP


def test_export_track_replaces_an_earlier_export_only_when_asked(tmp_path):
    # T-17: a second build into the same folder must work (FR-13).
    source = write_folder(tmp_path / "src" / "demo", package_files())
    out = tmp_path / "out"
    assert export_track(_document(), source, out)["passed"] is True
    (out / "demo" / "stale.txt").write_text("from an older run")
    with pytest.raises(FileExistsError):
        export_track(_document(), source, out)
    report = export_track(_document(), source, out, ExportOptions(replace=True))
    assert report["passed"] is True, report
    assert not (out / "demo" / "stale.txt").exists()


def test_export_track_never_removes_its_own_source_folder(tmp_path):
    # Reviewer on #9: input tracks/demo, output root tracks: the source must survive.
    tracks = tmp_path / "tracks"
    source = write_folder(tracks / "demo", package_files())
    before = sorted(p.name for p in source.iterdir())
    with pytest.raises(FileExistsError, match="source package"):
        export_track(_document(), source, tracks, ExportOptions(replace=True))
    assert sorted(p.name for p in source.iterdir()) == before


def test_remove_earlier_export_refuses_the_source_and_folders_around_it(tmp_path):
    out = tmp_path / "out"
    (out / "demo").mkdir(parents=True)
    (out / "demo" / "models.ini").write_text("")
    zipped = out / "demo" / "demo_ac.zip"
    zipped.write_bytes(b"")
    for source in (out / "demo", zipped, out / "demo" / "."):
        with pytest.raises(FileExistsError, match="source package"):
            remove_earlier_export(out, "demo", source)
    # An earlier export inside the source folder is refused too.
    (out / "demo" / "exports" / "demo").mkdir(parents=True)
    (out / "demo" / "exports" / "demo" / "demo.kn5").write_bytes(b"")
    with pytest.raises(FileExistsError, match="source package"):
        remove_earlier_export(out / "demo" / "exports", "demo", out / "demo")
    assert zipped.exists()
    assert (out / "demo" / "exports" / "demo" / "demo.kn5").exists()


def test_remove_earlier_export_removes_only_an_export(tmp_path):
    out = tmp_path / "out"
    elsewhere = tmp_path / "src.zip"
    assert remove_earlier_export(out, "demo", elsewhere) is False
    # A folder with neither the main kn5 nor models.ini is not an export.
    (out / "demo").mkdir(parents=True)
    (out / "demo" / "notes.txt").write_text("mine")
    with pytest.raises(FileExistsError, match="not an earlier export"):
        remove_earlier_export(out, "demo", elsewhere)
    assert (out / "demo" / "notes.txt").exists()
    # A file in its place is refused too.
    (out / "other").write_text("a file")
    with pytest.raises(FileExistsError):
        remove_earlier_export(out, "other", elsewhere)
    # The main kn5, or models.ini alone, marks an export.
    (out / "demo" / "demo.kn5").write_bytes(b"")
    assert remove_earlier_export(out, "demo", elsewhere) is True
    assert not (out / "demo").exists()
    (out / "demo").mkdir()
    (out / "demo" / "models.ini").write_text("")
    assert remove_earlier_export(out, "demo", elsewhere) is True


def test_export_writes_the_preset_lod_distances(tmp_path):
    # T-37, FR-16: the preset's distance reaches the written kn5 on the project's
    # own meshes (radius added); the editor's nodes are unchanged (the output check).
    source = FolderSource(write_folder(tmp_path / "src" / "demo", package_files()))
    package = load_package(source)
    preset = Preset("test", {ROAD_GROUP: 250.0}, default_preset().budgets)
    plan = replace(prepare(_document(), package), preset=preset)
    report = export_package(plan, package, source, tmp_path / "out")
    assert report.passed, report.problems
    assert report.as_dict()["preset"] == "test"
    kn5 = read_kn5((report.folder / "demo.kn5").read_bytes())
    road = next(group for group in kn5.root.children if group.name == ROAD_GROUP)
    meshes = [node.mesh for node in road.children if node.mesh is not None]
    assert meshes
    for mesh in meshes:
        assert mesh.lod_in == 0.0
        assert mesh.lod_out == pytest.approx(250.0 + mesh.sphere[3], abs=1e-3)


def test_export_uses_the_default_preset_unless_told(exported, tmp_path):
    # T-37: no preset in the plan means the config's default; road chunks always draw.
    _, after, report = exported
    assert report.preset == load_presets().default
    road = next(g for g in after.models[0].kn5.root.children if g.name == ROAD_GROUP)
    assert {(n.mesh.lod_in, n.mesh.lod_out) for n in road.children} == {(0.0, 0.0)}
    # Picking a preset by name: test_build_choices.
