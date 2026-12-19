"""Packs a handoff written from every fixture with `stbg-pack` (STBG-9 follow-up, STBG-10).

The Python gates have no Rust build, so the handoff's own tests check it against the JSON
schema only. CI builds `stbg-pack` (which runs `stbg-check`) and runs this script, so the
folder the Blender stage writes is proven to pack, with no findings, by the real checker:

    python scripts/checks/stbg_pack.py path/to/stbg-pack WORK_DIR

It exits 0 when every fixture packs, 1 when one does not (the packer's own report follows).
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from collections.abc import Sequence
from pathlib import Path

from stb_plus.core import load_package, open_source
from stb_plus.stbg import build_handoff, write_handoff

FIXTURES = Path(__file__).resolve().parents[2] / "contract" / "fixtures"
"""Where the fixtures live: a package (`*_ac.zip`) beside its document."""
DOCUMENT_SUFFIX = ".stb-intermediate.json"
"""Name ending of a fixture's editor document, after the track's file stem."""
PACKAGE_SUFFIX = "_ac.zip"
"""Name ending of a fixture's AC package."""
MIN_FIXTURES = 1
"""Fewest fixtures that must pack, so an empty folder cannot pass."""


def fixture_documents(root: Path = FIXTURES) -> list[tuple[Path, Path]]:
    """(package, document) pairs of every fixture that ships its document, in name order."""
    pairs = []
    for package in sorted(root.glob(f"*/*{PACKAGE_SUFFIX}")):
        document = package.with_name(package.name.removesuffix(PACKAGE_SUFFIX) + DOCUMENT_SUFFIX)
        if document.is_file():
            pairs.append((package, document))
    return pairs


def write_fixture_handoff(package: Path, document: Path, out: Path) -> Path:
    """Writes the handoff folder of one fixture under `out` and returns its path.

    The folder is named for the fixture's own folder too, since two fixtures may share a
    track id.
    """
    loaded = load_package(open_source(package))
    data = json.loads(document.read_text("utf-8"))
    handoff = build_handoff(loaded, [(m.file, m.kn5) for m in loaded.models], data)
    report = write_handoff(handoff, f"{package.parent.name}_{loaded.track_id}", out)
    return out / str(report["folder"])


def pack_fixtures(pack: Path, work: Path) -> int:
    """Writes every fixture's handoff under `work` and packs each with `pack`; 1 if any fails."""
    pairs = fixture_documents()
    if len(pairs) < MIN_FIXTURES:
        print("no fixture ships a document to write a handoff from", file=sys.stderr)
        return 1
    failed = 0
    for package, document in pairs:
        folder = write_fixture_handoff(package, document, work / "handoffs")
        target = work / "packed" / folder.name
        result = subprocess.run(
            [str(pack), str(folder), str(target)], capture_output=True, text=True, check=False
        )
        print(f"{'ok  ' if result.returncode == 0 else 'FAIL'} {folder.name}")
        if result.returncode != 0:
            print(result.stdout + result.stderr, file=sys.stderr)
            failed += 1
    return 1 if failed else 0


def main(argv: Sequence[str] | None = None) -> int:
    """Command line: the packer's path and a work folder."""
    parser = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    parser.add_argument("pack", type=Path, help="the stbg-pack binary")
    parser.add_argument("work", type=Path, help="an empty folder to write handoffs and packages in")
    args = parser.parse_args(argv)
    return pack_fixtures(args.pack, args.work)


if __name__ == "__main__":
    sys.exit(main())
