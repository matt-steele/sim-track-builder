"""The Blender build writes the `.stbg` handoff from the same scene as the kn5 package.

Runs in the pinned headless Blender only (`scripts/blender/test.sh`). Every fixture with a
document is built with the handoff on; the handoff's meshes, materials and surfaces must
equal those built from the kn5 files the same build wrote, and its GLB and texture bytes
must match, so the two outputs cannot drift apart.
"""

from __future__ import annotations

from pathlib import Path

import pytest

from stb_plus.blender import BuildOptions, run
from stb_plus.core import load_package, open_source
from stb_plus.stbg import build_handoff
from stb_plus.stbg.export import FOLDER_SUFFIX

FIXTURES = Path(__file__).resolve().parents[2] / "contract/fixtures"
DOCUMENTS = sorted(FIXTURES.glob("*/*.stb-intermediate.json"))
"""Fixture documents, each beside its AC package."""
SAME_PARTS = ("surfaces", "materials", "meshes")
"""Manifest parts that depend only on the kn5 files."""


@pytest.mark.parametrize("document", DOCUMENTS, ids=lambda p: p.parent.name)
def test_the_handoff_matches_the_kn5_package_of_the_same_build(
    document: Path, tmp_path: Path
) -> None:
    package = next(document.parent.glob("*_ac.zip"))
    blend = tmp_path / "scene" / "track.blend"
    report = run(BuildOptions(document, package, blend, bake=False, stbg=True))
    assert report["passed"], report["problems"] + report["export"]["problems"]
    track = report["trackId"]
    folder = blend.parent / f"{track}{FOLDER_SUFFIX}"
    assert report["stbg"]["folder"] == folder.name
    assert (folder / "handoff.json").is_file()
    # The kn5 files the same build wrote, turned into a handoff the plain way.
    written = load_package(open_source(blend.parent / track))
    expected = build_handoff(written, [(m.file, m.kn5) for m in written.models], _read(document))
    actual = _read(folder / "handoff.json")
    for part in SAME_PARTS:
        assert actual[part] == expected.document[part], part
    for relative, data in expected.files.items():
        assert (folder / relative).read_bytes() == data, relative


def _read(path: Path) -> dict:  # type: ignore[type-arg]
    """A JSON file as a dict."""
    import json  # noqa: PLC0415  why: kept next to its only use

    return json.loads(path.read_text(encoding="utf-8"))  # type: ignore[no-any-return]
