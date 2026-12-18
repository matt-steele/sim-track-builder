"""Chores: PR status lines, merging, the reviewer's count and opening PRs."""

import pytest

from chores_fakes import REPO, FakeApi, pr_answers, runs
from stb_plus.chores import ChoreError, NewPr, compose_body, merge, merged_since, next_action
from stb_plus.chores.prs import PrState, open_pr, pr_state, status_line

GREEN = runs(("Gates (Linux)", "success"), ("Optional", "skipped"))


def state(**changes):
    values = {
        "number": 1,
        "state": "open",
        "base": "main",
        "head_sha": "abcdef0",
        "mergeable": "clean",
        "passed": 2,
        "failed": (),
        "running": 0,
    }
    return PrState(**{**values, **changes})


def test_pr_state_reads_checks_on_the_head():
    api = FakeApi(pr_answers(7, runs(("a", "success"), ("b", "failure"), ("c", None))))
    pr = pr_state(api, REPO, 7)
    assert (pr.passed, pr.failed, pr.running, pr.head_sha) == (1, ("b",), 1, "sha7abcdef")
    merged = FakeApi(pr_answers(8, GREEN, merged_at="2026-12-17T10:00:00Z", state="closed"))
    assert pr_state(merged, REPO, 8).state == "merged"


def test_pr_state_judges_only_the_latest_run_per_check():
    old = {"id": 1, "name": "Gates", "status": "completed", "conclusion": "cancelled"}
    new = {"id": 2, "name": "Gates", "status": "completed", "conclusion": "success"}
    for order in ([old, new], [new, old]):
        api = FakeApi(pr_answers(9, {"check_runs": order}))
        pr = pr_state(api, REPO, 9)
        assert (pr.passed, pr.failed, pr.running) == (1, (), 0)
    stale = {"id": 3, "name": "Gates", "status": "completed", "conclusion": "failure"}
    api = FakeApi(pr_answers(9, {"check_runs": [new, stale]}))
    assert pr_state(api, REPO, 9).failed == ("Gates",)


def test_next_action_in_blocking_order():
    assert next_action(state(state="merged")) == "merged"
    assert next_action(state(failed=("x",))) == "fix the red checks (x)"
    assert next_action(state(running=1)) == "wait for checks"
    assert next_action(state(passed=0)) == "wait for checks"
    assert next_action(state(base="claude/x")).startswith("green; stacked on claude/x")
    assert next_action(state(mergeable="dirty", passed=0)).startswith("merge main")
    assert next_action(state()) == "green: notify the reviewer"
    assert status_line(state()).startswith("#1 open base=main head=abcdef0 checks: 2 ok")


def test_merge_pins_the_head_and_uses_a_merge_commit():
    answers = pr_answers(3, GREEN)
    answers[("PUT", f"repos/{REPO}/pulls/3/merge")] = {"merged": True}
    api = FakeApi(answers)
    assert merge(api, REPO, 3) == "#3 merged at sha3abc"
    assert api.calls[-1][2] == {"merge_method": "merge", "sha": "sha3abcdef"}


@pytest.mark.parametrize(
    ("checks", "extra"),
    [
        (runs(("a", "failure")), {}),
        (runs(("a", None)), {}),
        (GREEN, {"base": "claude/x"}),
        (GREEN, {"mergeable_state": "blocked"}),
    ],
)
def test_merge_refuses_red_pending_stacked_and_blocked(checks, extra):
    api = FakeApi(pr_answers(4, checks, **extra))
    with pytest.raises(ChoreError, match="not mergeable"):
        merge(api, REPO, 4)
    assert all(method == "GET" for method, _, _ in api.calls)


def test_merged_since_counts_later_merges():
    listing = f"repos/{REPO}/pulls?state=closed&sort=updated&direction=desc&per_page=100&page=1"
    api = FakeApi(
        {
            ("GET", f"repos/{REPO}/pulls/10"): {"merged_at": "2026-12-17T10:00:00Z"},
            ("GET", listing): [
                {"number": 12, "merged_at": "2026-12-17T12:00:00Z"},
                {"number": 11, "merged_at": "2026-12-17T11:00:00Z"},
                {"number": 10, "merged_at": "2026-12-17T10:00:00Z"},
                {"number": 9, "merged_at": None},
            ],
        }
    )
    assert merged_since(api, REPO, 10) == [11, 12]
    api.answers[("GET", f"repos/{REPO}/pulls/10")] = {"merged_at": None}
    with pytest.raises(ChoreError, match="not merged"):
        merged_since(api, REPO, 10)


def test_merged_since_reads_further_pages():
    base = f"repos/{REPO}/pulls?state=closed&sort=updated&direction=desc&per_page=100"
    full = [{"number": n, "merged_at": "2026-12-18"} for n in range(100)]
    api = FakeApi(
        {
            ("GET", f"repos/{REPO}/pulls/1"): {"merged_at": "2026-12-17"},
            ("GET", f"{base}&page=1"): full,
            ("GET", f"{base}&page=2"): [{"number": 500, "merged_at": "2026-12-18"}],
        }
    )
    assert len(merged_since(api, REPO, 1)) == 101


def test_compose_body_puts_done_when_under_the_attribution():
    body = "<!-- attribution -->\n_Requested by someone_\n\nSummary.\n"
    composed = compose_body(body, "it works", 12)
    assert composed.split("\n")[:5] == [
        "<!-- attribution -->",
        "_Requested by someone_",
        "",
        "**Done when:** it works",
        "",
    ]
    assert composed.endswith("Merge after #12\n")
    assert compose_body(composed, "it works", 12) == composed
    assert compose_body("Plain.", None, None) == "Plain.\n"


def test_open_pr_assigns_and_requests_review_best_effort():
    answers = {
        ("POST", f"repos/{REPO}/pulls"): {"number": 90},
        ("POST", f"repos/{REPO}/issues/90/assignees"): {},
    }
    api = FakeApi(answers)
    pr = NewPr("Chores: x y (1/1): all", "claude/b", "main", "body", "matt")
    number, notes = open_pr(api, REPO, pr)
    assert number == 90
    assert len(notes) == 1
    assert notes[0].startswith("skipped:")
    assert api.calls[0][2]["head"] == "claude/b"
    assert open_pr(FakeApi(answers), REPO, NewPr(pr.title, "b", "main", "x")) == (90, [])
    with pytest.raises(ChoreError):
        open_pr(api, REPO, NewPr("bad title", "b", "main", "x"))
