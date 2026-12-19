"""Trackside props: library models standing where the editor's Decor list puts them (T-57, T-273).

Public entry point of the `props` category; no Blender dependency, and nothing
from `build`, so the build can call it. The contract's `decor` array is the only
source of placement: each item whose kind has library art (grandstand, start gantry,
marshal post, cone, light pole) is drawn with its model, turned and sized to the item,
and the editor's drawn box for it is hidden. Kinds with no library art, and every sign,
stay as the editor drew them.
"""

from stb_plus.props.decor import KIND_MODELS, decor_placement
from stb_plus.props.fit import Footprint
from stb_plus.props.meshes import PropsMesh, UvLayout, merge_props
from stb_plus.props.placed import GANTRY_RULE, MARSHAL_RULE, PlacedProp, Placement
from stb_plus.props.run import PropsBuild, build_props

__all__ = [
    "GANTRY_RULE",
    "KIND_MODELS",
    "MARSHAL_RULE",
    "Footprint",
    "PlacedProp",
    "Placement",
    "PropsBuild",
    "PropsMesh",
    "UvLayout",
    "build_props",
    "decor_placement",
    "merge_props",
]
