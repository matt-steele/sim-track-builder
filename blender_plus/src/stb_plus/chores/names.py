"""Names shared by every chore: slice names, their slugs and delivered file names.

A slice is named `<Feature>: <outcome>` (dev bible, "Scripted chores"); its slug names
its note in `log/slices/` and its folder of delivered files. Delivered files carry the
track id, what they are and the commit they were built from, so two deliveries never
overwrite each other.
"""

from __future__ import annotations

import re

SLICE_NAME = re.compile(r"^[A-Z][^:]{1,60}: \S.{2,}$")
"""A feature (capitalised, no colon) then `: ` and the outcome."""
PR_TITLE = re.compile(r"^(?P<slice>.+) \((?P<n>\d+)/(?P<m>\d+)\): \S.*$")
"""`<slice name> (N/M): <what>`."""
SLUG_DROP = re.compile(r"[^a-z0-9]+")
"""Runs of characters a slug replaces with one hyphen."""
MAX_SLUG = 80
"""Longest slug kept; longer ones are cut at a hyphen."""
SHORT_SHA = 7
"""Characters of a commit id kept in file names."""


class ChoreError(Exception):
    """A chore refused its input or a step it depends on failed; the message says why."""


def check_slice_name(name: str) -> str:
    """`name` stripped, or ChoreError when it is not `<Feature>: <outcome>`."""
    name = name.strip()
    if not SLICE_NAME.match(name):
        raise ChoreError(f"slice name {name!r} is not '<Feature>: <outcome>'")
    return name


def slice_slug(name: str) -> str:
    """Lower-case, hyphenated slug of a slice name, at most MAX_SLUG characters."""
    # Step 1: apostrophes join words ("editor's" -> "editors"), the rest separate them.
    slug = SLUG_DROP.sub("-", name.lower().replace("'", "")).strip("-")
    # Step 2: cut long slugs at a word boundary so the name stays readable.
    if len(slug) > MAX_SLUG:
        slug = slug[:MAX_SLUG].rsplit("-", 1)[0]
    return slug


def check_pr_title(title: str) -> tuple[str, int, int]:
    """Slice name, N and M of a `<slice> (N/M): <what>` title; ChoreError otherwise."""
    match = PR_TITLE.match(title.strip())
    if not match:
        raise ChoreError(f"PR title {title!r} is not '<Feature>: <outcome> (N/M): <what>'")
    n, m = int(match["n"]), int(match["m"])
    if not 1 <= n <= m:
        raise ChoreError(f"PR title {title!r}: N must be between 1 and M")
    return check_slice_name(match["slice"]), n, m


def delivered_name(track_id: str, what: str, ref: str, commit: str) -> str:
    """`<track>_<what>_<ref>_<sha7>` plus the suffix in `what` (e.g. `ac.zip`)."""
    stem, dot, suffix = what.partition(".")
    return f"{track_id}_{stem}_{slice_slug(ref)}_{commit[:SHORT_SHA]}{dot}{suffix}"
