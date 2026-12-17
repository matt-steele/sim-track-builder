"""The run-off in the polished package: copies drawn, physics hidden by flags only (T-58).

Covers FR-9 and FR-13 (stock shaders, CC0 textures), FR-22 (output checks, proven on
broken output) and Matt's render-flag decision.
"""

from dataclasses import replace

import numpy as np
import pytest

from builders import DummySpec, MeshSpec, kn5_bytes, package_files, sample_tree, write_folder
from runoff_builders import square_area, straight_edges
from stb_plus.build import export_package, from_blender, physics_meshes, prepare, runoff_objects
from stb_plus.build.export import CSP_ALIASES, hidden_meshes
from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.kn5_runoff import (
    RUNOFF_GROUP,
    kerb_triangles,
    runoff_areas,
    runoff_kn5,
    runoff_node,
    with_runoff,
)
from stb_plus.build.output_check import material_problems
from stb_plus.build.runoff_check import copy_problems, cover_problems, runoff_problems
from stb_plus.core import Mesh, Node, load_package, open_source, read_kn5
from stb_plus.core.source import FolderSource
from stb_plus.runoff import RunoffBuild, build_runoff
from test_build_kn5_export import _document

SAND = MeshSpec("1SAND0", [[0, 0, 12], [10, 0, 12], [10, 0, 20], [0, 0, 20]], [0, 2, 1, 0, 3, 2])


def _files():
    tree = sample_tree()
    tree.children.append(SAND)
    return package_files() | {"demo.kn5": kn5_bytes(tree)}


@pytest.fixture
def exported(tmp_path):
    """(source package, written package, report, plan) for the demo track with a sand trap."""
    source = FolderSource(write_folder(tmp_path / "src" / "demo", _files()))
    package = load_package(source)
    plan = prepare(_document(), package)
    report = export_package(plan, package, source, tmp_path / "out")
    return package, load_package(open_source(report.folder)), report, plan


def test_export_hides_the_sand_and_draws_its_copy(exported):
    _, after, report, plan = exported
    assert report.passed, report.problems
    assert report.as_dict()["runoffMeshes"] == 1
    assert "1SAND0" in report.hidden
    assert hidden_meshes(plan, physics_meshes(after), after) == report.hidden
    kn5 = after.models[0].kn5
    sand = next(c for c in kn5.root.children if c.name == "1SAND0")
    assert (sand.mesh.visible, sand.mesh.renderable) == (False, False)
    group = kn5.root.children[-1]
    assert group.name == RUNOFF_GROUP
    (copy,) = group.children
    assert copy.name == "polish_sand_1SAND0"
    assert kn5.materials[copy.mesh.material_id].name == "polish_sand"
    assert "LICENSES/surfaces_runoff.txt" in {f.path for f in after.files}
    assert CSP_ALIASES["polish_sand_"] == "SAND"


def test_runoff_areas_bring_vertices_into_the_world(tmp_path):
    package = load_package(FolderSource(write_folder(tmp_path / "demo", _files())))
    (area,) = runoff_areas(physics_meshes(package))
    assert area.name == "1SAND0"
    assert area.surface == "SAND"
    assert np.array_equal(area.vertices[:, 0:3], np.asarray(SAND.positions, dtype=float))
    assert np.array_equal(area.vertices[:, 3:6], np.tile([0.0, 1.0, 0.0], (4, 1)))


def test_kerb_triangles_are_the_kerbs_world_triangles_only(tmp_path):
    # T-64: painted bands start at the kerbs.
    kerb = MeshSpec("1KERB0", [[6, 0, 0], [7, 0, 0], [7, 0, 30]], [0, 2, 1])
    tree = sample_tree()
    tree.children += [SAND, DummySpec("up", np.diag([1.0, 1.0, 1.0, 1.0]), [kerb])]
    tree.children[-1].matrix[3, 1] = 2.0
    files = package_files() | {"demo.kn5": kn5_bytes(tree)}
    meshes = physics_meshes(load_package(FolderSource(write_folder(tmp_path / "demo", files))))
    triangles = kerb_triangles(meshes)
    assert triangles.shape == (1, 3, 3)
    assert np.allclose(triangles[0, :, 1], 2.0)
    assert kerb_triangles([m for m in meshes if m.surface != "KERB"]).shape == (0, 3, 3)


def test_runoff_areas_turn_normals_with_a_moved_dummy(tmp_path):
    turn = np.array([[0, 0, -1, 0], [0, 1, 0, 0], [1, 0, 0, 0], [0, 0, 0, 1]], dtype=float)
    sand = MeshSpec("1SAND0", SAND.positions, SAND.indices)
    tree = sample_tree()
    tree.children.append(DummySpec("moved", turn, [sand]))
    files = package_files() | {"demo.kn5": kn5_bytes(tree)}
    package = load_package(FolderSource(write_folder(tmp_path / "demo", files)))
    (area,) = runoff_areas(physics_meshes(package))
    assert np.allclose(area.vertices[:, 3:6], [0.0, 1.0, 0.0])
    assert np.allclose(area.vertices[:, 8:11], [0.0, 0.0, -1.0])


def test_with_runoff_passes_through_without_a_build_and_refuses_clashes(exported):
    package, _, _, plan = exported
    models = [PolishedModel(m.file, m.kn5) for m in package.models]
    assert with_runoff(models, None) is models
    assert with_runoff(models, RunoffBuild(())) is models
    kn5 = runoff_kn5(models[0].kn5, plan.runoff)
    with pytest.raises(ValueError, match="already has"):
        runoff_kn5(kn5, plan.runoff)


def test_with_runoff_joins_the_first_model_without_a_road(exported):
    package, _, _, plan = exported
    models = [PolishedModel(m.file, m.kn5) for m in package.models]
    (out,) = with_runoff(models, plan.runoff)
    assert out.kn5.root.children[-1].name == RUNOFF_GROUP


def test_runoff_node_is_drawn_without_shadows():
    build = build_runoff([square_area("1GRAVEL0", "GRAVEL", (6.0, 10.0), 6.0)], straight_edges())
    node = runoff_node(build.meshes[0], 7)
    assert (node.mesh.visible, node.mesh.renderable, node.mesh.cast_shadows) == (True, True, False)
    assert node.mesh.material_id == 7
    assert node.mesh.vertices.dtype == np.float32


def test_check_flags_missing_moved_and_physical_copies(exported):
    before, after, _, _ = exported
    hidden = [m for m in physics_meshes(after) if m.node.name == "1SAND0"]
    assert runoff_problems(after, hidden, material_problems) == []
    assert runoff_problems(after, [], material_problems) == []
    kn5 = after.models[0].kn5
    (copy,) = kn5.root.children[-1].children
    assert cover_problems(hidden[0], {}) == [
        "physics mesh 1SAND0 is hidden but has no run-off copy polish_sand_1SAND0"
    ]
    moved = copy.mesh.vertices.copy()
    moved[:, 1] += 0.5
    shifted = replace(copy, mesh=replace(copy.mesh, vertices=moved))
    assert cover_problems(hidden[0], {copy.name: shifted}) == [
        "run-off copy polish_sand_1SAND0 does not match 1SAND0"
    ]
    keys = ("SAND",)
    assert copy_problems(replace(copy, name="1SAND_copy"), keys) == [
        "run-off copy 1SAND_copy would be physical"
    ]
    big = replace(copy, mesh=replace(copy.mesh, vertices=np.zeros((70000, 11), np.float32)))
    assert copy_problems(big, keys) == [f"run-off copy {copy.name} has 70000 vertices"]
    no_group = replace(
        after.models[0], kn5=replace(kn5, root=replace(kn5.root, children=kn5.root.children[:-1]))
    )
    stripped = replace(after, models=(no_group,))
    assert runoff_problems(stripped, hidden, material_problems) == [
        f"no {RUNOFF_GROUP} group in the output"
    ]
    assert before.track_id == "demo"


def test_written_copy_reads_back_identical(exported):
    _, _, report, plan = exported
    kn5 = read_kn5((report.folder / "demo.kn5").read_bytes())
    (copy,) = kn5.root.children[-1].children
    assert isinstance(copy, Node)
    assert isinstance(copy.mesh, Mesh)
    assert np.array_equal(copy.mesh.vertices, plan.runoff.meshes[0].vertices)


def test_runoff_objects_give_blender_meshes_with_atlas_uvs(exported):
    _, _, _, plan = exported
    assert runoff_objects(None) == []
    (data,) = runoff_objects(plan.runoff)
    copy = plan.runoff.meshes[0]
    assert data.name == copy.name
    assert data.tags == {"stb_role": "runoff", "stb_surface": "SAND", "stb_source": "1SAND0"}
    assert np.allclose(from_blender(data.vertices), copy.vertices[:, 0:3])
    assert np.array_equal(data.faces.ravel(), copy.indices)
    assert np.allclose(data.uvs, copy.vertices[:, 6:8])
