"""The one door to GitHub: REST calls through the `gh` command line tool.

Every chore that reads or changes a pull request goes through an `Api`, so tests swap
in a fake that serves fixtures and nothing reaches the network (dev bible, "Scripted
chores"). Only REST is used: `gh api` with a JSON body on standard input.
"""

from __future__ import annotations

import json
import subprocess
from collections.abc import Callable, Mapping
from typing import Any, Protocol

from stb_plus.chores.names import ChoreError

GH = "gh"
"""The GitHub command line tool."""
PER_PAGE = 100
"""Items per page for list calls."""

Runner = Callable[[list[str], str], tuple[int, str]]
"""Runs a command with standard input; returns its exit code and output."""


class Api(Protocol):
    """GitHub's REST API, one call at a time."""

    def call(self, method: str, path: str, body: Mapping[str, Any] | None = None) -> Any:
        """The decoded JSON answer of `method path` (relative to the API root)."""
        ...


def run_command(command: list[str], stdin: str) -> tuple[int, str]:
    """Runs `command` with `stdin`; exit code and combined output."""
    done = subprocess.run(command, input=stdin, capture_output=True, text=True, check=False)
    return done.returncode, done.stdout + done.stderr


class GhApi:
    """`Api` through `gh api`; `runner` is replaceable for tests."""

    def __init__(self, runner: Runner = run_command) -> None:
        """Keeps the command runner."""
        self.runner = runner

    def call(self, method: str, path: str, body: Mapping[str, Any] | None = None) -> Any:
        """Runs `gh api -X method path`, the body as JSON input; ChoreError on failure."""
        command = [GH, "api", "-X", method, path]
        if body is not None:
            command += ["--input", "-"]
        code, output = self.runner(command, json.dumps(body) if body is not None else "")
        if code != 0:
            raise ChoreError(f"gh api {method} {path} failed: {output.strip()[:300]}")
        return json.loads(output) if output.strip() else None


def repo_from_url(url: str) -> str:
    """`owner/name` from a GitHub remote URL (https, ssh or a proxy path ending in it)."""
    tail = url.strip().removesuffix(".git").replace(":", "/").rstrip("/")
    parts = tail.split("/")
    if len(parts) < 2 or not all(parts[-2:]):
        raise ChoreError(f"cannot read owner/name from remote {url!r}")
    return f"{parts[-2]}/{parts[-1]}"
