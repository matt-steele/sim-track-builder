"""Chores: the gh wrapper and remote parsing."""

import json

import pytest

from stb_plus.chores import ChoreError, GhApi, repo_from_url
from stb_plus.chores.github import run_command


def test_calls_pass_the_body_as_json_input():
    seen = []

    def runner(command, stdin):
        seen.append((command, stdin))
        return 0, '{"number": 5}'

    assert GhApi(runner).call("POST", "repos/o/r/pulls", {"a": 1}) == {"number": 5}
    assert seen == [(["gh", "api", "-X", "POST", "repos/o/r/pulls", "--input", "-"], '{"a": 1}')]


def test_empty_answers_and_failures():
    assert GhApi(lambda command, stdin: (0, "  ")).call("PUT", "x") is None
    with pytest.raises(ChoreError, match="failed: HTTP 422"):
        GhApi(lambda command, stdin: (1, "HTTP 422")).call("GET", "x")


def test_run_command_returns_code_and_output():
    code, output = run_command(["python", "-c", "import sys; print(sys.stdin.read())"], "hi")
    assert (code, output.strip()) == (0, "hi")
    assert json.loads("[]") == []


def test_repo_names_from_remotes():
    assert repo_from_url("https://github.com/o/r.git\n") == "o/r"
    assert repo_from_url("git@github.com:o/r.git") == "o/r"
    assert repo_from_url("http://proxy@127.0.0.1:1/git/o/r") == "o/r"
    with pytest.raises(ChoreError):
        repo_from_url("r")
