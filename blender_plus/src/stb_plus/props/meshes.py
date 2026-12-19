"""Placed props as merged meshes: one per kn5 group, track chunk and material.

Each placed prop builds its library model twice, the high variant (group
`polish_props` or `polish_structures`) and the low one (the same group with the
library's `_lod1` suffix), so the presets swap them by distance. Instances are
turned and moved into the kn5 frame, then merged by (group, chunk, material):
few draw calls, and a chunk's bounding sphere stays small enough for the LOD
distances to mean what they say. A merged mesh that would pass the kn5's 16-bit
index limit is split between props, never inside one.
"""

from __future__ import annotations

from collections.abc import Callable, Sequence
from dataclasses import dataclass, field

import numpy as np

from stb_plus.core import MAX_MESH_VERTICES
from stb_plus.library import UV_METRES, Model, PropMesh, build_gantry, build_model
from stb_plus.props.placed import GANTRY_RULE, PlacedProp

NAME_FORMAT = "{group}_{chunk:02d}_{material}"
"""Name of a merged mesh (also its `.blend` object name)."""
PART_FORMAT = "{name}_{part}"
"""Name of the second and later parts of a split mesh."""

CELL_INSET = 0.01
"""Share of an atlas cell left at each side, so filtering never reads the neighbour."""


@dataclass(frozen=True)
class UvLayout:
    """How a material's UVs map onto its texture.

    Attributes:
        tile_of: metres one texture repeat covers, by catalogue material id.
        grid_of: atlas cells (columns, rows) of a material's texture; (1, 1) when it
            is one image.

    """

    tile_of: Callable[[str], float]
    grid_of: Callable[[str], tuple[int, int]] = lambda _: (1, 1)


@dataclass(frozen=True)
class PropsMesh:
    """One merged mesh in the kn5 frame.

    Attributes:
        name: unique mesh name.
        group: top-level kn5 group (`polish_props`, `polish_structures_lod1`, ...).
        material: catalogue material id.
        positions: (n, 3) vertex positions.
        normals: (n, 3) unit vertex normals.
        uvs: (n, 2) texture coordinates (metres already divided by the material's tile).
        triangles: (k, 3) vertex indices.

    """

    name: str
    group: str
    material: str
    positions: np.ndarray = field(repr=False)
    normals: np.ndarray = field(repr=False)
    uvs: np.ndarray = field(repr=False)
    triangles: np.ndarray = field(repr=False)


def variants(prop: PlacedProp, cache: dict[tuple[str, bool], Model]) -> list[Model]:
    """The high and low library models of `prop` (the gantry built to its span)."""
    if prop.rule == GANTRY_RULE:
        return [build_gantry(prop.span_m, low, prop.drop_m) for low in (False, True)]
    for low in (False, True):
        if (prop.model, low) not in cache:
            cache[prop.model, low] = build_model(prop.model, low)
    return [cache[prop.model, False], cache[prop.model, True]]


def placed_mesh(mesh: PropMesh, prop: PlacedProp, layout: UvLayout) -> PropMesh:
    """`mesh` stretched to the prop's size, turned by its yaw about +y, moved to its base.

    UVs are in repeats or in the prop's atlas cell.
    """
    # why: model +z goes to plan (sin, cos), the turn `stb_plus.props.decor` sets from the heading.
    c, s = np.cos(prop.yaw), np.sin(prop.yaw)
    rotation = np.array([[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]])
    if mesh.uv_space == UV_METRES:
        uvs = mesh.uvs / layout.tile_of(mesh.material)
    else:
        uvs = in_cell(mesh.uvs, layout.grid_of(mesh.material), prop.variant)
    return PropMesh(
        mesh.material,
        mesh.uv_space,
        (mesh.positions * np.asarray(prop.scale)) @ rotation + prop.position,
        mesh.normals @ rotation,
        uvs,
        mesh.triangles,
    )


def in_cell(uvs: np.ndarray, grid: tuple[int, int], variant: int) -> np.ndarray:
    """Panel `uvs` (0 to 1) squeezed into atlas cell `variant` (wrapping) of a `grid`.

    Cells run row by row from the top left; a 1 by 1 grid leaves the UVs as they are.
    """
    columns, rows = grid
    if columns * rows == 1:
        return uvs
    cell = variant % (columns * rows)
    corner = np.array([cell % columns, cell // columns], dtype=np.float64)
    inner = CELL_INSET + uvs * (1.0 - 2.0 * CELL_INSET)
    return np.asarray((corner + inner) / np.array([columns, rows], dtype=np.float64))


def merge_props(
    props: list[PlacedProp],
    chunk_m: float,
    layout: UvLayout,
    extra: Sequence[tuple[str, float, PropMesh]] = (),
) -> list[PropsMesh]:
    """Every placed prop's high and low variants merged by group, chunk and material.

    `extra` holds meshes already in the kn5 frame as (group, track distance, mesh),
    such as contact shadows, merged by the same keys. Meshes come in order of first
    appearance; `chunk_m` is the chunk length along the track.
    """
    # Step 1: each instance's meshes in the kn5 frame, sorted into their merge keys.
    pieces: dict[tuple[str, int, str], list[PropMesh]] = {}
    cache: dict[tuple[str, bool], Model] = {}
    for prop in props:
        chunk = int(np.floor(prop.s / chunk_m))
        for model in variants(prop, cache):
            for mesh in model.meshes:
                key = (model.group, chunk, mesh.material)
                pieces.setdefault(key, []).append(placed_mesh(mesh, prop, layout))
    for group, s, mesh in extra:
        key = (group, int(np.floor(s / chunk_m)), mesh.material)
        pieces.setdefault(key, []).append(mesh)
    # Step 2: each key's pieces joined, split where the index limit would be passed.
    out = []
    for (group, chunk, material), meshes in pieces.items():
        name = NAME_FORMAT.format(group=group, chunk=chunk, material=material)
        for part, batch in enumerate(batches(meshes)):
            label = PART_FORMAT.format(name=name, part=part) if part else name
            out.append(joined(label, group, material, batch))
    return out


def batches(meshes: list[PropMesh], limit: int = MAX_MESH_VERTICES) -> list[list[PropMesh]]:
    """`meshes` in runs of at most `limit` vertices (a run holds one mesh at least)."""
    runs: list[list[PropMesh]] = [[]]
    count = 0
    for mesh in meshes:
        size = len(mesh.positions)
        if runs[-1] and count + size > limit:
            runs.append([])
            count = 0
        runs[-1].append(mesh)
        count += size
    return runs


def joined(name: str, group: str, material: str, meshes: list[PropMesh]) -> PropsMesh:
    """One mesh from `meshes`, each one's triangles shifted past the vertices before it."""
    offsets = np.cumsum([0] + [len(m.positions) for m in meshes[:-1]])
    return PropsMesh(
        name,
        group,
        material,
        np.concatenate([m.positions for m in meshes]),
        np.concatenate([m.normals for m in meshes]),
        np.concatenate([m.uvs for m in meshes]),
        np.concatenate([m.triangles + o for m, o in zip(meshes, offsets, strict=True)]),
    )
