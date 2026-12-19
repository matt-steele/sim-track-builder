"""A build's progress as a text file the editor reads while Blender runs (TP-143).

The editor starts Blender as a background process and cannot read its output without
blocking, so the build appends one line per event to a file the editor polls. Each line
is `<KIND> <text>`; the last line says how the build ended (`DONE` or `FAILED`), so a
process that stops without one is known to have crashed.
"""

from __future__ import annotations

import time
from pathlib import Path
from typing import TypeVar

from stb_plus.panel.steps import StepRunner

S = TypeVar("S")
"""The state a runner's steps share."""

STEP = "STEP"
"""Line kind: a step is about to run; the text is `<number>/<total> <label>`."""
DONE = "DONE"
"""Line kind: the build passed its checks; the text is the report's file name."""
FAILED = "FAILED"
"""Line kind: the build stopped; the text is why (one line)."""


class ProgressFile:
    """Appends progress lines to a file, creating it empty on construction."""

    def __init__(self, path: Path) -> None:
        """Starts a fresh file at `path`, replacing one from an earlier run."""
        self.path = path
        self.ended = False
        """Whether a `DONE` or `FAILED` line has been written."""
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("", encoding="utf-8")

    def step(self, number: int, total: int, label: str) -> None:
        """Says that step `number` of `total` (counted from 1) is starting."""
        self._write(STEP, f"{number}/{total} {label}")

    def done(self, report: str) -> None:
        """Says the build passed; `report` names the report file."""
        self._write(DONE, report)
        self.ended = True

    def failed(self, reason: str) -> None:
        """Says the build stopped because of `reason` (newlines are folded to spaces)."""
        self._write(FAILED, " ".join(reason.split()))
        self.ended = True

    def _write(self, kind: str, text: str) -> None:
        """Appends one line and closes the file, so the reader sees it at once."""
        with self.path.open("a", encoding="utf-8") as handle:
            handle.write(f"{kind} {text}\n")


def run_with_progress(runner: StepRunner[S], progress: ProgressFile | None) -> S:
    """Runs every step of `runner`, telling `progress` before each; returns its state.

    A failing step is written as `FAILED` and its exception raised, as `run_all` does.
    """
    # Step 1: announce each step that is about to run, then run it.
    total = len(runner.steps)
    while not runner.finished:
        upcoming = runner.upcoming
        if upcoming is not None and progress is not None:
            number = runner.steps.index(upcoming) + 1
            progress.step(number, total, upcoming.label)
        started = time.monotonic()
        if upcoming is not None:
            print(f"[{runner.steps.index(upcoming) + 1}/{total}] {upcoming.label} ...", flush=True)
        runner.advance()
        if upcoming is not None:
            print(f"    took {time.monotonic() - started:.1f} s", flush=True)
    # Step 2: a failed step is reported, then raised for the caller's exit code.
    failure = runner.failure()
    if failure is not None and progress is not None:
        progress.failed(failure)
    if runner.error is not None:
        raise runner.error
    return runner.state
