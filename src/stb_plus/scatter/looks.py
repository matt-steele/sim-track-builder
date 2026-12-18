"""How each scatter texture is drawn: its stock AC1 shader, normal map, alpha test, shadow.

The looks live in the scatter pack's `pack.json` under `scatter.looks`, one per diffuse
texture role, so a pack decides how its own textures draw. A role without a look
draws plain (`ksPerPixel`, opaque, casting shadows), as the first scatter pack did.
Scanned rocks use `ksPerPixelNM` with their baked normal map; foliage cards use
`ksPerPixelAT`, alpha tested at `alphaRef` (cut-out edges that sort and shadow
correctly, which alpha blending does not), or `ksPerPixelAT_NM`, alpha tested with
the normal map rendered from the plant's scan.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from typing import Any

from stb_plus.scatter.rules import RuleError

SHADERS = ("ksPerPixel", "ksPerPixelNM", "ksPerPixelAT", "ksPerPixelAT_NM")
"""Stock shaders a look may use: plain, normal mapped, alpha tested, both."""
NORMAL_SHADERS = frozenset({"ksPerPixelNM", "ksPerPixelAT_NM"})
"""The shaders that need a normal map."""
ALPHA_SHADERS = frozenset({"ksPerPixelAT", "ksPerPixelAT_NM"})
"""The shaders that need an alpha threshold."""


@dataclass(frozen=True)
class ScatterLook:
    """How one diffuse texture role draws.

    Attributes:
        texture: the diffuse texture role.
        shader: one of SHADERS.
        normal: role of the normal map (NORMAL_SHADERS only), else None.
        alpha_ref: alpha-test threshold 0..1 (ALPHA_SHADERS only), else None.
        shadows: whether its meshes cast shadows.

    """

    texture: str
    shader: str = "ksPerPixel"
    normal: str | None = None
    alpha_ref: float | None = None
    shadows: bool = True


def looks_from(manifest: Mapping[str, Any]) -> dict[str, ScatterLook]:
    """The looks in a pack `manifest` by texture role; empty when it has none.

    Raises RuleError for a look that is malformed, names an unknown shader, lacks the
    normal map or threshold its shader needs, or repeats a role.
    """
    entries = manifest.get("scatter", {}).get("looks", [])
    if not isinstance(entries, list):
        raise RuleError(f"looks must be a list, got {entries!r}")
    looks = [_look(entry) for entry in entries]
    roles = [look.texture for look in looks]
    if len(set(roles)) != len(roles):
        raise RuleError(f"looks repeat a texture: {roles}")
    return {look.texture: look for look in looks}


def _look(entry: Any) -> ScatterLook:
    """One look from its manifest entry."""
    if not isinstance(entry, Mapping) or not isinstance(entry.get("texture"), str):
        raise RuleError(f"a look must be an object naming its texture, got {entry!r}")
    shader = entry.get("shader")
    if shader not in SHADERS:
        raise RuleError(f"look shader {shader!r} is not one of {SHADERS}")
    normal = entry.get("normal")
    if (shader in NORMAL_SHADERS) != isinstance(normal, str):
        raise RuleError(f"{entry['texture']}: a normal map goes with {sorted(NORMAL_SHADERS)} only")
    alpha = entry.get("alphaRef")
    valid_alpha = isinstance(alpha, int | float) and not isinstance(alpha, bool) and 0 < alpha < 1
    alpha_ref = float(alpha) if valid_alpha and alpha is not None else None
    if (shader in ALPHA_SHADERS) != valid_alpha:
        raise RuleError(
            f"{entry['texture']}: alphaRef (0 to 1) goes with {sorted(ALPHA_SHADERS)} only"
        )
    shadows = entry.get("castShadows", True)
    if not isinstance(shadows, bool):
        raise RuleError(f"{entry['texture']}: castShadows must be true or false")
    return ScatterLook(entry["texture"], shader, normal, alpha_ref, shadows)


def look_of(looks: Mapping[str, ScatterLook], texture: str) -> ScatterLook:
    """The look of `texture`, or the plain default when the pack gives none."""
    return looks.get(texture, ScatterLook(texture))
