"""The run-off build: visual copies of the editor's run-off meshes, mapped into per-surface atlases.

Physics meshes are never changed (docs/SCOPE-RULES.md, rule 3), and the editor's
run-off meshes are physics meshes whose UVs repeat every 10 m. So each one gets a
visual copy with the same vertices (positions, normals, tangents, triangles) and
new UVs in its surface's chart atlas; the export then hides the physics mesh by its
render flags only (Matt's decision). Each surface draws with one library recipe and
one macro texture made for this track.
"""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

from stb_plus.core import StylePack, load_pack
from stb_plus.library import Catalogue, LibraryMaterial, load_catalogue
from stb_plus.runoff.charts import ChartAtlas, chart_atlas
from stb_plus.runoff.field import TrackEdges
from stb_plus.runoff.macro import MacroJob, macro_image
from stb_plus.runoff.paint import BandSite, Paint, paint_colour
from stb_plus.runoff.style import STYLES, SurfaceStyle

UV_COLUMNS = slice(6, 8)
"""Columns of a kn5 vertex (position, normal, uv, tangent) that hold its UV."""
SEED_STEP = 1000
"""Seed distance between surfaces, so their noises never line up."""


@dataclass(frozen=True)
class AreaMesh:
    """One editor run-off mesh as read: node name, surface key, world vertices and indices.

    `vertices` are full kn5 vertices (n, 11) already in world space.
    """

    name: str
    surface: str
    vertices: np.ndarray = field(repr=False)
    indices: np.ndarray = field(repr=False)


@dataclass(frozen=True)
class RunoffMesh:
    """A visual copy: its own name, the physics mesh it draws for, vertices and indices.

    `source` is empty for a mesh that draws for no physics mesh (a service road).
    """

    name: str
    source: str
    vertices: np.ndarray = field(repr=False)
    indices: np.ndarray = field(repr=False)


@dataclass(frozen=True)
class RunoffSurface:
    """One surface's look and meshes: style, recipe, packs, atlas, macro image and copies.

    `macro` is uint8 (px, px, 4), top row first, alpha 0. `packs` holds the library
    packs the recipe's samplers name, by pack name.
    """

    style: SurfaceStyle
    material: LibraryMaterial
    packs: dict[str, StylePack]
    atlas: ChartAtlas
    macro: np.ndarray = field(repr=False)
    meshes: tuple[RunoffMesh, ...] = ()


@dataclass(frozen=True)
class RunoffBuild:
    """Every run-off surface the track has, in style order."""

    surfaces: tuple[RunoffSurface, ...]

    @property
    def meshes(self) -> list[RunoffMesh]:
        """Every visual copy, surface by surface."""
        return [mesh for surface in self.surfaces for mesh in surface.meshes]

    @property
    def hidden(self) -> tuple[str, ...]:
        """Names of the physics meshes the copies draw for (the export hides them).

        Meshes that draw for none (service roads, `source` empty) hide nothing.
        """
        return tuple(mesh.source for mesh in self.meshes if mesh.source)

    def licence_files(self, folder: str) -> dict[str, bytes]:
        """Package path (under `folder`) and bytes of each library pack licence the look needs."""
        packs = {p.name: p for s in self.surfaces for p in s.packs.values()}
        return {f"{folder}/{n}.txt": p.licence_text.encode("utf-8") for n, p in packs.items()}


def build_runoff(
    areas: list[AreaMesh],
    edges: TrackEdges,
    bands: BandSite | None = None,
    catalogue: Catalogue | None = None,
) -> RunoffBuild:
    """The run-off build for the editor's run-off meshes `areas`, beside the road `edges`.

    `bands` holds the kerbs' outline (`kerb_outline`) and the track's band scheme; a
    style with a painted band paints it (or the track's) behind them, and none is
    painted without them. Surfaces with no style are left
    out, as are styles with no mesh. `catalogue` is the repository's library when
    None. Raises KeyError when a style names a material the catalogue lacks,
    ValueError when one of its packs is broken.
    """
    library = catalogue or load_catalogue()
    surfaces = []
    for index, style in enumerate(STYLES):
        mine = [area for area in areas if area.surface == style.surface]
        if mine:
            paint = _paint(style, bands, library)
            job = MacroJob(style.macro, edges, index * SEED_STEP, paint)
            surfaces.append(_surface(style, mine, job, library))
    return RunoffBuild(tuple(surfaces))


def _paint(style: SurfaceStyle, bands: BandSite | None, library: Catalogue) -> Paint | None:
    """The painted band of `style` (or the track's) behind the kerbs; None without either."""
    band = style.macro.paint
    if band is None or bands is None or not len(bands.kerbs.points):
        return None
    band = bands.band or band
    colours = tuple(paint_colour(library.materials[name]) for name in band.materials)
    return Paint(band, colours, bands.kerbs)


def _surface(
    style: SurfaceStyle, areas: list[AreaMesh], job: MacroJob, library: Catalogue
) -> RunoffSurface:
    """One surface: its recipe and packs, the atlas of its meshes, the macro and the copies."""
    # Step 1: the recipe and the packs its samplers read.
    material, packs = recipe(style, library)
    # Step 2: lay the meshes out, paint the macro and copy each mesh with its new UVs.
    atlas = chart_atlas([a.vertices[:, 0:3] for a in areas], material.tile_m)
    macro = macro_image(atlas, job)
    meshes = tuple(
        RunoffMesh(style.prefix + area.name, area.name, _remapped(area, atlas, i), area.indices)
        for i, area in enumerate(areas)
    )
    return RunoffSurface(style, material, packs, atlas, macro, meshes)


def recipe(style: SurfaceStyle, library: Catalogue) -> tuple[LibraryMaterial, dict[str, StylePack]]:
    """`style`'s catalogue recipe and the library packs its samplers read, by name.

    Raises KeyError when the catalogue lacks the recipe, ValueError for a broken pack.
    """
    material = library.materials[style.material]
    names = {s.pack for s in material.samplers.values() if s.pack is not None}
    return material, {name: load_pack(library.pack_folder(name)) for name in sorted(names)}


def _remapped(area: AreaMesh, atlas: ChartAtlas, index: int) -> np.ndarray:
    """`area`'s vertices with their UVs moved into chart `index` of `atlas`.

    The tangents stay valid: the editor maps u along world x and v along world z,
    and so does the atlas (only offset and scale change).
    """
    vertices = np.array(area.vertices, dtype=np.float32)
    uvs = atlas.uvs(index, area.vertices[:, 0].astype(np.float64), area.vertices[:, 2])
    vertices[:, UV_COLUMNS] = uvs
    return vertices
