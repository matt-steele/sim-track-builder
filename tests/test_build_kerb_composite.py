"""The kerb diffuse made from the editor's kerb texture, worn and marked with rubber."""

import zipfile
from dataclasses import replace
from pathlib import Path

import numpy as np

from builders import package_files, write_folder
from stb_plus.build import kerb_composite
from stb_plus.build.edge_look import default_edge_look
from stb_plus.build.edges import EdgeBuild
from stb_plus.build.kerb_composite import (
    KERB_ROLE,
    SIZE_PX,
    composite_kerb,
    edge_share,
    editor_kerb,
    editor_kerb_look,
    periodic_noise,
    resized,
    with_editor_kerbs,
    worn,
)
from stb_plus.core import Texture, decode_dds, load_package, read_kn5
from stb_plus.core.source import FolderSource

CHOLLA = Path(__file__).resolve().parents[1] / "contract/fixtures/ac-export/cholla_ridge_ac.zip"


def _editor():
    with zipfile.ZipFile(CHOLLA) as archive:
        name = next(n for n in archive.namelist() if n.endswith(".kn5"))
        kn5 = read_kn5(archive.read(name))
    return decode_dds(next(t for t in kn5.textures if t.name == "kerb.dds").data)[0]


def test_noise_repeats_seamlessly_and_stays_in_range():
    field = periodic_noise((64, 64), (2, 6), 3, (8, 20))
    assert field.min() >= 0.0
    assert field.max() <= 1.0
    # One tile further is the same field: the first row follows the last by one step.
    assert abs(field[0] - field[-1]).mean() < 0.15
    assert np.array_equal(field, periodic_noise((64, 64), (2, 6), 3, (8, 20)))


def test_resizing_keeps_a_flat_colour():
    flat = np.full((8, 8, 4), (200, 30, 20, 255), dtype=np.uint8)
    assert np.allclose(resized(flat, 32), (200, 30, 20))


def test_edge_share_is_one_at_the_road_edge_and_zero_far_out():
    share = edge_share(256)
    assert share[0, 0] > 0.99
    assert share[0, -1] == 0.0


def test_wear_marks_the_road_edge():
    flat = np.full((128, 128, 3), 220.0)
    out = worn(flat, 0)
    assert out.shape == flat.shape
    assert out[:, :8].std() > out[:, -8:].std()


def test_rubber_only_darkens(monkeypatch):
    flat = np.full((128, 128, 3), 220.0)
    monkeypatch.setattr(kerb_composite, "RUBBER_STRENGTH", 0.0)
    clean = worn(flat, 0)
    monkeypatch.setattr(kerb_composite, "RUBBER_STRENGTH", 0.55)
    marked = worn(flat, 0)
    assert (marked <= clean + 1e-9).all()
    assert (marked < clean - 1.0).any()


def test_the_composite_keeps_the_editors_colours():
    editor = _editor()
    image = composite_kerb(editor)
    assert image.shape == (SIZE_PX, SIZE_PX, 3)
    assert image.dtype == np.uint8
    far = image[:, SIZE_PX // 2 :].reshape(SIZE_PX, -1, 3).astype(float)
    red_rows, white_rows = (
        far[: SIZE_PX // 4].mean(axis=(0, 1)),
        far[-SIZE_PX // 4 :].mean(axis=(0, 1)),
    )
    assert red_rows[0] > red_rows[1] + 80
    assert white_rows.min() > 150


def test_the_editors_kerb_replaces_the_packs_diffuse(tmp_path):
    package = load_package(FolderSource(write_folder(tmp_path / "demo", package_files())))
    look = default_edge_look()
    # A package with no kerb texture keeps the pack's own.
    assert editor_kerb(package) is None
    assert editor_kerb_look(look, package) is look
    # With one, the diffuse is rebuilt from it; the other roles are untouched.
    kn5 = package.models[0].kn5
    editor = Texture(1, "kerb.dds", next(t for t in _kn5().textures if t.name == "kerb.dds").data)
    models = [replace(package.models[0], kn5=replace(kn5, textures=(*kn5.textures, editor)))]
    with_kerb = replace(package, models=models)
    out = editor_kerb_look(look, with_kerb)
    assert out.pack.textures[KERB_ROLE].data != look.pack.textures[KERB_ROLE].data
    assert out.pack.textures["steel"] is look.pack.textures["steel"]


def _kn5():
    with zipfile.ZipFile(CHOLLA) as archive:
        name = next(n for n in archive.namelist() if n.endswith(".kn5"))
        return read_kn5(archive.read(name))


def test_edges_without_a_look_are_left_alone(tmp_path):
    package = load_package(FolderSource(write_folder(tmp_path / "demo", package_files())))
    empty = EdgeBuild([], None, None, ())
    assert with_editor_kerbs(empty, package) is empty
    look = default_edge_look()
    kept = with_editor_kerbs(EdgeBuild([], None, None, (), look), package)
    assert kept.look is look


def test_an_unreadable_kerb_texture_falls_back_to_the_pack(tmp_path):
    package = load_package(FolderSource(write_folder(tmp_path / "demo", package_files())))
    kn5 = package.models[0].kn5
    broken = Texture(1, "kerb.dds", b"not a dds file")
    models = [replace(package.models[0], kn5=replace(kn5, textures=(*kn5.textures, broken)))]
    package = replace(package, models=models)
    look = default_edge_look()
    assert editor_kerb(package) is None
    assert editor_kerb_look(look, package) is look
