"""Output check for the editor's marks (Painted lines slice, T-56; FR-22)."""

from dataclasses import replace

import numpy as np

from stb_plus.build import export_package, prepare
from stb_plus.build.kn5_marks import MARKS_GROUP
from stb_plus.build.kn5_road import ROAD_GROUP
from stb_plus.build.marks_check import (
    RoadUv,
    diffuse_alpha,
    kept_middles,
    marks_problems,
    paint_at,
    road_paint,
)
from stb_plus.core import Texture, encode_dds, load_package, open_source
from test_build_kn5_export import _document
from test_build_kn5_marks import marks_package

HIDDEN = frozenset({"MARKS2", "1ROAD0"})


def exported(tmp_path):
    """(source, written package, report) of the demo track with marks."""
    package = marks_package(tmp_path / "src")
    source = open_source(tmp_path / "src" / "demo")
    report = export_package(prepare(_document(), package), package, source, tmp_path / "out")
    return package, load_package(open_source(report.folder)), report


def with_root(package, root):
    model = package.models[0]
    return replace(package, models=(replace(model, kn5=replace(model.kn5, root=root)),))


def test_export_hides_road_marks_keeps_the_rest_and_passes(tmp_path):
    before, after, report = exported(tmp_path)
    assert report.passed, report.problems
    assert "MARKS2" in report.hidden
    assert "MARKS1" not in report.hidden
    assert marks_problems(before, after, HIDDEN) == []
    assert marks_problems(before, after, frozenset({"1ROAD0"})) == []
    assert len(kept_middles(after)) == 1


def test_flags_drawn_lost_and_unpainted_marks(tmp_path):
    before, after, _ = exported(tmp_path)
    root = after.models[0].kn5.root
    # Drawn again: the hidden mesh with its flags back on.
    drawn = tuple(
        replace(c, mesh=replace(c.mesh, visible=True)) if c.name == "MARKS2" else c
        for c in root.children
    )
    problems = marks_problems(before, with_root(after, replace(root, children=drawn)), HIDDEN)
    assert problems == ["marks mesh MARKS2 is hidden but still drawn"]
    # Lost: the kept group gone.
    lost = tuple(c for c in root.children if c.name != MARKS_GROUP)
    problems = marks_problems(before, with_root(after, replace(root, children=lost)), HIDDEN)
    assert problems == ["1 hidden marks triangles are neither on the road nor kept"]
    # Unpainted: the road diffuse with no alpha.
    kn5 = after.models[0].kn5
    chunks = [n for g in root.children if g.name == ROAD_GROUP for n in g.children]
    name = kn5.materials[chunks[0].mesh.material_id].samplers["txDiffuse"]
    blank = encode_dds(np.zeros((4, 4, 4), dtype=np.uint8), "BC3")
    textures = tuple(Texture(t.kind, t.name, blank) if t.name == name else t for t in kn5.textures)
    model = replace(after.models[0], kn5=replace(kn5, textures=textures))
    problems = marks_problems(before, replace(after, models=(model,)), HIDDEN)
    assert problems == ["only 0 of 1 hidden marks triangles on the road are painted"]


def test_road_uv_finds_the_road_under_a_point_at_its_height(tmp_path):
    _, after, _ = exported(tmp_path)
    road, alpha = road_paint(after)
    assert road is not None
    assert alpha.ndim == 2
    uv = road.uv(np.array([4.0, 0.0, 5.0]))
    assert uv is not None
    assert road.uv(np.array([4.0, 3.0, 5.0])) is None  # far above: a bridge
    assert road.uv(np.array([4.0, 0.0, 9.0])) is None  # beside the road
    assert road.uv(np.array([400.0, 0.0, 5.0])) is None  # no cell at all
    assert isinstance(road, RoadUv)


def test_road_paint_without_a_road_and_diffuse_alpha_without_a_texture(tmp_path):
    before, after, _ = exported(tmp_path)
    road, alpha = road_paint(before)
    assert road is None
    assert alpha.shape == (1, 1)
    kn5 = after.models[0].kn5
    chunks = [n for g in kn5.root.children if g.name == ROAD_GROUP for n in g.children]
    assert diffuse_alpha(replace(kn5, textures=()), chunks).shape == (1, 1)


def test_paint_at_reads_the_nearest_texel_clamped():
    alpha = np.array([[0, 10], [20, 30]], dtype=np.uint8)
    assert paint_at(alpha, np.array([0.1, 0.1])) == 0
    assert paint_at(alpha, np.array([0.9, 0.1])) == 10
    assert paint_at(alpha, np.array([0.1, 0.9])) == 20
    assert paint_at(alpha, np.array([2.0, -1.0])) == 10
