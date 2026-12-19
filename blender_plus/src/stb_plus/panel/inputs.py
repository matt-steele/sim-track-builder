"""What the panel works out from the editor export a person picks.

The editor writes a document (`<track>.stb-intermediate.json`) beside its AC package
(`<track>_ac.zip` or a folder holding the track's `.kn5`). Picking the document fills
in the package and an output path, so the usual case is one file choice.
"""

from __future__ import annotations

import shlex
from dataclasses import dataclass
from pathlib import Path

from stb_plus.build import BuildChoices
from stb_plus.cli_choices import choice_arguments

DOCUMENT_SUFFIX = ".stb-intermediate.json"
"""How the editor names its intermediate document."""
PACKAGE_SUFFIX = "_ac.zip"
"""How the editor names its zipped AC package (`<track>_ac.zip`)."""
KN5_SUFFIX = ".kn5"
"""A folder holding one of these is an unzipped AC package."""
OUTPUT_FOLDER = "polished"
"""Folder beside the document that receives the .blend and the polished package."""
BLEND_SUFFIX = ".blend"
"""The built scene's extension."""
BUILD_SCRIPT = "scripts/blender/build.sh"
"""The headless build a panel build can be repeated with."""
EXPORT_SCRIPT = "scripts/blender/export.sh"
"""The headless Bake and export a panel Bake and export can be repeated with."""


@dataclass(frozen=True)
class BuildInputs:
    """The files of one build: the editor's document and package, and the .blend to write.

    `terrain` is an ingest artefact (folder or zip) for real heights, or None.
    """

    document: Path
    package: Path
    output: Path
    terrain: Path | None = None


def track_stem(document: Path) -> str:
    """The track's file stem: the document's name without `.stb-intermediate.json`."""
    name = document.name
    if name.endswith(DOCUMENT_SUFFIX):
        return name[: -len(DOCUMENT_SUFFIX)]
    return document.stem


def find_package(document: Path) -> Path | None:
    """The AC package beside `document`, or None when there is none or the pick is unclear.

    Tries `<track>_ac.zip`, then the only zip in the folder, then the only sub-folder
    holding a `.kn5`.
    """
    # Step 1: the editor's own name for it.
    folder = document.parent
    named = folder / f"{track_stem(document)}{PACKAGE_SUFFIX}"
    if named.is_file():
        return named
    # Step 2: a lone zip, else a lone folder with a kn5 in it.
    zips = sorted(folder.glob("*.zip"))
    if len(zips) == 1:
        return zips[0]
    tracks = sorted(p for p in folder.iterdir() if p.is_dir() and any(p.glob(f"*{KN5_SUFFIX}")))
    return tracks[0] if len(tracks) == 1 else None


def default_output(document: Path) -> Path:
    """Where the .blend goes by default: `polished/<track>.blend` beside the document."""
    return document.parent / OUTPUT_FOLDER / f"{track_stem(document)}{BLEND_SUFFIX}"


def missing_inputs(inputs: BuildInputs) -> list[str]:
    """Why a build cannot start with `inputs` yet, one sentence each; empty when it can."""
    problems = []
    if not inputs.document.is_file():
        problems.append(f"Pick the editor's document: {inputs.document} is not a file.")
    if not inputs.package.exists():
        problems.append(f"Pick the AC package: {inputs.package} does not exist.")
    if inputs.output.suffix != BLEND_SUFFIX:
        problems.append(f"The output must be a {BLEND_SUFFIX} file, not {inputs.output.name}.")
    if inputs.terrain is not None and not inputs.terrain.exists():
        problems.append(f"The terrain data {inputs.terrain} does not exist.")
    return problems


def command_line(inputs: BuildInputs, choices: BuildChoices, bake: bool = True) -> str:
    """The headless build command that repeats a panel build with the same choices."""
    args = [BUILD_SCRIPT, str(inputs.document), str(inputs.package), str(inputs.output)]
    if not bake:
        args.append("--no-bake")
    if inputs.terrain is not None:
        args += ["--terrain", str(inputs.terrain)]
    return shlex.join(args + choice_arguments(choices))


def export_command(blend: Path) -> str:
    """The headless command that repeats a panel Bake and export of the `.blend`."""
    return shlex.join([EXPORT_SCRIPT, blend.as_posix()])
