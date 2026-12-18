"""The Blender build refuses bad inputs in its read step, before the open file is emptied.

Runs in the pinned headless Blender only (`scripts/blender/test.sh`).
"""

from __future__ import annotations

from pathlib import Path

import bpy
import pytest

from stb_plus.blender import BuildOptions, run
from stb_plus.ingest import ArtefactError

FIXTURES = Path(__file__).resolve().parents[2] / "contract/fixtures"
DOCUMENT = sorted(FIXTURES.glob("*/*.stb-intermediate.json"))[0]


def test_a_bad_artefact_stops_the_build_before_the_scene_is_emptied(tmp_path: Path) -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    kept = bpy.data.objects.new("person's work", None)
    package = next(DOCUMENT.parent.glob("*_ac.zip"))
    options = BuildOptions(DOCUMENT, package, tmp_path / "t.blend", terrain=tmp_path / "none")
    with pytest.raises(ArtefactError):
        run(options)
    assert bpy.data.objects.get(kept.name) is not None
