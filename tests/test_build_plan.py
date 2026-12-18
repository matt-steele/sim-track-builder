"""The build plan: road chunks, physics meshes and visual meshes in Blender space."""

import numpy as np
import pytest

from builders import package_files, write_folder
from stb_plus.build import from_blender, prepare, to_blender
from stb_plus.build import plan as plan_module
from stb_plus.core import load_package
from stb_plus.core.source import FolderSource
from test_build_road import straight_document


@pytest.fixture
def plan(tmp_path):
    package = load_package(FolderSource(write_folder(tmp_path / "demo", package_files())))
    # The sample road quad spans x, z in [0, 10]; keep the road inside it.
    document = straight_document(count=4, spacing=2.0)
    for sample in document["centreline"]["samples"]:
        sample["p"] = [1.0 + sample["s"], 0.3, 5.0]
        sample["halfWidthLeft"] = sample["halfWidthRight"] = 2.0
    document["physics"] = {"heightToleranceM": 0.02}
    return prepare(document, package)


def test_axes_round_trip_and_put_up_on_z():
    points = np.array([[1.0, 2.0, 3.0]])
    assert to_blender(points).tolist() == [[1.0, -3.0, 2.0]]
    assert from_blender(to_blender(points)).tolist() == points.tolist()


def test_axes_keep_every_bit_including_signed_zeros():
    points = np.array([[0.0, -0.0, 0.0], [-0.0, 0.0, -0.0], [0.1, 1e-30, -7.5]])
    turned = to_blender(points)
    assert np.signbit(turned).tolist() == [
        [False, True, True],
        [True, False, False],
        [False, False, False],
    ]
    back = from_blender(turned)
    assert back.view(np.uint64).tolist() == points.view(np.uint64).tolist()


def test_the_road_is_conformed_chunked_and_tagged(plan):
    assert plan.conform.passed
    assert plan.conform.tolerance_m == 0.02
    (chunk,) = plan.road
    assert chunk.name == "road_000"
    assert chunk.tags == {"stb_role": "road", "stb_chunk": "0", "stb_kn5_name": "polish_road_000"}
    assert chunk.vertices.shape == (4 * 25, 3)
    assert chunk.uvs is not None
    assert chunk.uvs.shape == (4 * 25, 2)
    assert np.allclose(chunk.vertices[:, 2], 0.0)


def test_physics_meshes_keep_their_geometry_and_hash(plan):
    (mesh,) = plan.physics
    assert mesh.name == "1ROAD0"
    assert mesh.tags["stb_sha256"] == plan.manifest["1ROAD0"]
    assert mesh.faces.tolist() == [[0, 1, 2], [0, 2, 3]]
    assert from_blender(mesh.vertices)[2].tolist() == [10.0, 0.0, 10.0]


def test_visual_meshes_exclude_markers_and_physics(plan):
    assert [m.name for m in plan.visual] == ["TREES_0"]


def test_the_plan_carries_the_documents_measured_loads(tmp_path):
    package = load_package(FolderSource(write_folder(tmp_path / "demo", package_files())))
    document = straight_document(count=4, spacing=2.0)
    for sample in document["centreline"]["samples"]:
        sample["p"] = [1.0 + sample["s"], 0.3, 5.0]
        sample["halfWidthLeft"] = sample["halfWidthRight"] = 2.0
    document["physics"] = {"heightToleranceM": 0.02}
    assert prepare(document, package).loads is None
    document["racingLine"] = {
        "count": 3, "spacingM": 2.0, "closed": False, "lateralG": [0.1, 0.2, 0.3],
        "longitudinalG": [0.0, -0.5, 0.0], "speedMs": [30.0, 29.0, 28.0],
        "positionsM": [1.0, 0.3, 5.0, 3.0, 0.3, 5.0, 5.0, 0.3, 5.0],
    }  # fmt: skip
    loads = prepare(document, package).loads
    assert loads is not None
    assert loads.speed.tolist() == [30.0, 29.0, 28.0]
    assert loads.positions.shape == (3, 3)


def test_the_plan_draws_the_kerbs_with_the_editors_kerb_texture(tmp_path, monkeypatch):
    seen = []
    monkeypatch.setattr(
        plan_module, "with_editor_kerbs", lambda edges, package: seen.append(package) or edges
    )
    package = load_package(FolderSource(write_folder(tmp_path / "demo", package_files())))
    document = straight_document(count=4, spacing=2.0)
    for sample in document["centreline"]["samples"]:
        sample["p"] = [1.0 + sample["s"], 0.3, 5.0]
        sample["halfWidthLeft"] = sample["halfWidthRight"] = 2.0
    prepare(document, package)
    assert seen == [package]
