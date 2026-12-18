"""Pull request chores: one status line per PR, opening a PR, merging a green one.

Dev threads open PRs and watch them turn green; the reviewer merges them in stack
order and cycles after a fixed number of merges. Each step here prints one decision-
ready line and refuses the unsafe cases itself (red or pending checks, a stacked
base, a conflict), so no thread has to remember the rules.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from typing import Any

from stb_plus.chores.github import PER_PAGE, Api
from stb_plus.chores.names import ChoreError, check_pr_title

MAIN = "main"
"""The default branch every stack lands on."""
GOOD = frozenset({"success", "skipped", "neutral"})
"""Check conclusions that let a PR merge."""
MERGE_METHOD = "merge"
"""Merge commits only (project rule)."""
CYCLE_MERGES = 15  # Matt's merge cap; the rule (or ~150k tokens first) is in docs/PROCESS.md
"""Merges after which the reviewer hands over (dev bible, cycling)."""
MAX_PAGES = 5
"""Pages of closed PRs read when counting merges."""
HEADER_PREFIXES = ("<!--", "_")
"""Leading body lines (attribution) that stay above the done-when line."""


@dataclass(frozen=True)
class PrState:
    """What a status line and the merge guard need about one PR."""

    number: int
    state: str
    """`open`, `merged` or `closed`."""
    base: str
    head_sha: str
    mergeable: str
    """GitHub's `mergeable_state` (`clean`, `dirty`, `blocked`, `unknown`, ...)."""
    passed: int
    failed: tuple[str, ...]
    """Names of failed checks."""
    running: int


def latest_runs(runs: list[dict[str, Any]]) -> list[dict[str, Any]]:
    """The newest run of each check name, so superseded or cancelled reruns do not count."""
    newest: dict[str, tuple[int, dict[str, Any]]] = {}
    for index, run in enumerate(runs):
        # Newest by run id; without ids, the later entry wins.
        key = run.get("id", index)
        if run["name"] not in newest or key >= newest[run["name"]][0]:
            newest[run["name"]] = (key, run)
    return [run for _, run in newest.values()]


def pr_state(api: Api, repo: str, number: int) -> PrState:
    """Reads the PR and the check runs on its head commit."""
    pull = api.call("GET", f"repos/{repo}/pulls/{number}")
    state = "merged" if pull.get("merged_at") else pull["state"]
    sha = pull["head"]["sha"]
    runs = api.call("GET", f"repos/{repo}/commits/{sha}/check-runs?per_page={PER_PAGE}")
    latest = latest_runs(runs["check_runs"])
    done = [run for run in latest if run["status"] == "completed"]
    failed = tuple(sorted(run["name"] for run in done if run["conclusion"] not in GOOD))
    return PrState(
        number,
        state,
        pull["base"]["ref"],
        sha,
        pull.get("mergeable_state") or "unknown",
        len(done) - len(failed),
        failed,
        len(latest) - len(done),
    )


def next_action(pr: PrState) -> str:
    """What to do next with the PR, in a few words."""
    # Ordered by what blocks first: closed, red, conflicted (CI does not start on a
    # conflicted PR, so it would look pending forever), pending, stacked.
    if pr.state != "open":
        return pr.state
    if pr.failed:
        return f"fix the red checks ({', '.join(pr.failed)})"
    if pr.mergeable == "dirty":
        return "merge main into the branch (conflict)"
    if pr.running or pr.passed == 0:
        return "wait for checks"
    if pr.base != MAIN:
        return f"green; stacked on {pr.base}, merges after the PR below it"
    return "green: notify the reviewer"


def status_line(pr: PrState) -> str:
    """One line: number, state, base, head, checks, mergeability and next action."""
    checks = f"{pr.passed} ok, {len(pr.failed)} failed, {pr.running} running"
    return (
        f"#{pr.number} {pr.state} base={pr.base} head={pr.head_sha[:7]} "
        f"checks: {checks}; {pr.mergeable} -> {next_action(pr)}"
    )


def merge(api: Api, repo: str, number: int) -> str:
    """Merges a green PR on main with a merge commit pinned to its head; refuses otherwise."""
    pr = pr_state(api, repo, number)
    action = next_action(pr)
    if action != "green: notify the reviewer" or pr.mergeable not in {"clean", "unstable"}:
        raise ChoreError(f"#{number} not mergeable: {status_line(pr)}")
    body = {"merge_method": MERGE_METHOD, "sha": pr.head_sha}
    api.call("PUT", f"repos/{repo}/pulls/{number}/merge", body)
    return f"#{number} merged at {pr.head_sha[:7]}"


def merged_since(api: Api, repo: str, number: int) -> list[int]:
    """PRs merged after PR `number` merged (the reviewer's count toward its cycle)."""
    since = api.call("GET", f"repos/{repo}/pulls/{number}").get("merged_at")
    if not since:
        raise ChoreError(f"#{number} is not merged; count from the last handoff PR")
    found: list[int] = []
    for page in range(1, MAX_PAGES + 1):
        path = f"repos/{repo}/pulls?state=closed&sort=updated&direction=desc"
        pulls = api.call("GET", f"{path}&per_page={PER_PAGE}&page={page}")
        found += [p["number"] for p in pulls if (p.get("merged_at") or "") > since]
        if len(pulls) < PER_PAGE:
            break
    return sorted(found)


def compose_body(body: str, done_when: str | None, after: int | None) -> str:
    """The PR body with the done-when line under the attribution and "Merge after #N"."""
    lines = body.strip("\n").split("\n")
    # Step 1: the done-when line goes first after the attribution header lines.
    if done_when and "**Done when:**" not in body:
        top = 0
        while top < len(lines) and lines[top].startswith(HEADER_PREFIXES):
            top += 1
        lines[top:top] = ["", f"**Done when:** {done_when.strip()}", ""]
    # Step 2: the merge order, once.
    if after and f"Merge after #{after}" not in body:
        lines += ["", f"Merge after #{after}"]
    return "\n".join(lines).strip("\n") + "\n"


@dataclass(frozen=True)
class NewPr:
    """A PR to open."""

    title: str
    head: str
    base: str
    body: str
    assignee: str | None = None


def open_pr(api: Api, repo: str, pr: NewPr) -> tuple[int, list[str]]:
    """Opens the PR, then assigns it and asks the assignee for review (best effort).

    Returns the number and any notes from the best-effort steps.
    """
    check_pr_title(pr.title)
    payload: Mapping[str, Any] = {
        "title": pr.title,
        "head": pr.head,
        "base": pr.base,
        "body": pr.body,
    }
    number = int(api.call("POST", f"repos/{repo}/pulls", payload)["number"])
    notes: list[str] = []
    if pr.assignee:
        # why: separate calls, so a refused review request cannot lose the new number.
        for method, path, body in (
            ("POST", f"repos/{repo}/issues/{number}/assignees", {"assignees": [pr.assignee]}),
            (
                "POST",
                f"repos/{repo}/pulls/{number}/requested_reviewers",
                {"reviewers": [pr.assignee]},
            ),
        ):
            try:
                api.call(method, path, body)
            except ChoreError as error:
                notes.append(f"skipped: {error}")
    return number, notes
