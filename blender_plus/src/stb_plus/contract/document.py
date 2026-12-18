"""Validating an intermediate document against the pinned schema and its rules.

Two layers: the JSON Schema (shape and types), then rules a schema cannot say
(major version, samples in order, unit vectors, unique ids). Problems come back as
a list of messages so a caller can show them all at once.
"""

from __future__ import annotations

import itertools
import math
from typing import Any

from stb_plus.contract.pin import Pin, load_schema

UNIT_TOLERANCE = 1e-3
"""How far a unit vector's length may stray from 1 (f32 sources round)."""
ID_COLLECTIONS = ("elements", "kerbs", "walls", "areas", "scenery")
"""Top-level lists whose items carry ids unique within the list."""


def validate_document(document: Any, pin: Pin) -> list[str]:
    """Every problem with `document`, or an empty list when it is valid.

    Needs the optional `jsonschema` package (install the `contract` extra).
    """
    # Step 1: the shape, from the pinned schema.
    import jsonschema  # noqa: PLC0415  why: optional dependency, absent inside Blender

    validator = jsonschema.Draft202012Validator(load_schema(pin))
    problems = [
        f"{'/'.join(str(p) for p in error.absolute_path) or '(root)'}: {error.message}"
        for error in sorted(validator.iter_errors(document), key=lambda e: list(e.path))
    ]
    if problems:
        return problems
    # Step 2: the rules the schema cannot express.
    return [*_version_problems(document, pin), *_sample_problems(document), *_id_problems(document)]


def _version_problems(document: dict[str, Any], pin: Pin) -> list[str]:
    """A problem if the document's major version differs from the pinned one."""
    major = int(document["schema"]["version"].split(".", 1)[0])
    if major != pin.major:
        return [f"schema/version: major {major} is not the pinned {pin.major}"]
    return []


def _sample_problems(document: dict[str, Any]) -> list[str]:
    """Centreline rules: first `s` is 0, `s` never decreases, vectors are unit length."""
    samples = document["centreline"]["samples"]
    problems = []
    if samples[0]["s"] != 0:
        problems.append("centreline/samples/0/s: the first sample must be at 0")
    for i, (before, after) in enumerate(itertools.pairwise(samples), start=1):
        if after["s"] < before["s"]:
            problems.append(f"centreline/samples/{i}/s: decreases from {before['s']}")
    for i, sample in enumerate(samples):
        for key in ("forward", "side"):
            if key in sample and abs(math.hypot(*sample[key]) - 1) > UNIT_TOLERANCE:
                problems.append(f"centreline/samples/{i}/{key}: not a unit vector")
    return problems


def _id_problems(document: dict[str, Any]) -> list[str]:
    """A problem for each id used twice within one collection."""
    problems = []
    for collection in ID_COLLECTIONS:
        seen: set[str] = set()
        for i, item in enumerate(document.get(collection, [])):
            if item["id"] in seen:
                problems.append(f"{collection}/{i}/id: {item['id']!r} is used twice")
            seen.add(item["id"])
    return problems
