"""The delivery record: what was built, from which commit, and the numbers that matter.

Each delivery folder gets `delivery-<fixture>.json` (for tools and the next delivery's
comparison) and `delivery-<fixture>.md` (to read or attach). The numbers come from the build
report (`<out>.report.json`); a thread reads these instead of the whole report.
"""

from __future__ import annotations

import hashlib
import json
from collections.abc import Mapping
from pathlib import Path
from typing import Any

RECORD_STEM = "delivery-"
"""Records are `delivery-<fixture>.json` and `.md`: one pair per fixture per folder."""
HASH_CHUNK = 1 << 20
"""Bytes read at a time when hashing a delivered file."""
MB = 1_000_000
"""Bytes in the megabytes the record prints."""


def sha256(path: Path) -> str:
    """Hex SHA-256 of the file at `path`."""
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        while chunk := handle.read(HASH_CHUNK):
            digest.update(chunk)
    return digest.hexdigest()


def summary(report: Mapping[str, Any]) -> dict[str, Any]:
    """The flat numbers of a build report: pass, time, conform, budget, sizes, counts."""
    export = report.get("export", {})
    budget = export.get("budget", {})
    numbers: dict[str, Any] = {
        "passed": report.get("passed"),
        "buildSeconds": report.get("seconds"),
        "conformAfterMaxM": report.get("conform", {}).get("after_max_m"),
        "kn5Bytes": sum(budget.get("kn5Bytes", {}).values()),
    }
    # Each budget row as `<row>` used; the budget itself is in the report.
    for row, values in sorted(budget.get("rows", {}).items()):
        numbers[row] = values.get("used")
    for group in ("scatter", "props"):
        numbers[group] = sum(export.get(group, {}).values())
    numbers["problems"] = list(report.get("problems", [])) + list(export.get("problems", []))
    return numbers


def changes(now: Mapping[str, Any], before: Mapping[str, Any]) -> list[str]:
    """`name: before -> now` for every number that differs from the earlier summary."""
    lines = []
    for name, value in now.items():
        old = before.get(name)
        numeric = isinstance(value, int | float) and isinstance(old, int | float)
        if numeric and value != old and name != "buildSeconds":
            lines.append(f"{name}: {old} -> {value}")
    return lines


def make_record(
    header: Mapping[str, str], files: list[Path], report: Mapping[str, Any]
) -> dict[str, Any]:
    """The record: `header` (slice, fixture, ref, commit), files with sizes and hashes, summary."""
    listed = [{"name": p.name, "bytes": p.stat().st_size, "sha256": sha256(p)} for p in files]
    return {**header, "files": listed, "summary": summary(report)}


def write_record(
    folder: Path, record: Mapping[str, Any], baseline: Mapping[str, Any] | None
) -> list[str]:
    """Writes `delivery-<fixture>.json` and `.md` into `folder`; returns the Markdown lines.

    `baseline` is an earlier record (the previous delivery); its numbers that changed
    are listed so a report can say what moved.
    """
    # Step 1: the comparison, when there is something to compare with.
    moved = changes(record["summary"], baseline["summary"]) if baseline else []
    full = {**record, "changedSince": baseline and baseline.get("commit"), "changes": moved}
    stem = folder / f"{RECORD_STEM}{record['fixture']}"
    stem.with_suffix(".json").write_text(json.dumps(full, indent=2) + "\n", encoding="utf-8")
    # Step 2: the readable version, short enough to paste into a report.
    numbers = record["summary"]
    lines = [
        f"# {record['slice']}",
        "",
        f"Built `{record['fixture']}` from `{record['ref']}` at `{record['commit'][:7]}`.",
        f"Build passed: {numbers['passed']}, {numbers['buildSeconds']} s; "
        f"kn5 {numbers['kn5Bytes'] / MB:.1f} MB.",
        "",
        "| File | MB |",
        "| --- | --- |",
        *(f"| {entry['name']} | {entry['bytes'] / MB:.1f} |" for entry in record["files"]),
    ]
    if moved:
        lines += ["", f"Changed since `{str(baseline and baseline.get('commit'))[:7]}`:", ""]
        lines += [f"- {line}" for line in moved]
    if numbers["problems"]:
        lines += ["", "Problems:", "", *(f"- {problem}" for problem in numbers["problems"])]
    stem.with_suffix(".md").write_text("\n".join(lines) + "\n", encoding="utf-8")
    return lines


def latest_record(root: Path, fixture: str, skip: Path) -> dict[str, Any] | None:
    """Newest `delivery-<fixture>.json` under `root`, outside folder `skip`."""
    found = [path for path in root.glob(f"*/{RECORD_STEM}{fixture}.json") if path.parent != skip]
    if not found:
        return None
    newest = max(found, key=lambda path: path.stat().st_mtime)
    record: dict[str, Any] = json.loads(newest.read_text(encoding="utf-8"))
    return record
