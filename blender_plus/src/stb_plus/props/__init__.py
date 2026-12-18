"""Trackside props: library models placed by real-track rules on the built ground (T-57).

Public entry point of the `props` category; no Blender dependency, and nothing
from `build`, so the build can call it. Rules come from `props/placement.json`
(docs/reference/TRACKSIDE.md section 5): a start gantry over the start line,
braking boards counting down to slow corners, marshal posts round the lap with cones,
grandstands and light poles on the main straight, Tecpro and hoardings on the
outside of corners. Every prop is fitted by probing the built meshes with the
scatter's probe, behind the barriers and never over a drivable or run-off surface.
"""

from stb_plus.props.check import props_problems
from stb_plus.props.config import PLACEMENT_FILE, PropsConfigError, PropSettings, load_settings
from stb_plus.props.fit import Footprint
from stb_plus.props.meshes import PropsMesh, UvLayout, merge_props
from stb_plus.props.place import PlacedProp, Placement, Sites, place_props
from stb_plus.props.run import PropsBuild, build_props, footprints
from stb_plus.props.track import LEFT, RIGHT, Corner, Track, track_from

__all__ = [
    "LEFT",
    "PLACEMENT_FILE",
    "RIGHT",
    "Corner",
    "Footprint",
    "PlacedProp",
    "Placement",
    "PropSettings",
    "PropsBuild",
    "PropsConfigError",
    "PropsMesh",
    "Sites",
    "Track",
    "UvLayout",
    "build_props",
    "footprints",
    "load_settings",
    "merge_props",
    "place_props",
    "props_problems",
    "track_from",
]
