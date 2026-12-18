"""Licence check (NFR-5): every style pack is CC0 or similar, licensed and fully listed.

Runs `stb_plus.core.pack_problems` on each folder under the packs root: an allowed
licence id, the licence file present, every shipped file listed in `pack.json` with
a matching sha256, and every texture's source named.

    python scripts/checks/licences.py [PACKS_ROOT]

With no argument it checks `assets/packs` and, if present, `assets/library/packs`.
"""

from __future__ import annotations

import sys
from collections.abc import Sequence
from pathlib import Path

from stb_plus.core import pack_problems

DEFAULT_ROOT = Path("assets/packs")
"""Where the repository keeps its style packs."""
LIBRARY_ROOT = Path("assets/library/packs")
"""Where the asset library keeps its packs; checked too when it exists (no argument given)."""


def problems(root: Path) -> list[str]:
    """Problems of every pack under `root`; one problem if `root` holds no pack."""
    packs = sorted(path for path in root.iterdir() if path.is_dir()) if root.is_dir() else []
    if not packs:
        return [f"no style packs under {root}"]
    return [problem for pack in packs for problem in pack_problems(pack)]


def main(argv: Sequence[str]) -> int:
    """Prints each problem; returns 1 if there are any."""
    # Step 1: the named root, or the repository's packs plus the library's if it has any.
    roots = [Path(argv[0])] if argv else [DEFAULT_ROOT]
    if not argv and LIBRARY_ROOT.is_dir():
        roots.append(LIBRARY_ROOT)
    found = [problem for root in roots for problem in problems(root)]
    for problem in found:
        print(f"licence: {problem}")
    print(f"licence check: {len(found)} problems")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
