"""`python -m stb_plus.chores <chore>`: the repeated chores, one short answer each.

`deliver.sh` calls these. Slices, decisions and pull requests use the repository's own
`scripts/` (root `CLAUDE.md`). Every chore prints a few lines and exits 1 with the
reason when it refuses.
"""

from __future__ import annotations

import argparse
import subprocess
import sys
from collections.abc import Callable, Sequence
from pathlib import Path

from stb_plus.chores.delivery import (
    Delivery,
    deliver_files,
    delivery_folder,
    load_json,
    read_fixture,
    terrain_folder,
)
from stb_plus.chores.names import ChoreError, check_slice_name, slice_slug
from stb_plus.chores.record import latest_record, make_record, write_record

EXIT_OK, EXIT_REFUSED = 0, 1


def chore_slice(args: argparse.Namespace) -> list[str]:
    """`slice-check NAME` prints the slice's slug (the name of its delivery folder)."""
    return [slice_slug(check_slice_name(args.name))]


def chore_fixture(args: argparse.Namespace) -> list[str]:
    """`key=value` lines for a fixture, for `deliver.sh` to read."""
    fixture = read_fixture(Path(args.fixtures), args.fixture)
    return [
        f"document={fixture.document}",
        f"package={fixture.package}",
        f"terrain={fixture.terrain or ''}",
    ]


def chore_terrain(args: argparse.Namespace) -> list[str]:
    """The ingest artefact folder in a folder or zip (unpacked into `scratch`)."""
    return [str(terrain_folder(Path(args.source), Path(args.scratch)))]


def chore_deliver(args: argparse.Namespace) -> list[str]:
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


Chore = Callable[[argparse.Namespace], list[str]]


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
    add("fixture", chore_fixture, "fixtures", "fixture")
    add("terrain", chore_terrain, "source", "scratch")
    deliver = add("deliver-files", chore_deliver, "slice", "fixture")
    for option in ("root", "package", "pictures", "report"):
        deliver.add_argument(f"--{option}", type=Path, required=True)
    deliver.add_argument("--ref", required=True)
    deliver.add_argument("--commit", required=True)
    return top


def main(argv: Sequence[str] | None = None) -> int:
    """Runs one chore; prints its lines, or the refusal on standard error."""
    args = parser().parse_args(argv)
    try:
        lines = args.run(args)
    except (ChoreError, OSError, subprocess.CalledProcessError) as error:
        print(f"refused: {error}", file=sys.stderr)
        return EXIT_REFUSED
    # Write LF only, so shell callers on Windows never see a stray carriage return.
    sys.stdout.reconfigure(newline="\n")  # type: ignore[union-attr]
    print("\n".join(lines))
    return EXIT_OK


__all__ = ["main"]
