"""Scripts must survive Windows: LF in the repo, no carriage return in values the shell reads."""

import io
import subprocess
import sys
from pathlib import Path

from stb_plus.chores import cli

ROOT = Path(__file__).resolve().parents[1]


def test_gitattributes_pins_shell_scripts_to_lf():
    rules = (ROOT / ".gitattributes").read_text().splitlines()
    assert "*.sh text eol=lf" in rules
    assert "*.env text eol=lf" in rules


def test_tracked_scripts_hold_no_carriage_return():
    files = subprocess.run(
        ["git", "ls-files", "scripts/*.sh", "scripts/**/*.sh", "scripts/**/*.env"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    ).stdout.split()
    assert files
    assert [f for f in files if b"\r" in (ROOT / f).read_bytes()] == []


def test_deliver_strips_carriage_returns_from_every_python_value():
    lines = (ROOT / "scripts/deliver.sh").read_text().splitlines()
    reads = [n for n in lines if "stb_plus.chores" in n or "json.load" in n]
    captured = [n for n in reads if "$(" in n or "< <(" in n]
    assert captured
    assert all("tr -d '\\r'" in n for n in captured)


def test_main_writes_lf_even_when_stdout_translates(monkeypatch):
    raw = io.BytesIO()
    stream = io.TextIOWrapper(raw, newline="\r\n", write_through=True)
    monkeypatch.setattr(sys, "stdout", stream)
    monkeypatch.setattr(cli, "parser", lambda: _Parser())
    assert cli.main(["x"]) == 0
    assert b"\r" not in raw.getvalue()


class _Parser:
    """Stands in for the argument parser: one chore that returns two lines."""

    def parse_args(self, argv):
        """Returns a namespace whose chore yields two lines."""
        return type("A", (), {"run": staticmethod(lambda a, api: ["a", "b"])})()
