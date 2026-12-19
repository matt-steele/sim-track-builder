"""The fixture pack check (`scripts/checks/stbg_pack.py`): writing, packing and failing."""

from __future__ import annotations

import stat
import sys
from pathlib import Path

import pytest

from checks import stbg_pack

PASSING = '#!/bin/sh\nmkdir -p "$2"\nexit 0\n'
FAILING = '#!/bin/sh\necho "findings: bad" >&2\nexit 1\n'


def fake_packer(folder: Path, script: str) -> Path:
    """An executable stand-in for `stbg-pack` that runs `script`."""
    path = folder / "stbg-pack"
    path.write_text(script, encoding="utf-8")
    path.chmod(path.stat().st_mode | stat.S_IXUSR)
    return path


posix_only = pytest.mark.skipif(
    sys.platform == "win32", reason="the stand-in packer is a shell script"
)


def test_fixture_documents_pairs_each_package_with_its_document() -> None:
    """Only fixtures that ship their editor document are listed, with their package."""
    pairs = stbg_pack.fixture_documents()
    assert pairs
    for package, document in pairs:
        assert package.name.endswith(stbg_pack.PACKAGE_SUFFIX)
        assert document.name.endswith(stbg_pack.DOCUMENT_SUFFIX)
        assert package.parent == document.parent


def test_write_fixture_handoff_writes_a_handoff_folder(tmp_path: Path) -> None:
    """The folder holds a `handoff.json` and the terrain and road grid files."""
    package, document = stbg_pack.fixture_documents()[0]
    folder = stbg_pack.write_fixture_handoff(package, document, tmp_path)
    assert (folder / "handoff.json").is_file()
    assert (folder / "physics" / "road_surface.bin").is_file()
    assert (folder / "maps" / "terrain_height.exr").is_file()


@posix_only
def test_pack_fixtures_passes_when_every_package_packs(tmp_path: Path) -> None:
    """A packer that succeeds for every handoff gives exit code 0."""
    pack = fake_packer(tmp_path, PASSING)
    assert stbg_pack.pack_fixtures(pack, tmp_path / "work") == 0


@posix_only
def test_pack_fixtures_fails_and_shows_the_packers_report(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """A packer that refuses gives exit code 1 and its message on stderr."""
    pack = fake_packer(tmp_path, FAILING)
    assert stbg_pack.pack_fixtures(pack, tmp_path / "work") == 1
    assert "findings: bad" in capsys.readouterr().err


def test_pack_fixtures_refuses_when_no_fixture_has_a_document(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """An empty fixture list cannot pass by packing nothing."""
    monkeypatch.setattr(stbg_pack, "fixture_documents", list)
    assert stbg_pack.pack_fixtures(tmp_path / "none", tmp_path / "work") == 1


@posix_only
def test_main_reads_the_command_line(tmp_path: Path) -> None:
    """The packer and work folder come from the arguments."""
    pack = fake_packer(tmp_path, PASSING)
    assert stbg_pack.main([str(pack), str(tmp_path / "work")]) == 0
