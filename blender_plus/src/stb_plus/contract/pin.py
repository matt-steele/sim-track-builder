"""The pinned contract: which schema version this repo builds against, and its hash.

`contract/PIN.json` names the schema file and its SHA-256. `check_pin` fails when
the file on disk differs, so nobody can edit the schema here to make something work
(CLAUDE.md, hard rule 2): schema changes come only from sim-track-builder.
"""

from __future__ import annotations

import hashlib
import json
from dataclasses import dataclass
from pathlib import Path
from typing import Any

PIN_FILE = "PIN.json"
"""Name of the pin file inside the contract folder."""
REQUIRED_KEYS = ("schema", "version", "path", "sha256")
"""Keys every pin file must have."""


class PinError(ValueError):
    """Raised when the pin file is malformed or the schema does not match it."""


@dataclass(frozen=True)
class Pin:
    """The pinned schema: name, version, file and expected hash."""

    schema: str
    version: str
    path: Path
    sha256: str

    @property
    def major(self) -> int:
        """The pinned major version; documents with another major are refused."""
        return int(self.version.split(".", 1)[0])


def load_pin(contract_dir: Path) -> Pin:
    """Reads `PIN.json` from `contract_dir`; PinError if it is missing a key."""
    raw: dict[str, Any] = json.loads((contract_dir / PIN_FILE).read_text(encoding="utf-8"))
    missing = [k for k in REQUIRED_KEYS if k not in raw]
    if missing:
        raise PinError(f"{PIN_FILE} is missing {', '.join(missing)}")
    return Pin(raw["schema"], raw["version"], contract_dir / raw["path"], raw["sha256"])


def check_pin(pin: Pin) -> None:
    """Raises PinError unless the schema file's SHA-256 equals the pinned one."""
    actual = hashlib.sha256(pin.path.read_bytes()).hexdigest()
    if actual != pin.sha256:
        raise PinError(
            f"{pin.path.name} differs from the pinned schema {pin.version} "
            f"(sha256 {actual}, pinned {pin.sha256}); schema changes go through "
            "sim-track-builder, see CLAUDE.md hard rule 2"
        )


def load_schema(pin: Pin) -> dict[str, Any]:
    """The pinned schema as JSON, after checking its hash."""
    check_pin(pin)
    schema: dict[str, Any] = json.loads(pin.path.read_text(encoding="utf-8"))
    return schema
