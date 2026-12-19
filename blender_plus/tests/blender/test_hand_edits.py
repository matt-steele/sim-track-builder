"""Hand edits in Blender: an override survives a rebuild and reaches the kn5 (TP-121).

Runs in the pinned headless Blender only (`scripts/blender/test.sh`). Each test builds a
fixture without the bakes, edits the saved scene the way a person would, and rebuilds or
runs Bake and export on it.
"""

from __future__ import annotations

from dataclasses import replace
from pathlib import Path

import bpy
import numpy as np
import pytest

from stb_plus.blender import BuildOptions, options_from_scene, overrides, run
from stb_plus.blender.game import GAME
from stb_plus.blender.game_read import game_models
from stb_plus.core import BUILTIN_SURFACES, classify_mesh, load_package, open_source
from stb_plus.panel import RECORD_PROPERTY, RecordError
from stb_plus.scene import RECORD_KEY

FIXTURES = Path(__file__).resolve().parents[2] / "contract/fixtures"
DOCUMENT = sorted(FIXTURES.glob("*/*.stb-intermediate.json"))[0]
PACKAGE = next(DOCUMENT.parent.glob("*_ac.zip"))
MOVE_M = 0.5
"""How far a test moves one vertex."""


@pytest.fixture
def built(tmp_path: Path) -> tuple[BuildOptions, dict]:
    """A fixture built without bakes: its options, and the report; its scene stays open."""
    options = BuildOptions(DOCUMENT, PACKAGE, tmp_path / "t.blend", bake=False)
    return options, run(options)


def _game_object(role: str) -> bpy.types.Object:
    """The first Game mesh object whose kn5 name makes it a `role` mesh (physics or visual)."""
    for part in bpy.data.collections[GAME].children:
        for obj in part.objects:
            name = str(obj[RECORD_KEY]["name"])
            found = classify_mesh(name, BUILTIN_SURFACES).role
            # why: names that start with digits are physics by the track's own surface keys.
            if found == "visual" and name[:1].isdigit():
                found = "physics?"
            if obj.type == "MESH" and found == role and len(obj.data.vertices) >= 3:
                return obj
    raise AssertionError(f"no {role} mesh in {GAME}")


def _first_vertex(node: str) -> np.ndarray:
    """The first vertex of kn5 mesh `node`, from the Game collection as exported."""
    for _, kn5 in game_models():
        for found, _ in kn5.root.walk():
            if found.name == node and found.mesh is not None:
                return np.asarray(found.mesh.positions[0], dtype=np.float64)
    raise AssertionError(f"no mesh {node} in Game")


def _protected_and_moved(role: str = "visual") -> tuple[bpy.types.Object, str, np.ndarray]:
    """Protects a `role` Game mesh, moves its copy's first vertex; (copy, node, original)."""
    source = _game_object(role)
    node = str(source[RECORD_KEY]["name"])
    original = _first_vertex(node)
    copy = overrides.protect(source)
    copy.data.vertices[0].co.z += MOVE_M
    return copy, node, original


def _why(report: dict) -> str:
    """Everything that can fail a report, for an assertion message."""
    return str(
        {
            "problems": report["problems"],
            "export": report["export"].get("problems"),
            "conform": report["conform"]["problems"],
            "overrides": report["overrides"],
        }
    )


def _save(options: BuildOptions) -> None:
    """Saves the open scene where the build wrote it, as a person would."""
    bpy.ops.wm.save_as_mainfile(filepath=str(options.output))


def test_protect_refuses_what_is_not_a_game_mesh_and_a_second_copy(built) -> None:
    """Only Game mesh objects can be protected, and each node once."""
    stray = bpy.data.objects.new("stray", None)
    with pytest.raises(ValueError, match="not a mesh object"):
        overrides.protect(stray)
    source = _game_object("visual")
    overrides.protect(source)
    with pytest.raises(ValueError, match="already protected"):
        overrides.protect(source)


def test_capture_reads_a_moved_vertex_in_the_kn5_frame(built) -> None:
    """The edit is the original mesh with one vertex moved by exactly the edit's length."""
    copy, node, original = _protected_and_moved()
    captured, problems = overrides.capture()
    assert problems == []
    assert [o.key.node for o in captured] == [node]
    moved = captured[0].vertices[0, 0:3].astype(np.float64)
    assert np.linalg.norm(moved - original) == pytest.approx(MOVE_M, abs=1e-4)
    assert copy.hide_render is False  # the object; the collection is what never renders
    assert bpy.data.collections[overrides.COLLECTION].hide_render


def test_an_override_survives_a_rebuild_and_reaches_the_kn5(built) -> None:
    """Done when: the edit is in the rebuilt Game, in the report and in the written kn5."""
    options, first = built
    assert first["passed"], _why(first)  # the plain build is the baseline
    _, node, original = _protected_and_moved()
    _save(options)
    report = run(options)
    assert report["passed"], _why(report)
    assert [key.rsplit("/", 1)[1] for key in report["overrides"]["applied"]] == [node]
    assert np.linalg.norm(_first_vertex(node) - original) == pytest.approx(MOVE_M, abs=1e-4)
    # The edit is still in the protected collection, ready for the next rebuild.
    assert len(bpy.data.collections[overrides.COLLECTION].objects) == 1
    package = load_package(open_source(options.output.parent / report["trackId"]))
    written = next(
        n for model in package.models for n, _ in model.kn5.root.walk() if n.name == node and n.mesh
    )
    assert np.linalg.norm(written.mesh.positions[0] - original) == pytest.approx(MOVE_M, abs=1e-4)


def test_bake_and_export_runs_on_the_edited_scene(built) -> None:
    """Phases 4 and 5 on the saved scene: no rebuild, the edit applied, every check passed."""
    options, _ = built
    _, node, original = _protected_and_moved()
    _save(options)
    edited = options_from_scene()
    assert edited.from_blend
    assert edited.output == options.output
    report = run(replace(edited, keep_ui=False))
    assert report["passed"], _why(report)
    assert len(report["overrides"]["applied"]) == 1
    assert np.linalg.norm(_first_vertex(node) - original) == pytest.approx(MOVE_M, abs=1e-4)


def test_a_moved_physics_vertex_fails_the_export_check(built) -> None:
    """Done when: a physics mesh moved in the scene fails the build's check and its report."""
    options, _ = built
    physics = next(o for o in bpy.data.objects if o.get("stb_role") == "physics")
    physics.data.vertices[0].co.z += MOVE_M
    _save(options)
    report = run(replace(options_from_scene(), keep_ui=False))
    assert not report["passed"]
    assert any("vertices moved" in problem for problem in report["problems"])


def test_an_override_of_a_physics_mesh_is_refused(built) -> None:
    """Physics passes through unchanged: an override of it is a failure, and not applied."""
    options, _ = built
    _, node, original = _protected_and_moved("physics")
    _save(options)
    report = run(options)
    assert not report["passed"]
    assert any("physics mesh" in problem for problem in report["problems"])
    assert report["overrides"]["applied"] == []
    assert np.linalg.norm(_first_vertex(node) - original) == pytest.approx(0.0, abs=1e-6)


def test_a_file_that_was_never_built_has_no_record(tmp_path: Path) -> None:
    """Bake and export says to build first, rather than guessing the inputs."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    assert RECORD_PROPERTY not in bpy.context.scene
    with pytest.raises(RecordError, match="build it first"):
        options_from_scene()
