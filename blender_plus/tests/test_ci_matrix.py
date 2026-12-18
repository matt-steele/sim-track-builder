"""The scene-export CI job runs one matrix entry per fixture, so none is left out."""

from __future__ import annotations

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
# why: the workflow lives in the repository root's .github/, one folder above blender_plus/.
WORKFLOW = ROOT.parent / ".github/workflows/blender-plus.yml"
FIXTURE_LINE = re.compile(r"^\s+fixture: \[(?P<names>[^\]]*)\]", re.MULTILINE)


def test_the_scene_export_matrix_lists_every_fixture_with_a_document() -> None:
    """The workflow's fixture list equals the fixtures that hold a document."""
    workflow = WORKFLOW.read_text(encoding="utf-8")
    match = FIXTURE_LINE.search(workflow)
    assert match is not None
    listed = sorted(name.strip() for name in match["names"].split(","))
    documents = (ROOT / "contract/fixtures").glob("*/*.stb-intermediate.json")
    assert listed == sorted(p.parent.name for p in documents)
