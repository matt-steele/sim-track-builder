"""Chores: fixtures, terrain artefacts, package zips and delivered files."""

import json
import zipfile
from pathlib import Path

import pytest

from stb_plus.chores import (
    ChoreError,
    Delivery,
    deliver_files,
    read_fixture,
    terrain_folder,
    zip_package,
)


def make_package(root):
    """A package folder `cholla_ridge/` with a kn5 and an ai file."""
    package = root / "cholla_ridge"
    (package / "ai").mkdir(parents=True)
    (package / "cholla_ridge.kn5").write_bytes(b"kn5")
    (package / "ai" / "fast_lane.ai").write_bytes(b"ai")
    return package


def test_fixtures_are_read_by_name(tmp_path):
    table = tmp_path / "deliver.json"
    table.write_text(json.dumps({"a": {"document": "d.json", "package": "p.zip"}}))
    fixture = read_fixture(table, "a")
    assert (str(fixture.document), str(fixture.package), fixture.terrain) == (
        "d.json",
        "p.zip",
        None,
    )
    with pytest.raises(ChoreError, match="known: a"):
        read_fixture(table, "b")


def test_every_delivery_fixture_exists():
    table = Path("scripts/deliver.json")
    for name in json.loads(table.read_text()):
        fixture = read_fixture(table, name)
        assert fixture.document.is_file(), name
        assert fixture.package.is_file(), name


def test_terrain_is_found_in_a_folder_or_a_zip(tmp_path):
    folder = tmp_path / "art" / "abc"
    folder.mkdir(parents=True)
    (folder / "ingest.json").write_text("{}")
    assert terrain_folder(tmp_path / "art", tmp_path / "x") == folder
    archive = tmp_path / "art.zip"
    with zipfile.ZipFile(archive, "w") as handle:
        handle.write(folder / "ingest.json", "abc/ingest.json")
    assert terrain_folder(archive, tmp_path / "unzipped") == tmp_path / "unzipped" / "abc"
    with pytest.raises(ChoreError, match="not an ingest artefact"):
        terrain_folder(tmp_path / "x", tmp_path / "y")


def test_package_zips_are_one_folder_and_repeatable(tmp_path):
    package = make_package(tmp_path)
    first = zip_package(package, tmp_path / "a.zip")
    second = zip_package(package, tmp_path / "b.zip")
    assert first.read_bytes() == second.read_bytes()
    names = zipfile.ZipFile(first).namelist()
    assert names == ["cholla_ridge/ai/fast_lane.ai", "cholla_ridge/cholla_ridge.kn5"]
    (tmp_path / "empty").mkdir()
    with pytest.raises(ChoreError, match="no files"):
        zip_package(tmp_path / "empty", tmp_path / "c.zip")


def test_delivered_files_are_named_and_package_first(tmp_path):
    package = make_package(tmp_path / "build")
    pictures = tmp_path / "preview"
    pictures.mkdir()
    for view in ("chase_1.png", "aerial.png", "notes.txt"):
        (pictures / view).write_bytes(b"png")
    report = tmp_path / "track.report.json"
    report.write_text("{}")
    delivery = Delivery("Chores: scripted delivery", tmp_path / "root", "main", "0123456789")
    files = deliver_files(delivery, package, pictures, report)
    assert [path.name for path in files] == [
        "cholla_ridge_ac_main_0123456.zip",
        "cholla_ridge_aerial_main_0123456.png",
        "cholla_ridge_chase_1_main_0123456.png",
        "cholla_ridge_report_main_0123456.json",
    ]
    assert {path.parent for path in files} == {tmp_path / "root" / "chores-scripted-delivery"}
