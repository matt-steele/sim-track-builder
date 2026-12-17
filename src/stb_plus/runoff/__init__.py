"""Run-off surfaces: the editor's paved run-off, gravel and sand drawn with library materials.

Public entry point of the `runoff` category; no Blender dependency. The build copies
each run-off physics mesh as a visual mesh mapped into a per-surface chart atlas,
paints a macro texture for the track (variation, edge wear, ruts, rubber and the
painted bands behind the kerbs) and
turns each surface's library recipe into a kn5 material and textures. The `build`
category puts them in the kn5 and hides the physics meshes they draw for. Service
roads (`stb_plus.service`) draw the same way, as one more surface (`service_surface`).
"""

from stb_plus.runoff.bands import SCHEMES, BandScheme, scheme_for
from stb_plus.runoff.build import (
    AreaMesh,
    RunoffBuild,
    RunoffMesh,
    RunoffSurface,
    build_runoff,
)
from stb_plus.runoff.charts import Chart, ChartAtlas, chart_atlas
from stb_plus.runoff.field import TrackEdges, track_edges
from stb_plus.runoff.material import material_name, surface_material, surface_textures
from stb_plus.runoff.paint import BandSite, Paint, kerb_outline, paint_colour
from stb_plus.runoff.service import RoadMesh, service_surface
from stb_plus.runoff.style import (
    SERVICE,
    STYLES,
    MacroStyle,
    PaintBand,
    Streaks,
    Stripe,
    SurfaceStyle,
    style_for,
)

__all__ = [
    "SCHEMES",
    "SERVICE",
    "STYLES",
    "AreaMesh",
    "BandScheme",
    "BandSite",
    "Chart",
    "ChartAtlas",
    "MacroStyle",
    "Paint",
    "PaintBand",
    "RoadMesh",
    "RunoffBuild",
    "RunoffMesh",
    "RunoffSurface",
    "Streaks",
    "Stripe",
    "SurfaceStyle",
    "TrackEdges",
    "build_runoff",
    "chart_atlas",
    "kerb_outline",
    "material_name",
    "paint_colour",
    "scheme_for",
    "service_surface",
    "style_for",
    "surface_material",
    "surface_textures",
    "track_edges",
]
