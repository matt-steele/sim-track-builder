"""`python -m stb_plus.chores <chore>`: the repeated chores, one short answer each.

The shell scripts in `scripts/` (`slice.sh`, `pr.sh`, `deliver.sh`) call these; every
chore prints a few lines and exits 1 with the reason when it refuses.
"""

from __future__ import annotations

import argparse
import subprocess
import sys
from collections.abc import Callable, Sequence
from datetime import date
from pathlib import Path

from stb_plus.chores.delivery import (
    Delivery,
    deliver_files,
    delivery_folder,
    load_json,
    read_fixture,
    terrain_folder,
)
from stb_plus.chores.github import Api, GhApi, repo_from_url
from stb_plus.chores.layout import layout_table
from stb_plus.chores.names import ChoreError, check_slice_name, slice_slug
from stb_plus.chores.notes import add_decision, decisions_index, new_slice_note
from stb_plus.chores.prs import (
    CYCLE_MERGES,
    NewPr,
    compose_body,
    merge,
    merged_since,
    open_pr,
    pr_state,
    status_line,
)
from stb_plus.chores.record import latest_record, make_record, write_record

EXIT_OK, EXIT_REFUSED = 0, 1


def origin_repo() -> str:
    """`owner/name` of this checkout's `origin` remote."""
    url = subprocess.run(
        ["git", "remote", "get-url", "origin"], capture_output=True, text=True, check=True
    ).stdout
    return repo_from_url(url)


def chore_slice(args: argparse.Namespace, _api: Api) -> list[str]:
    """`slice-check NAME` prints the slug; `slice-new` also creates the note."""
    if args.chore == "slice-check":
        return [slice_slug(check_slice_name(args.name))]
    path = new_slice_note(Path.cwd(), args.name, args.done_when, args.tickets)
    return [f"created {path.relative_to(Path.cwd()).as_posix()}"]


def chore_decision(args: argparse.Namespace, _api: Api) -> list[str]:
    """Appends a decision to the slice's own file in docs/decisions/."""
    path = add_decision(Path.cwd(), args.name, args.text, date.today())
    return [f"added to {path.relative_to(Path.cwd()).as_posix()}"]


def chore_decisions(_args: argparse.Namespace, _api: Api) -> list[str]:
    """Lists the decision files, one line each."""
    return decisions_index(Path.cwd()) or ["(no decisions yet)"]


def chore_layout(_args: argparse.Namespace, _api: Api) -> list[str]:
    """The source layout table, from each category's docstring."""
    return layout_table(Path.cwd())


def chore_fixture(args: argparse.Namespace, _api: Api) -> list[str]:
    """`key=value` lines for a fixture, for `deliver.sh` to read."""
    fixture = read_fixture(Path(args.fixtures), args.fixture)
    return [
        f"document={fixture.document}",
        f"package={fixture.package}",
        f"terrain={fixture.terrain or ''}",
    ]


def chore_terrain(args: argparse.Namespace, _api: Api) -> list[str]:
    """The ingest artefact folder in a folder or zip (unpacked into `scratch`)."""
    return [str(terrain_folder(Path(args.source), Path(args.scratch)))]


def chore_deliver(args: argparse.Namespace, _api: Api) -> list[str]:
    """Zips and copies a built fixture into the slice's folder and writes its record."""
    # Step 1: the delivered files, named after the track, view, ref and commit.
    delivery = Delivery(check_slice_name(args.slice), args.root, args.ref, args.commit)
    files = deliver_files(delivery, args.package, args.pictures, args.report)
    # Step 2: the record, compared with the last delivery of the same fixture.
    folder = delivery_folder(delivery)
    header = {
        "slice": delivery.slice_name,
        "fixture": args.fixture,
        "ref": args.ref,
        "commit": args.commit,
    }
    record = make_record(header, files, load_json(args.report))
    lines = write_record(folder, record, latest_record(args.root, args.fixture, folder))
    return [f"delivered to {folder}", *lines[2:4], *(f"  {path.name}" for path in files)]


def chore_pr(args: argparse.Namespace, api: Api) -> list[str]:
    """`pr-status`, `pr-merge` and `merged-since` on the origin repository."""
    repo = origin_repo()
    if args.chore == "pr-status":
        return [status_line(pr_state(api, repo, number)) for number in args.prs]
    if args.chore == "pr-merge":
        return [merge(api, repo, args.pr)]
    merged = merged_since(api, repo, args.pr)
    left = CYCLE_MERGES - len(merged)
    listed = " ".join(f"#{n}" for n in merged) or "none"
    return [
        f"{len(merged)} merged since #{args.pr}: {listed}",
        f"{max(left, 0)} before the reviewer cycles",
    ]


def chore_open(args: argparse.Namespace, api: Api) -> list[str]:
    """Opens a PR from the current branch with the done-when line and merge order."""
    head = subprocess.run(
        ["git", "branch", "--show-current"], capture_output=True, text=True, check=True
    ).stdout.strip()
    body = compose_body(args.body.read_text(encoding="utf-8"), args.done_when, args.after)
    pr = NewPr(args.title, head, args.base, body, args.assignee)
    number, notes = open_pr(api, origin_repo(), pr)
    order = f", merge after #{args.after}" if args.after else ""
    return [
        f"opened #{number} ({head} -> {args.base})",
        *notes,
        f"next: message the reviewer thread now: #{number} opened{order}",
        f"next: subscribe to #{number}'s activity now (red CI wakes you: fix and push, no waiting)",
    ]


Chore = Callable[[argparse.Namespace, Api], list[str]]


def parser() -> argparse.ArgumentParser:
    """The command line: one sub-command per chore."""
    top = argparse.ArgumentParser(prog="python -m stb_plus.chores")
    sub = top.add_subparsers(dest="chore", required=True)

    def add(name: str, chore: Chore, *arguments: str) -> argparse.ArgumentParser:
        """A sub-command running `chore`, with plain string positionals."""
        command = sub.add_parser(name)
        command.set_defaults(run=chore)
        for argument in arguments:
            command.add_argument(argument)
        return command

    add("slice-check", chore_slice, "name")
    add("slice-new", chore_slice, "name", "done_when", "tickets")
    add("decision", chore_decision, "name", "text")
    add("decisions", chore_decisions)
    add("layout", chore_layout)
    add("fixture", chore_fixture, "fixtures", "fixture")
    add("terrain", chore_terrain, "source", "scratch")
    deliver = add("deliver-files", chore_deliver, "slice", "fixture")
    for option in ("root", "package", "pictures", "report"):
        deliver.add_argument(f"--{option}", type=Path, required=True)
    deliver.add_argument("--ref", required=True)
    deliver.add_argument("--commit", required=True)
    add("pr-status", chore_pr).add_argument("prs", type=int, nargs="+")
    add("pr-merge", chore_pr).add_argument("pr", type=int)
    add("merged-since", chore_pr).add_argument("pr", type=int)
    opener = add("pr-open", chore_open)
    opener.add_argument("--title", required=True)
    opener.add_argument("--body", type=Path, required=True)
    opener.add_argument("--base", default="main")
    opener.add_argument("--done-when")
    opener.add_argument("--after", type=int)
    opener.add_argument("--assignee")
    return top


def main(argv: Sequence[str] | None = None, api: Api | None = None) -> int:
    """Runs one chore; prints its lines, or the refusal on standard error."""
    args = parser().parse_args(argv)
    try:
        lines = args.run(args, api or GhApi())
    except (ChoreError, OSError, subprocess.CalledProcessError) as error:
        print(f"refused: {error}", file=sys.stderr)
        return EXIT_REFUSED
    # Write LF only, so shell callers on Windows never see a stray carriage return.
    sys.stdout.reconfigure(newline="\n")  # type: ignore[union-attr]
    print("\n".join(lines))
    return EXIT_OK


__all__ = ["main"]
