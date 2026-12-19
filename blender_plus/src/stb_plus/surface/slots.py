"""The road's baked slots shrunk to a preset's side by area, so thin paint survives.

A slot bake samples its graph once per texel, at the texel's middle. Baked straight
at a cheaper preset's smaller side, a painted line narrower than a texel falls between
the samples and is lost (the marks check then fails). The road is baked at its wear
maps' side instead and each slot box-averaged down: a line keeps a share of every
texel it crosses, as a mip level would, and the normal map is renormalised after.
"""

from __future__ import annotations

from stb_plus.bake.ac_textures import NORMAL_SLOT, shrunk_slots

__all__ = ["NORMAL_SLOT", "shrunk_slots"]
