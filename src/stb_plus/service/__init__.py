"""Service roads: the single-lane road round the outside of the lap, behind the barriers.

Public entry point of the `service` category; no Blender dependency, and nothing
from `build`, so the build can call it. The road is routed on the built track (on
the editor's ground, clear of every drivable or run-off surface, the walls and the
built barriers), laid on that ground and cut into meshes that the run-off category
draws as one more surface (`stb_plus.runoff.service_surface`). Real circuits run it
for recovery, marshals and medical cars (docs/reference/TRACKSIDE.md, section 3).
"""

from stb_plus.service.route import RouteSite, route
from stb_plus.service.run import ServiceBuild, build_service
from stb_plus.service.settings import SETTINGS, ServiceSettings

__all__ = [
    "SETTINGS",
    "RouteSite",
    "ServiceBuild",
    "ServiceSettings",
    "build_service",
    "route",
]
