"""Repeated chores as code: the delivery of fixture builds.

Threads repeat the same mechanical steps after every slice (deliver a fixture build). It is
done here once, tested, with short output. No Blender dependency. Slice notes, decisions
and pull requests are the repository's own scripts (`scripts/slice.sh`, `scripts/open-pr.sh`).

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
from stb_plus.chores.names import (
    ChoreError,
    check_slice_name,
    delivered_name,
    slice_slug,
)
from stb_plus.chores.record import changes, make_record, summary, write_record

__all__ = [
    "ChoreError",
    "Delivery",
    "Fixture",
    "changes",
    "check_slice_name",
    "deliver_files",
    "delivered_name",
    "main",
    "make_record",
    "read_fixture",
    "slice_slug",
    "summary",
    "terrain_folder",
    "write_record",
    "zip_package",
]
