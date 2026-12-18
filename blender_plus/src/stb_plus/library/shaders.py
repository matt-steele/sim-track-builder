"""The stock AC1 shaders a library material may use, with the samplers and settings each needs.

Every shader here is in `profiles/ac1.json` (a test proves it), so a library material
never needs CSP (FR-13). Samplers are listed in the slot order the editor writes them.
The settings are the ones the editor writes for the same shader in its own kn5 (read
from the Cholla fixture), so a material that sets them all matches a known-good file.
"""

from __future__ import annotations

from dataclasses import dataclass

BASE_PROPERTIES = (
    "ksAmbient", "ksDiffuse", "ksSpecular", "ksSpecularEXP", "ksEmissive", "ksAlphaRef",
)  # fmt: skip
"""Settings every stock shader takes, in the editor's order."""
DETAIL_PROPERTIES = ("useDetail", "detailUVMultiplier", "detailNormalBlend")
"""Extra settings of `ksPerPixelMultiMap_NMDetail`, as the editor's run-off writes them."""
MULTILAYER_PROPERTIES = (
    "multR", "multG", "multB", "multA", "magicMult", "fresnelC", "fresnelEXP",
    "fresnelMaxLevel", "tarmacSpecularMultiplier", "detailNMMult",
)  # fmt: skip
"""Extra settings of `ksMultilayer_fresnel_nm`, as the editor's road and grass write them."""
ALPHA_SHADERS = frozenset({"ksPerPixelAT", "ksPerPixelAlpha", "ksTree", "ksGrass"})
"""Shaders that read the diffuse's alpha, so their diffuse must be a BC3 texture."""


@dataclass(frozen=True)
class ShaderSpec:
    """What one stock shader reads: its samplers in slot order and its settings."""

    samplers: tuple[str, ...]
    properties: tuple[str, ...]


SHADERS: dict[str, ShaderSpec] = {
    "ksPerPixel": ShaderSpec(("txDiffuse",), BASE_PROPERTIES),
    "ksPerPixelAT": ShaderSpec(("txDiffuse",), BASE_PROPERTIES),
    "ksPerPixelAlpha": ShaderSpec(("txDiffuse",), BASE_PROPERTIES),
    "ksPerPixelNM": ShaderSpec(("txDiffuse", "txNormal"), BASE_PROPERTIES),
    "ksPerPixelReflection": ShaderSpec(("txDiffuse",), BASE_PROPERTIES),
    "ksTree": ShaderSpec(("txDiffuse",), BASE_PROPERTIES),
    "ksGrass": ShaderSpec(("txDiffuse",), BASE_PROPERTIES),
    "ksPerPixelMultiMap_NMDetail": ShaderSpec(
        ("txDiffuse", "txNormal", "txMaps", "txDetail", "txNormalDetail"),
        BASE_PROPERTIES + DETAIL_PROPERTIES,
    ),
    "ksMultilayer_fresnel_nm": ShaderSpec(
        ("txDiffuse", "txMask", "txDetailR", "txDetailG", "txDetailB", "txDetailA", "txDetailNM"),
        BASE_PROPERTIES + MULTILAYER_PROPERTIES,
    ),
}
"""The shaders a library material may name, by name."""
