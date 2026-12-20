"""Writing the handoff beside the kn5 package, from the same finished models."""

from __future__ import annotations

from pathlib import Path
from typing import Any

from stb_plus.stbg.handoff import Handoff

FOLDER_SUFFIX = ".stbg-handoff"
"""A handoff folder is `<track id>` plus this."""


def write_handoff(handoff: Handoff, track_id: str, out_root: Path) -> dict[str, Any]:
    """Writes `out_root/<track id>.stbg-handoff/` and returns its report entry.

    An earlier handoff folder of the same name is replaced. Raises FileExistsError for
    any other thing at that path.
    """
    folder = out_root / f"{track_id}{FOLDER_SUFFIX}"
    handoff.write(folder, replace=True)
    return {
        "folder": folder.name,
        "meshes": len(handoff.document["meshes"]),
        "materials": len(handoff.document["materials"]),
        "textures": sum(1 for path in handoff.files if path.startswith("textures/")),
        "budget": handoff.report,
    }
