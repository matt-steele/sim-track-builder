"""Game objects carry semantic tags, and a kn5 node is named from its tags.

Runs in the pinned headless Blender only (`scripts/blender/test.sh`).
"""

from __future__ import annotations

from pathlib import Path

import bpy
import pytest

from stb_plus.blender.game import GAME, realise_game
from stb_plus.blender.game_read import game_models
from stb_plus.core import load_package, open_source
from stb_plus.scene import TAGS_KEY, SemanticTags, tags_record

FIXTURES = Path(__file__).resolve().parents[2] / "contract/fixtures"
PACKAGE = sorted(FIXTURES.glob("*/*_ac.zip"))[0]


@pytest.fixture(autouse=True)
def _realised() -> None:
    """An empty scene holding the Game collection of the first fixture's first kn5."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    package = load_package(open_source(PACKAGE))
    first = package.models[0]
    realise_game([(first.file, first.kn5)])


def test_every_game_object_is_tagged() -> None:
    """No object of Game is left without tags."""
    objects = [o for part in bpy.data.collections[GAME].children for o in part.objects]
    assert objects
    assert all(TAGS_KEY in o for o in objects)


def test_retagging_an_object_renames_its_node() -> None:
    """The AC node name comes from the tags, not from the Blender object name."""
    target = next(o for o in bpy.data.objects if o.type == "MESH")
    target[TAGS_KEY] = tags_record(SemanticTags("visual", "renamed_by_tags"))
    root = game_models()[0][1].root
    assert "renamed_by_tags" in {node.name for node, _ in root.walk()}
