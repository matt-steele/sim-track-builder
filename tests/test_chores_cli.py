"""Chores: the command line, each chore through `main` with an offline GitHub."""

import json
import subprocess
import zipfile
from pathlib import Path

import pytest

from chores_fakes import REPO, FakeApi, pr_answers, runs
from stb_plus.chores import cli

ROOT = Path(__file__).resolve().parents[1]


@pytest.fixture
def offline(monkeypatch):
    """No git calls: origin is REPO and the branch is `claude/b`."""
    monkeypatch.setattr(cli, "origin_repo", lambda: REPO)
    real = subprocess.run

    def fake_run(command, **kwargs):
        if command[:2] == ["git", "branch"]:
            return subprocess.CompletedProcess(command, 0, "claude/b\n", "")
        return real(command, **kwargs)

    monkeypatch.setattr(cli.subprocess, "run", fake_run)


def test_origin_repo_reads_this_checkout(monkeypatch):
    monkeypatch.chdir(ROOT)
    assert "/" in cli.origin_repo()


def test_slice_chores(tmp_path, monkeypatch, capsys):
    monkeypatch.chdir(tmp_path)
    assert cli.main(["slice-check", "Chores: one two"]) == 0
    assert capsys.readouterr().out == "chores-one-two\n"
    assert cli.main(["slice-new", "Chores: one two", "done", "T-1"]) == 0
    assert "log/slices/chores-one-two.md" in capsys.readouterr().out
    assert cli.main(["slice-check", "bad"]) == 1
    assert capsys.readouterr().err.startswith("refused:")


def test_decision_chore(tmp_path, monkeypatch, capsys):
    monkeypatch.chdir(tmp_path)
    assert cli.main(["decisions"]) == 0
    assert "no decisions yet" in capsys.readouterr().out
    assert cli.main(["decision", "Chores: one two", "text"]) == 0
    assert "docs/decisions/chores-one-two.md" in capsys.readouterr().out
    assert cli.main(["decisions"]) == 0
    assert "Chores: one two (1)" in capsys.readouterr().out


def test_layout_chore_lists_this_repository(monkeypatch, capsys):
    monkeypatch.chdir(ROOT)
    assert cli.main(["layout"]) == 0
    assert "`src/stb_plus/chores/`" in capsys.readouterr().out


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


def test_pr_chores(offline, capsys):
    answers = pr_answers(5, runs(("a", "success")))
    answers[("PUT", f"repos/{REPO}/pulls/5/merge")] = {}
    answers[("GET", f"repos/{REPO}/pulls/4")] = {"merged_at": "2026-12-17"}
    listing = f"repos/{REPO}/pulls?state=closed&sort=updated&direction=desc&per_page=100&page=1"
    answers[("GET", listing)] = [{"number": 5, "merged_at": "2026-12-18"}]
    api = FakeApi(answers)
    assert cli.main(["pr-status", "5"], api) == 0
    assert "green: notify the reviewer" in capsys.readouterr().out
    assert cli.main(["pr-merge", "5"], api) == 0
    assert cli.main(["merged-since", "4"], api) == 0
    out = capsys.readouterr().out
    assert "1 merged since #4: #5" in out
    assert "14 before the reviewer cycles" in out


def test_pr_open_chore(offline, tmp_path, capsys):
    body = tmp_path / "body.md"
    body.write_text("Summary.\n")
    api = FakeApi({("POST", f"repos/{REPO}/pulls"): {"number": 9}})
    argv = [
        "pr-open",
        "--title",
        "Chores: one two (1/1): all",
        "--body",
        str(body),
        "--done-when",
        "x",
    ]
    argv += ["--after", "8"]
    assert cli.main(argv, api) == 0
    assert capsys.readouterr().out.split("\n")[:3] == [
        "opened #9 (claude/b -> main)",
        "next: message the reviewer thread now: #9 opened, merge after #8",
        "next: subscribe to #9's activity now (red CI wakes you: fix and push, no waiting)",
    ]
    assert api.calls[0][2]["body"].startswith("**Done when:** x")
