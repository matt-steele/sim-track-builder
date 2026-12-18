"""Chores: the command line, each chore through `main`."""

import json
import zipfile

from stb_plus.chores import cli


def test_slice_check_chore(capsys):
    assert cli.main(["slice-check", "Chores: one two"]) == 0
    assert capsys.readouterr().out == "chores-one-two\n"
    assert cli.main(["slice-check", "bad"]) == 1
    assert capsys.readouterr().err.startswith("refused:")


def test_fixture_and_terrain_chores(tmp_path, capsys):
    table = tmp_path / "f.json"
    table.write_text(json.dumps({"a": {"document": "d", "package": "p", "terrain": "t.zip"}}))
    assert cli.main(["fixture", str(table), "a"]) == 0
    assert capsys.readouterr().out.split() == ["document=d", "package=p", "terrain=t.zip"]
    (tmp_path / "art").mkdir()
    (tmp_path / "art" / "ingest.json").write_text("{}")
    assert cli.main(["terrain", str(tmp_path / "art"), str(tmp_path / "s")]) == 0
    assert capsys.readouterr().out.strip() == str(tmp_path / "art")


def test_deliver_files_chore(tmp_path, capsys):
    package = tmp_path / "build" / "track"
    package.mkdir(parents=True)
    (package / "track.kn5").write_bytes(b"k")
    (tmp_path / "pics").mkdir()
    (tmp_path / "pics" / "aerial.png").write_bytes(b"p")
    report = tmp_path / "r.json"
    report.write_text(json.dumps({"passed": True, "seconds": 1}))
    argv = ["deliver-files", "Chores: one two", "cholla", "--root", str(tmp_path / "out")]
    argv += ["--package", str(package), "--pictures", str(tmp_path / "pics")]
    argv += ["--report", str(report), "--ref", "main", "--commit", "abcdef0123"]
    assert cli.main(argv) == 0
    out = capsys.readouterr().out
    assert "track_ac_main_abcdef0.zip" in out
    assert "Build passed: True" in out
    delivered = tmp_path / "out" / "chores-one-two"
    assert zipfile.ZipFile(delivered / "track_ac_main_abcdef0.zip").namelist() == [
        "track/track.kn5"
    ]
    assert (delivered / "delivery-cholla.md").is_file()
