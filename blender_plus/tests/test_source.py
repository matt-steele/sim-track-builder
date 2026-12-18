"""Package sources: folders, zips, unsafe paths and size limits."""

import zipfile

import pytest

from builders import package_files, write_folder, write_zip
from stb_plus.core import source as source_module
from stb_plus.core.source import FolderSource, SourceError, ZipSource, open_source


def test_folder_source_reads_and_lists(tmp_path):
    folder = write_folder(tmp_path / "demo", package_files())
    source = open_source(folder)
    assert isinstance(source, FolderSource)
    assert source.name == "demo"
    assert source.read("data/surfaces.ini").startswith(b"[SURFACE_0]")
    assert source.paths() == sorted(package_files())


def test_zip_source_strips_the_ac_suffix_and_reads(tmp_path):
    source = open_source(write_zip(tmp_path / "demo_ac.zip", package_files()))
    assert isinstance(source, ZipSource)
    assert source.name == "demo"
    assert source.read("models.ini").startswith(b"[MODEL_0]")
    assert source.paths() == sorted(package_files())
    assert ZipSource(write_zip(tmp_path / "Other.ZIP", {"a": b""})).name == "Other"


def test_missing_files_raise(tmp_path):
    folder = FolderSource(write_folder(tmp_path / "demo", package_files()))
    archive = ZipSource(write_zip(tmp_path / "demo.zip", package_files()))
    for source in (folder, archive):
        with pytest.raises(SourceError, match="missing"):
            source.read("nope.ini")


@pytest.mark.parametrize("bad", ["../x", "/etc/passwd", "a/../../b", ""])
def test_unsafe_paths_are_refused(tmp_path, bad):
    folder = FolderSource(write_folder(tmp_path / "demo", package_files()))
    with pytest.raises(SourceError, match="unsafe"):
        folder.read(bad)


def test_zip_with_a_climbing_member_is_refused(tmp_path):
    path = tmp_path / "evil.zip"
    with zipfile.ZipFile(path, "w") as archive:
        archive.writestr("../escape.txt", b"x")
    with pytest.raises(SourceError, match="unsafe"):
        ZipSource(path)


def test_oversized_zips_are_refused(tmp_path, monkeypatch):
    path = write_zip(tmp_path / "big.zip", {"a": b"12345", "b": b"12345"})
    monkeypatch.setattr(source_module, "MAX_MEMBER_BYTES", 4)
    with pytest.raises(SourceError, match="member exceeds"):
        ZipSource(path)
    monkeypatch.setattr(source_module, "MAX_MEMBER_BYTES", 100)
    monkeypatch.setattr(source_module, "MAX_TOTAL_BYTES", 8)
    with pytest.raises(SourceError, match="content exceeds"):
        ZipSource(path)


def test_open_source_refuses_other_paths(tmp_path):
    (tmp_path / "note.txt").write_text("x")
    with pytest.raises(SourceError, match="neither"):
        open_source(tmp_path / "note.txt")
