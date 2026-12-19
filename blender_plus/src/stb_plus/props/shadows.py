"""Soft contact shadows under placed props, so they sit on the ground (T-60, FR-25).

A kn5 v6 vertex has no colour (no vertex AO), and the editor's ground meshes are
tiled and pass through unchanged, so their textures cannot carry a bake per prop.
So each prop gets a thin decal: a grid over its contact rectangle (the parts of
the model below `contactM`, clipped to each foot it stands on) grown by a margin,
draped over the probed ground and lifted a few centimetres. UVs run from the
texture's edge (u or v 0 or 1, clear) to its middle (0.5, darkest) over the
margin and stay at the middle inside, so one small symmetric texture shades any
rectangle with the same soft edge width, and its mips never read across the wrap.
A decal is left out, and counted, where ground is missing under it or any of it
would lie over a keep-out surface (the output check would fail it, rightly).
"""

from __future__ import annotations

import numpy as np

from stb_plus.library import CONTACT_SHADOW_PX, UV_PANEL, Model, PropMesh
from stb_plus.props.fit import Footprint
from stb_plus.props.meshes import UvLayout, placed_mesh, variants
from stb_plus.props.placed import PlacedProp
from stb_plus.props.settings import ShadowRule
from stb_plus.scatter import Site

EDGE_UV = 0.5 / CONTACT_SHADOW_PX
"""UV of the decal's outer edge: half a texel in, so filtering never reads across the wrap."""
MIDDLE_UV = 0.5
"""UV of the decal's core: the texture's darkest middle."""


ShadowPiece = tuple[str, float, PropMesh]
"""One prop's contact shadow in the kn5 frame: its kn5 group, track distance and mesh."""
SKIPPED = "contact_shadow"
"""Key the left-out decals are counted under in the placement's skipped counts."""


def contact_box(model: Model, contact_m: float) -> Footprint | None:
    """Plan bounds of the model's vertices up to `contact_m` high; None if nothing is that low."""
    points = np.vstack([m.positions for m in model.meshes])
    low = points[points[:, 1] <= contact_m]
    if not len(low):
        return None
    return Footprint(
        float(low[:, 0].min()),
        float(low[:, 0].max()),
        float(low[:, 2].min()),
        float(low[:, 2].max()),
    )


def contacts(prop: PlacedProp, model: Model, rule: ShadowRule) -> list[Footprint]:
    """The rectangles `prop` touches the ground with: each foot clipped to the low parts."""
    box = contact_box(model, rule.contact_m)
    if box is None:
        return []
    out = []
    for foot in tuple(unstretched(f, prop.scale) for f in prop.feet) or (box,):
        clipped = Footprint(
            max(foot.min_x, box.min_x),
            min(foot.max_x, box.max_x),
            max(foot.min_z, box.min_z),
            min(foot.max_z, box.max_z),
        )
        if clipped.min_x < clipped.max_x and clipped.min_z < clipped.max_z:
            out.append(clipped)
    return out


def unstretched(foot: Footprint, scale: tuple[float, float, float]) -> Footprint:
    """`foot` (in the stretched prop's frame) back in the library model's own frame."""
    sx, _, sz = scale
    return Footprint(foot.min_x / sx, foot.max_x / sx, foot.min_z / sz, foot.max_z / sz)


def axis(low: float, high: float, margin: float, step_m: float) -> tuple[np.ndarray, np.ndarray]:
    """(coordinates, UVs) along one side: outer edge, core at most `step_m` apart, outer edge."""
    inner = np.linspace(low, high, int(np.ceil((high - low) / step_m)) + 1)
    coords = np.concatenate([[low - margin], inner, [high + margin]])
    uvs = np.concatenate([[EDGE_UV], np.full(len(inner), MIDDLE_UV), [1.0 - EDGE_UV]])
    return coords, uvs


def decal(contact: Footprint, rule: ShadowRule) -> PropMesh:
    """The flat shadow grid of one contact rectangle in the prop's frame (y 0, facing up)."""
    # Step 1: the margin grows with the contact's size, within the rule's limits.
    side = min(contact.max_x - contact.min_x, contact.max_z - contact.min_z)
    margin = float(np.clip(rule.margin_ratio * side, rule.min_margin_m, rule.max_margin_m))
    xs, us = axis(contact.min_x, contact.max_x, margin, rule.step_m)
    zs, vs = axis(contact.min_z, contact.max_z, margin, rule.step_m)
    # Step 2: grid vertices and two upward triangles per cell ((b - a) x (c - a) is +y).
    gx, gz = np.meshgrid(xs, zs)
    gu, gv = np.meshgrid(us, vs)
    positions = np.c_[gx.ravel(), np.zeros(gx.size), gz.ravel()]
    columns = len(xs)
    corner = (np.arange(len(zs) - 1)[:, None] * columns + np.arange(columns - 1)[None, :]).ravel()
    a, b, c, d = corner, corner + 1, corner + columns + 1, corner + columns
    triangles = np.concatenate([np.c_[a, c, b], np.c_[a, d, c]])
    normals = np.tile([0.0, 1.0, 0.0], (len(positions), 1))
    return PropMesh(
        rule.material, UV_PANEL, positions, normals, np.c_[gu.ravel(), gv.ravel()], triangles
    )


def draped(mesh: PropMesh, site: Site, lift_m: float) -> PropMesh | None:
    """`mesh` with every vertex on the probed ground plus `lift_m`; None where it may not lie.

    None when a vertex finds no ground, or a vertex or triangle centre lies over keep-out.
    """
    x, z = mesh.positions[:, 0], mesh.positions[:, 2]
    ground = site.ground.probe(x, z).height
    centres = mesh.positions[mesh.triangles].mean(axis=1)
    over_x, over_z = np.r_[x, centres[:, 0]], np.r_[z, centres[:, 2]]
    if not np.isfinite(ground).all() or site.keepout.probe(over_x, over_z).hit.any():
        return None
    positions = mesh.positions.copy()
    positions[:, 1] = ground + lift_m
    return PropMesh(mesh.material, mesh.uv_space, positions, mesh.normals, mesh.uvs, mesh.triangles)


def contact_shadows(
    props: list[PlacedProp], site: Site, rule: ShadowRule
) -> tuple[list[ShadowPiece], int]:
    """(each prop's contact shadows in its high variant's group, decals left out)."""
    pieces: list[ShadowPiece] = []
    skipped = 0
    cache: dict[tuple[str, bool], Model] = {}
    layout = UvLayout(lambda _: 1.0)
    for prop in props:
        # Step 1: the contacts of the high variant, which is what stands near the camera.
        model = variants(prop, cache)[0]
        for contact in contacts(prop, model, rule):
            # Step 2: turned and moved like the prop, then draped over the ground.
            mesh = draped(placed_mesh(decal(contact, rule), prop, layout), site, rule.lift_m)
            if mesh is None:
                skipped += 1
                continue
            pieces.append((model.group, prop.s, mesh))
    return pieces, skipped
