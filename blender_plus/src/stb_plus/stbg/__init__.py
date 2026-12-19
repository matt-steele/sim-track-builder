"""The `.stbg` handoff: Blender's output for the Godot packager (STBG-9).

Public entry point of the `stbg` category; no Blender dependency. `build_handoff` turns
the finished kn5 models (the Game collection's, in the Blender build) and the editor's
document into the handoff folder of `docs/stbg/handoff/HANDOFF.md`: GLB meshes, PNG
textures, material intent and the manifest parts. `stbg-pack` then packs it.
"""

from stb_plus.stbg.export import write_handoff
from stb_plus.stbg.handoff import Extras, Handoff, build_handoff, surfaces

__all__ = ["Extras", "Handoff", "build_handoff", "surfaces", "write_handoff"]
