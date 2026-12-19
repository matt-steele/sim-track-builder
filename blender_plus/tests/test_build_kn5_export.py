"""The polished kn5: only the replaced road is hidden, the new road joins the right model.

Covers FR-12, FR-13 (base package from the editor's kn5) and Matt's render-flag decision.
"""

import numpy as np
import pytest

from builders import DummySpec, MeshSpec, kn5_bytes, package_files, sample_tree, write_folder
from stb_plus.build import (
    ROAD_GROUP,
    default_look,
    hide_meshes,
    passthrough_problems,
    physics_manifest,
    physics_meshes,
    polished_models,
    prepare,
    replaced_meshes,
    road_model,
    with_road,
)
from stb_plus.build.road_look import MATERIAL_NAME, SHADER, TEXTURE_NAMES
from stb_plus.core import load_package, read_kn5, write_kn5
from stb_plus.core.source import FolderSource
from test_build_road import straight_document

KERB = MeshSpec("1KERB0", [[0, 0, 0], [1, 0, 0], [1, 0, 1]], [0, 1, 2], material_id=1)


def _package(tmp_path):
    files = package_files()
    tree = sample_tree()
    tree.children.append(KERB)
    files["demo.kn5"] = kn5_bytes(tree, materials=("road", "kerb"))
    return load_package(FolderSource(write_folder(tmp_path / "demo", files)))


def _document():
    document = straight_document(count=4, spacing=2.0)
    for sample in document["centreline"]["samples"]:
        sample["p"] = [1.0 + sample["s"], 0.3, 5.0]
        sample["halfWidthLeft"] = sample["halfWidthRight"] = 2.0
    document["physics"] = {"heightToleranceM": 0.02}
    return document


def test_only_the_road_surface_is_replaced(tmp_path):
    meshes = physics_meshes(_package(tmp_path))
    assert [m.node.name for m in replaced_meshes(meshes)] == ["1ROAD0"]
    assert road_model(replaced_meshes(meshes)) == "demo.kn5"
    with pytest.raises(ValueError, match="no physics road"):
        road_model([])


def test_hide_meshes_clears_only_the_named_flags():
    root = read_kn5(kn5_bytes(sample_tree())).root
    hidden = hide_meshes(root, frozenset({"1ROAD0"}))
    road, start, trees = hidden.children
    assert (road.mesh.visible, road.mesh.renderable, road.raw) == (False, False, b"")
    assert np.array_equal(road.mesh.vertices, root.children[0].mesh.vertices)
    assert start.children[0].raw == root.children[1].children[0].raw
    assert (trees.mesh.visible, trees.mesh.renderable) == (True, True)


def test_polished_model_passes_the_passthrough_check_after_writing(tmp_path):
    package = _package(tmp_path)
    meshes = physics_meshes(package)
    plan = prepare(_document(), package)
    models = {m.file: m.kn5 for m in package.models}
    (model,) = polished_models(models, meshes, plan.grid, default_look())
    assert model.file == "demo.kn5"
    # Write, read back and compare as the export check does.
    written = read_kn5(write_kn5(model.kn5))
    names = [c.name for c in written.root.children]
    assert names == ["1ROAD0", "AC_START_0", "TREES_0", "1KERB0", ROAD_GROUP]
    # Nothing is hidden here: the `hidden` stage hides the road the polished road covers.
    road, kerb = written.root.children[0], written.root.children[3]
    assert (road.mesh.visible, road.mesh.renderable) == (True, True)
    assert (kerb.mesh.visible, kerb.mesh.renderable) == (True, True)
    group = written.root.children[-1]
    # The road's own material comes after the editor's two, with its five textures.
    assert [m.name for m in written.materials] == ["road", "kerb", MATERIAL_NAME]
    assert written.materials[2].shader == SHADER
    assert all(c.mesh.material_id == 2 for c in group.children)
    assert [t.name for t in written.textures][-5:] == list(TEXTURE_NAMES.values())
    reloaded = load_package(FolderSource(write_folder(tmp_path / "out", _files(written))))
    assert passthrough_problems(plan.manifest, physics_manifest(physics_meshes(reloaded))) == []


def test_road_goes_only_into_the_model_holding_the_road(tmp_path):
    package = _package(tmp_path)
    other = read_kn5(kn5_bytes(DummySpec("root", children=[KERB])))
    models = {"demo.kn5": package.models[0].kn5, "extra.kn5": other}
    plan = prepare(_document(), package)
    out = polished_models(models, physics_meshes(package), plan.grid, default_look())
    assert [m.file for m in out] == ["demo.kn5", "extra.kn5"]
    assert ROAD_GROUP not in [c.name for c in out[1].kn5.root.children]


def _files(kn5):
    """Package files with `kn5` as the demo model."""
    files = package_files()
    files["demo.kn5"] = write_kn5(kn5)
    return files


def test_with_road_refuses_a_kn5_that_already_has_the_road_names(tmp_path):
    package = _package(tmp_path)
    plan = prepare(_document(), package)
    once = with_road(package.models[0].kn5, plan.grid, default_look())
    with pytest.raises(ValueError, match="already has"):
        with_road(once, plan.grid, default_look())
