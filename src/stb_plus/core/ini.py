"""Reader for AC1 `.ini` files (`models.ini`, `data/surfaces.ini`, ...).

AC1 ini files are plain `[SECTION]` / `KEY=VALUE` text with Windows line endings and
`;` comments. Python's configparser lower-cases keys and rejects duplicates, so this
small reader keeps sections in file order with keys as written.
"""

from __future__ import annotations

from dataclasses import dataclass

COMMENT_MARKERS = (";", "//")
"""Line comment markers seen in AC1 files."""
TRUE_VALUES = ("1", "true", "yes")
"""Values read as true by `flag`."""


class IniError(ValueError):
    """Raised for a line that is neither a section, a key, a comment nor blank."""


@dataclass(frozen=True)
class Section:
    """One `[NAME]` section and its keys in file order."""

    name: str
    values: dict[str, str]

    def number(self, key: str, default: float = 0.0) -> float:
        """The value of `key` as a float, or `default` when missing."""
        return float(self.values[key]) if key in self.values else default

    def flag(self, key: str) -> bool:
        """Whether `key` is set to a true value (`1`, `true`, `yes`)."""
        return self.values.get(key, "0").strip().lower() in TRUE_VALUES


def parse_ini(text: str) -> list[Section]:
    """Parses ini text into sections, in order.

    Raises IniError for a key line before any section, or a line with no `=`.
    """
    sections: list[Section] = []
    for number, raw in enumerate(text.splitlines(), start=1):
        # Strip comments and whitespace; skip what is left empty.
        line = _strip_comment(raw).strip()
        if not line:
            continue
        if line.startswith("[") and line.endswith("]"):
            sections.append(Section(line[1:-1].strip(), {}))
            continue
        # A key line needs a section above it and an '='.
        if not sections or "=" not in line:
            raise IniError(f"line {number}: expected [SECTION] or KEY=VALUE, got {raw!r}")
        key, value = line.split("=", 1)
        sections[-1].values[key.strip()] = value.strip()
    return sections


def _strip_comment(line: str) -> str:
    """`line` without any trailing comment."""
    # Cut at the earliest comment marker, if any.
    cuts = [line.find(m) for m in COMMENT_MARKERS if m in line]
    return line[: min(cuts)] if cuts else line
