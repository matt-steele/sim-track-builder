"""Checking a package's usage against each loader profile (FR-14, FR-22).

A mismatch with a confirmed capability is an error: the loader is known not to read
what the package hands it. A mismatch with an unconfirmed one is a warning: the
value is a guess (Formula Libre until T-11), so it is reported but fails nothing.
"""

from __future__ import annotations

from collections.abc import Callable, Iterable
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from stb_plus.compat.profile import PROFILES_DIR, Capability, Profile, load_profiles
from stb_plus.compat.usage import Usage, package_usage
from stb_plus.core import TrackPackage

ERROR, WARNING = "error", "warning"
"""Finding severities."""
EXTENSION_NONE = "none"
"""The `extensionFiles` value that means the package must carry none."""
LIST_LIMIT = 3
"""Names quoted in one finding before the rest are counted ("and 5 more")."""


@dataclass(frozen=True)
class Finding:
    """One way a package asks more of a loader than its profile allows."""

    profile: str
    capability: str
    message: str
    confirmed: bool

    @property
    def severity(self) -> str:
        """`error` on a confirmed capability, `warning` on a guessed one."""
        return ERROR if self.confirmed else WARNING

    def __str__(self) -> str:
        """The finding as one line: `[profile] capability: message`, marked when unconfirmed."""
        mark = "" if self.confirmed else " (unconfirmed)"
        return f"[{self.profile}] {self.capability}: {self.message}{mark}"


def _quoted(names: Iterable[str]) -> str:
    """The first LIST_LIMIT names, comma-separated, then how many more."""
    items = list(names)
    head = ", ".join(items[:LIST_LIMIT])
    rest = len(items) - LIST_LIMIT
    return f"{head} and {rest} more" if rest > 0 else head


def kn5_messages(usage: Usage, allowed: frozenset[int]) -> list[str]:
    """Models whose kn5 version is not in `allowed`."""
    return [
        f"{file} is kn5 version {version}"
        for file, version in sorted(usage.kn5_versions.items())
        if version not in allowed
    ]


def shader_messages(usage: Usage, allowed: frozenset[str]) -> list[str]:
    """Shaders outside `allowed`, each with the materials that use it."""
    return [
        f"{shader} is not read (used by {_quoted(materials)})"
        for shader, materials in usage.shaders.items()
        if shader not in allowed
    ]


def uv_messages(usage: Usage, allowed: int) -> list[str]:
    """A message when the shaders need more UV sets than `allowed`."""
    if usage.uv_sets <= allowed:
        return []
    return [f"shaders need {usage.uv_sets} UV sets, at most {allowed}"]


def texture_messages(usage: Usage, allowed: int) -> list[str]:
    """Textures with a side longer than `allowed` texels, each with its side."""
    return [
        f"{name} is {side} texels a side, at most {allowed}"
        for name, side in usage.texture_sides.items()
        if side > allowed
    ]


def colour_messages(usage: Usage, allowed: bool) -> list[str]:
    """A message when the package uses vertex colours and they are not `allowed`."""
    if allowed or not usage.vertex_colours:
        return []
    return ["meshes carry vertex colours"]


def lod_messages(usage: Usage, allowed: bool) -> list[str]:
    """A message naming the meshes with LOD distances, when LODs are not `allowed`."""
    if allowed or not usage.lod_meshes:
        return []
    return [f"{len(usage.lod_meshes)} meshes have LOD distances ({_quoted(usage.lod_meshes)})"]


def model_messages(usage: Usage, allowed: bool) -> list[str]:
    """A message when models.ini lists more than one model and that is not `allowed`."""
    if allowed or len(usage.models) <= 1:
        return []
    return [f"models.ini lists {len(usage.models)} models ({_quoted(usage.models)})"]


def extension_messages(usage: Usage, mode: str) -> list[str]:
    """A message naming the `extension/` files, when the mode says there must be none."""
    if mode != EXTENSION_NONE or not usage.extension_files:
        return []
    files = usage.extension_files
    return [f"{len(files)} extension files present ({_quoted(files)})"]


CHECKS: tuple[tuple[str, Callable[[Profile], Capability[Any]], Callable[..., list[str]]], ...] = (
    ("kn5Versions", lambda p: p.kn5_versions, kn5_messages),
    ("shaders", lambda p: p.shaders, shader_messages),
    ("uvSets", lambda p: p.uv_sets, uv_messages),
    ("maxTextureSide", lambda p: p.max_texture_side, texture_messages),
    ("vertexColours", lambda p: p.vertex_colours, colour_messages),
    ("lods", lambda p: p.lods, lod_messages),
    ("multipleModels", lambda p: p.multiple_models, model_messages),
    ("extensionFiles", lambda p: p.extension_files, extension_messages),
)
"""Each capability's JSON name, how to get it from a profile, and its check."""


def check_usage(usage: Usage, profile: Profile) -> list[Finding]:
    """Every finding for `usage` against one profile, in capability order."""
    findings = []
    for name, capability_of, messages in CHECKS:
        capability = capability_of(profile)
        findings += [
            Finding(profile.id, name, message, capability.confirmed)
            for message in messages(usage, capability.value)
        ]
    return findings


def check_package(package: TrackPackage, profiles: Iterable[Profile]) -> list[Finding]:
    """Every finding for `package` against each of `profiles`, profile by profile."""
    usage = package_usage(package)
    return [finding for profile in profiles for finding in check_usage(usage, profile)]


def profile_problems(package: TrackPackage, folder: Path = PROFILES_DIR) -> list[str]:
    """The errors (confirmed mismatches) of `package` against every profile in `folder`.

    This is the output check's hook: warnings are left out, so a guessed profile
    never fails an export. Raises ProfileError when the profiles cannot be loaded.
    """
    findings = check_package(package, load_profiles(folder))
    return [f"compatibility {f}" for f in findings if f.severity == ERROR]
