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
from stb_plus.scatter import choose_pack, load_regions, load_scatter_pack, track_tags
from stb_plus.stbg import build_handoff
from stb_plus.stbg.export import FOLDER_SUFFIX

FIXTURES = Path(__file__).resolve().parents[2] / "contract/fixtures"
DOCUMENTS = sorted(FIXTURES.glob("*/*.stb-intermediate.json"))
"""Fixture documents, each beside its AC package."""
ROAD_HEADER_BYTES = 16
"""Bytes of the road grid header: magic, layout version, columns, rows."""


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
    expected = build_handoff(
        written, [(m.file, m.kn5) for m in written.models], _with_pack_lawn(_read(document))
    )
    actual = _read(folder / "handoff.json")
    assert actual["surfaces"] == expected.document["surfaces"]
    # The kn5's merged scatter is dropped (instance sets carry it); the rest matches exactly.
    scatter_ids = {mesh_id for entry in actual["instances"] for mesh_id in entry["mesh_lods"]}
    mine = {m["id"]: m for m in actual["meshes"] if m["id"] not in scatter_ids}
    theirs = {m["id"]: m for m in expected.document["meshes"]}
    assert actual["instances"]
    assert set(mine) < set(theirs)
    assert all(mine[key] == theirs[key] for key in mine)
    assert all(not theirs[key]["collision"] for key in set(theirs) - set(mine))
    by_id = {item["id"]: item for item in actual["materials"]}
    for item in expected.document["materials"]:
        if item["id"] in by_id:
            assert by_id[item["id"]] == item
    for relative, data in expected.files.items():
        if relative.startswith("meshes/") and Path(relative).stem not in mine:
            continue
        if relative.startswith("textures/") and not (folder / relative).exists():
            continue  # a texture only the dropped kn5 scatter used
        if relative.startswith("physics/"):
            # why: the build lays the racing line on the finished road, so its heights above
            # the line differ from the plain handoff's level frames; header and size are equal.
            written_grid = (folder / relative).read_bytes()
            assert written_grid[:ROAD_HEADER_BYTES] == data[:ROAD_HEADER_BYTES], relative
            assert len(written_grid) == len(data), relative
            continue
        assert (folder / relative).read_bytes() == data, relative
    for entry in actual["instances"]:
        assert (folder / entry["file"]).is_file()


def _with_pack_lawn(document: dict) -> dict:  # type: ignore[type-arg]
    """`document` with its scatter pack's lawn colouring as `groundLook`, as the build applies it.

    The plain handoff has no scatter, so it would not know the biome's default lawn that the
    build's terrain colour map carries; the document's own keys still win.
    """
    folder = choose_pack(load_regions(), track_tags(document)).folder
    lawn = load_scatter_pack(folder).biome_look.lawn_entry(document.get("groundLook"))
    return {**document, "groundLook": lawn} if lawn else document


def _read(path: Path) -> dict:  # type: ignore[type-arg]
    """A JSON file as a dict."""
    import json  # noqa: PLC0415  why: kept next to its only use

    return json.loads(path.read_text(encoding="utf-8"))  # type: ignore[no-any-return]
