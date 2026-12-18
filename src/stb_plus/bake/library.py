"""The versioned .blend library of slots node groups and template materials (NFR-24).

The slots groups (`stb_plus.bake.slots`) and one template material per stock shader
live in a `.blend` in the repository's binaries area, not built at run time. Beside
it, `library.json` records the library's version, the Blender that wrote it, the
file's sha256, each group's inputs and outputs (its contract, NFR-22) and each template's shader.
`library_problems` checks the record against the file and the code's contracts, so a
group edited by hand or a contract changed in code without a rebuilt file fails CI.
"""

from __future__ import annotations

import hashlib
import json
from dataclasses import asdict, dataclass
from pathlib import Path
from typing import Any

from stb_plus.bake.slots import (
    STOCK_SLOTS,
    GroupInput,
    contract_problems,
    group_contract,
    group_name,
    group_outputs,
    output_problems,
)

BLEND_DIR = Path(__file__).resolve().parents[3] / "assets" / "library" / "blend"
"""The binaries area's folder for `.blend` libraries."""
BLEND_FILE = "stb_bake_slots.blend"
"""The slots library's file name inside `BLEND_DIR`."""
LIBRARY_MANIFEST = "library.json"
"""The record beside the file: version, Blender, sha256, contracts and templates."""
LIBRARY_VERSION = 1
"""The library's version: raise it when a group's graph or contract changes."""
TEMPLATE_PREFIX = "stb_template_"
"""What every template material's name starts with, before its shader's name."""


@dataclass(frozen=True)
class BlendLibrary:
    """What `library.json` records about the `.blend` beside it.

    Attributes:
        path: the `.blend` file.
        version: the library's version (`LIBRARY_VERSION` when current).
        blender: the Blender version that wrote the file.
        sha256: the file's hash when it was written.
        groups: each slots group's inputs, by group name.
        outputs: each slots group's outputs, by group name.
        templates: each template material's stock shader, by material name.

    """

    path: Path
    version: int
    blender: str
    sha256: str
    groups: dict[str, tuple[GroupInput, ...]]
    outputs: dict[str, tuple[str, ...]]
    templates: dict[str, str]


def template_name(shader: str) -> str:
    """Name of the template material of `shader`: its slots group wired to the output."""
    return TEMPLATE_PREFIX + shader


def file_sha256(path: Path) -> str:
    """The sha256 of the file at `path`, hex."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def library_record(blend: Path, blender: str) -> dict[str, Any]:
    """The `library.json` content for the freshly written `blend`, built by `blender`.

    Groups and templates are listed for every stock shader with a bake plan.
    """
    shaders = sorted(STOCK_SLOTS)
    return {
        "version": LIBRARY_VERSION,
        "file": blend.name,
        "blender": blender,
        "sha256": file_sha256(blend),
        "groups": {
            group_name(shader): [asdict(item) for item in group_contract(shader)]
            for shader in shaders
        },
        "outputs": {group_name(shader): list(group_outputs(shader)) for shader in shaders},
        "templates": {template_name(shader): shader for shader in shaders},
    }


def load_library(root: Path = BLEND_DIR) -> BlendLibrary:
    """Reads `root`'s `library.json`. Raises OSError or ValueError if it is unreadable."""
    data = json.loads((root / LIBRARY_MANIFEST).read_text(encoding="utf-8"))
    groups = {
        name: tuple(_group_input(item) for item in inputs)
        for name, inputs in data["groups"].items()
    }
    return BlendLibrary(
        root / data["file"],
        int(data["version"]),
        str(data["blender"]),
        str(data["sha256"]),
        groups,
        {str(name): tuple(map(str, found)) for name, found in data["outputs"].items()},
        {str(name): str(shader) for name, shader in data["templates"].items()},
    )


def _group_input(item: dict[str, Any]) -> GroupInput:
    """One recorded group input, as the contract's type."""
    default = tuple(float(value) for value in item["default"])
    return GroupInput(item["name"], item["kind"], item["low"], item["high"], default)


def library_problems(root: Path = BLEND_DIR) -> list[str]:
    """What is wrong with the library in `root`, one sentence each; empty when sound.

    The record must load, name a file with its recorded hash, be the current version,
    and list every stock shader's group, to its contract, and template.
    """
    try:
        library = load_library(root)
    except (OSError, ValueError, KeyError, TypeError) as error:
        return [f"{root / LIBRARY_MANIFEST} cannot be read: {error}"]
    problems = []
    if not library.path.is_file():
        problems.append(f"{library.path.name} is missing")
    elif file_sha256(library.path) != library.sha256:
        problems.append(f"{library.path.name} does not match its recorded sha256 (rebuild it)")
    if library.version != LIBRARY_VERSION:
        problems.append(f"library version {library.version}, the code wants {LIBRARY_VERSION}")
    for shader in sorted(STOCK_SLOTS):
        problems += _shader_problems(library, shader)
    return problems


def _shader_problems(library: BlendLibrary, shader: str) -> list[str]:
    """What the record lacks or gets wrong for `shader`'s group and template."""
    name = group_name(shader)
    if name not in library.groups:
        return [f"group {name} is not in the library"]
    found = contract_problems(shader, library.groups[name])
    found += output_problems(shader, library.outputs.get(name, ()))
    problems = [f"group {name}: {text}" for text in found]
    if library.templates.get(template_name(shader)) != shader:
        problems.append(f"template {template_name(shader)} is not in the library")
    return problems
