"""Reference check (FR-25, NFR-5): reference imagery is sourced, licensed and listed.

Runs `stb_plus.library.reference_problems` on a reference folder, or lists what to draw
from for a topic:

    python scripts/checks/reference.py                      # the repository's folder
    python scripts/checks/reference.py --private DIR        # a private drop folder
    python scripts/checks/reference.py --list terrain arid  # images and links on a topic

`--private` also allows images marked `private` (any licence, never committed) and
lifts the size cap; unlisted files there are the images still to catalogue.
"""

from __future__ import annotations

import argparse
import sys
from collections.abc import Sequence
from pathlib import Path

from stb_plus.library import REFERENCE_DIR, load_reference, reference_problems


def listing(root: Path, topic: str, region: str | None) -> list[str]:
    """One line per image (its path) and link (its URL) on `topic` for `region`."""
    reference = load_reference(root)
    images, links = reference.matching(topic, region)
    lines = [f"image  {root / image.file}  {image.look_for}" for image in images]
    lines += [f"link   {link.url}  {link.look_for}" for link in links]
    return lines


def main(argv: Sequence[str]) -> int:
    """Prints each problem (or the listing); returns 1 if there are problems."""
    # Step 1: arguments.
    parser = argparse.ArgumentParser(description="Check or list reference imagery.")
    parser.add_argument("root", nargs="?", type=Path, default=REFERENCE_DIR)
    parser.add_argument("--private", action="store_true", help="a private drop folder")
    parser.add_argument("--list", nargs="+", metavar=("TOPIC", "REGION"), help="list a topic")
    args = parser.parse_args(argv)
    # Step 2: list a topic, or check the folder.
    if args.list:
        for line in listing(args.root, args.list[0], (args.list[1:] or [None])[0]):
            print(line)
        return 0
    found = reference_problems(args.root, private=args.private)
    for problem in found:
        print(f"reference: {problem}")
    print(f"reference check: {len(found)} problems")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
