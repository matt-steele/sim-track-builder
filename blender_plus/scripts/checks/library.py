"""Library check (FR-25, FR-13): every catalogue material is a valid stock-AC1 recipe.

Runs `stb_plus.library.catalogue_problems` on the library folder: known stock shader,
exactly its samplers and settings, every pack role present, flat colours in range.
Then `stb_plus.bake.library_problems` on the `.blend` library's record (NFR-24): its
hash, version and every slots group's contract. The packs' licences are checked by
`licences.py`; the `.blend` itself is opened by `tests/blender/test_slots_library.py`.

    python scripts/checks/library.py [LIBRARY_ROOT]
"""

from __future__ import annotations

import sys
from collections.abc import Sequence
from pathlib import Path

from stb_plus.bake import BLEND_DIR, library_problems
from stb_plus.library import LIBRARY_DIR, catalogue_problems


def main(argv: Sequence[str]) -> int:
    """Prints each problem; returns 1 if there are any."""
    root = Path(argv[0]) if argv else LIBRARY_DIR
    found = catalogue_problems(root)
    found += library_problems(root / BLEND_DIR.name)
    for problem in found:
        print(f"library: {problem}")
    print(f"library check: {len(found)} problems")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
