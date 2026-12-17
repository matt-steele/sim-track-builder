"""The Blender build writes its package from the saved .blend's Game collection, and that
package is byte-identical to the one `stb-plus export` writes without Blender.

Runs in the pinned headless Blender only (`scripts/blender/test.sh`). Every fixture with
a document is built (no AO bake, which only `scripts/blender/build.sh` runs in CI).
"""

from __future__ import annotations

import json
from pathlib import Path

import bpy
import pytest

from stb_plus.blender import BuildOptions, run
from stb_plus.blender.game import GAME
from stb_plus.blender.game_read import game_models
from stb_plus.build import ExportOptions, export_track, terrain_sources
from stb_plus.core import write_kn5

FIXTURES = Path(__file__).resolve().parents[2] / "contract/fixtures"
DOCUMENTS = sorted(FIXTURES.glob("*/*.stb-intermediate.json"))


def _files(folder: Path) -> dict[str, bytes]:
    return {
        p.relative_to(folder).as_posix(): p.read_bytes() for p in folder.rglob("*") if p.is_file()
    }


@pytest.mark.parametrize("document", DOCUMENTS, ids=lambda p: p.parent.name)
def test_the_scene_package_is_byte_identical_to_the_plan_package(
    document: Path, tmp_path: Path
) -> None:
    package = next(document.parent.glob("*_ac.zip"))
    # The Blender build: its kn5 files come from the reopened .blend's Game collection.
    blend = tmp_path / "scene" / "track.blend"
    report = run(BuildOptions(document, package, blend, bake=False))
    assert report["kn5From"] == GAME
    assert report["passed"], report["problems"] + report["export"]["problems"]
    # The plan path, with the same terrain sources the build used.
    data = json.loads(document.read_text(encoding="utf-8"))
    sources = terrain_sources(data, document.parent, None)
    plain = export_track(data, package, tmp_path / "plan", ExportOptions(terrain=sources))
    assert plain["passed"]
    track = report["trackId"]
    scene, plan = _files(blend.parent / track), _files(tmp_path / "plan" / track)
    assert sorted(scene) == sorted(plan)
    assert [name for name in scene if scene[name] != plan[name]] == []
    # The saved .blend still holds what was written: Game reads back to the same kn5.
    bpy.ops.wm.open_mainfile(filepath=str(blend))
    for file, kn5 in game_models():
        assert write_kn5(kn5) == scene[file]
