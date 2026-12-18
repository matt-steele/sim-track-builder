"""Offline GitHub for the chores tests: canned answers by method and path."""

from __future__ import annotations

from collections.abc import Mapping
from typing import Any

from stb_plus.chores import ChoreError

REPO = "owner/repo"


class FakeApi:
    """`Api` serving `answers[(method, path)]`; records every call with its body."""

    def __init__(self, answers: Mapping[tuple[str, str], Any]) -> None:
        self.answers = dict(answers)
        self.calls: list[tuple[str, str, Any]] = []

    def call(self, method: str, path: str, body: Mapping[str, Any] | None = None) -> Any:
        self.calls.append((method, path, body))
        if (method, path) not in self.answers:
            raise ChoreError(f"no answer for {method} {path}")
        return self.answers[(method, path)]


def pull(number: int, *, base: str = "main", state: str = "open", **extra: Any) -> dict[str, Any]:
    """A pulls/N answer with head sha `sha<number>`."""
    return {
        "number": number,
        "state": state,
        "base": {"ref": base},
        "head": {"sha": f"sha{number}abcdef"},
        "mergeable_state": "clean",
        **extra,
    }


def runs(*results: tuple[str, str | None]) -> dict[str, Any]:
    """A check-runs answer from (name, conclusion) pairs; None means still running."""
    return {
        "check_runs": [
            {"name": name, "status": "completed" if end else "in_progress", "conclusion": end}
            for name, end in results
        ]
    }


def pr_answers(number: int, checks: dict[str, Any], **extra: Any) -> dict[tuple[str, str], Any]:
    """Answers for one PR and the check runs on its head."""
    data = pull(number, **extra)
    return {
        ("GET", f"repos/{REPO}/pulls/{number}"): data,
        ("GET", f"repos/{REPO}/commits/{data['head']['sha']}/check-runs?per_page=100"): checks,
    }
