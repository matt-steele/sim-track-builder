"""Repeated chores as code: slice notes, decisions, deliveries and pull requests.

Threads repeat the same mechanical steps after every slice (start a note, log a
decision, open a PR, watch it go green, merge it, deliver a fixture build). Each is
done here once, tested, with short output, so a thread runs one command instead of
spending turns on it. No Blender dependency; GitHub is reached only through `Api`.

Public entry point of the `chores` category; `python -m stb_plus.chores --help`.
"""

from stb_plus.chores.cli import main
from stb_plus.chores.delivery import (
    Delivery,
    Fixture,
    deliver_files,
    read_fixture,
    terrain_folder,
    zip_package,
)
from stb_plus.chores.github import Api, GhApi, repo_from_url
from stb_plus.chores.names import (
    ChoreError,
    check_pr_title,
    check_slice_name,
    delivered_name,
    slice_slug,
)
from stb_plus.chores.notes import add_decision, decisions_index, new_slice_note
from stb_plus.chores.prs import NewPr, PrState, compose_body, merge, merged_since, next_action
from stb_plus.chores.record import changes, make_record, summary, write_record

__all__ = [
    "Api",
    "ChoreError",
    "Delivery",
    "Fixture",
    "GhApi",
    "NewPr",
    "PrState",
    "add_decision",
    "changes",
    "check_pr_title",
    "check_slice_name",
    "compose_body",
    "decisions_index",
    "deliver_files",
    "delivered_name",
    "main",
    "make_record",
    "merge",
    "merged_since",
    "new_slice_note",
    "next_action",
    "read_fixture",
    "repo_from_url",
    "slice_slug",
    "summary",
    "terrain_folder",
    "write_record",
    "zip_package",
]
