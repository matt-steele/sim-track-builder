"""The build record a saved `.blend` carries, so Bake and export can find its inputs again.

A build writes this JSON into the saved scene. Bake and export (the panel button, or
`scripts/blender/export.sh` headless) reads it back to know which editor document and
package the scene was built from and with which choices, then runs the bake and export
phases on the scene as the person edited it (TP-FR-37).
"""

from __future__ import annotations

import json
from dataclasses import dataclass
from pathlib import Path

from stb_plus.build import BuildChoices
from stb_plus.panel.inputs import BuildInputs

RECORD_PROPERTY = "stb_build"
"""Scene custom property holding the record's JSON."""
RECORD_VERSION = 1
"""The record's own version, so a later layout can refuse an older file clearly."""


class RecordError(ValueError):
    """The scene has no usable build record (never built, or written by another version)."""


@dataclass(frozen=True)
class BuildRecord:
    """What a build was made from: its files, its choices and whether it baked."""

    inputs: BuildInputs
    choices: BuildChoices
    bake: bool = True


def record_json(record: BuildRecord) -> str:
    """The record as JSON text (paths as given; the choices by their own names)."""
    inputs, choices = record.inputs, record.choices
    return json.dumps(
        {
            "version": RECORD_VERSION,
            "document": str(inputs.document),
            "package": str(inputs.package),
            "output": str(inputs.output),
            "terrain": None if inputs.terrain is None else str(inputs.terrain),
            "bake": record.bake,
            "region": choices.region,
            "preset": choices.preset,
            "skip": sorted(choices.skip),
            "erosion": choices.erosion,
            "erosionSeed": choices.erosion_seed,
        },
        indent=2,
    )


def parse_record(text: str) -> BuildRecord:
    """The record in JSON `text`; raises `RecordError` when it is not one this code wrote."""
    try:
        data = json.loads(text)
        if data["version"] != RECORD_VERSION:
            raise RecordError(f"build record version {data['version']} is not {RECORD_VERSION}")
        terrain = data["terrain"]
        return BuildRecord(
            BuildInputs(
                Path(data["document"]),
                Path(data["package"]),
                Path(data["output"]),
                None if terrain is None else Path(terrain),
            ),
            BuildChoices(
                region=data["region"],
                preset=data["preset"],
                skip=frozenset(data["skip"]),
                erosion=float(data["erosion"]),
                erosion_seed=int(data["erosionSeed"]),
            ),
            bool(data["bake"]),
        )
    except (KeyError, TypeError, json.JSONDecodeError) as error:
        raise RecordError(f"unreadable build record: {error!r}") from error


def moved(record: BuildRecord, document: Path | None, package: Path | None) -> BuildRecord:
    """The record with another document and/or package (a .blend opened on another machine)."""
    inputs = record.inputs
    return BuildRecord(
        BuildInputs(
            document or inputs.document, package or inputs.package, inputs.output, inputs.terrain
        ),
        record.choices,
        record.bake,
    )
