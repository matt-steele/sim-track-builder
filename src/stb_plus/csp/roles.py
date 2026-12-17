"""Material roles for CSP: what each kn5 material draws, read from its meshes' names.

A material's role (asphalt, grass, kerb, ...) decides which CSP lists it goes in. It
comes from the meshes that use it, not from the material's own name, which the
editor may change: a physics mesh says its surface key (`1GRASS3` is grass), a
visual mesh starts with a word (`TREES_4`, `MARKS1`), and the caller may name
visual meshes of its own by prefix (`polish_road_007` draws road).
"""

from __future__ import annotations

import re
from collections import defaultdict
from collections.abc import Iterable, Mapping

from stb_plus.core import BUILTIN_SURFACES, Kn5, Node, TrackPackage, classify_mesh

ASPHALT, PAVED, KERB, GRASS, LOOSE, WALL, LINES = (
    "asphalt",
    "paved",
    "kerb",
    "grass",
    "loose",
    "wall",
    "lines",
)
"""Roles a material can have."""
CLASS_ROLES: Mapping[str, str] = {
    "ROAD": ASPHALT,
    "PIT": ASPHALT,
    "RUNOFF": PAVED,
    "KERB": KERB,
    "GRASS": GRASS,
    "SAND": LOOSE,
    "GRAVEL": LOOSE,
    "WALL": WALL,
    "BRIDGE": WALL,
    "MARKS": LINES,
}
"""Role of each mesh class: a surface key, or the word a visual mesh's name starts
with. The editor's paved run-off is `RUNOFF`; its painted lines are `MARKS<n>`; its
pit lane bridges (`BRIDGE<n>`, visual, drawn in the walls' concrete) are smooth
concrete like the walls. Classes not listed (trees, markers) give no role."""
NO_ROLE = ""
"""Placeholder for a mesh whose class gives no role."""
ROLE_MARKER = "marker"
"""`classify_mesh` role of a gameplay marker mesh (`AC_*`)."""
SURFACE_KEY = "KEY"
"""Key naming the surface in each `data/surfaces.ini` section."""
_LEADING_WORD = re.compile(r"^\d*([A-Za-z]+)")


def surface_keys(package: TrackPackage) -> tuple[str, ...]:
    """The surface keys the package knows: its `surfaces.ini` keys plus AC1's built-ins."""
    keys = tuple(s.values[SURFACE_KEY] for s in package.surfaces if SURFACE_KEY in s.values)
    return keys + BUILTIN_SURFACES


def mesh_class(name: str, keys: tuple[str, ...], aliases: Mapping[str, str]) -> str | None:
    """The class of a mesh named `name`, or None when the name says nothing.

    In order: the surface key of a mesh named `<digits><KEY>...` (from `keys`), the
    class of the first alias prefix (in `aliases`) that starts the name, then the
    leading word of the name in upper case. Gameplay markers (`AC_*`) have no class.
    """
    # Step 1: a surface key wins, whether or not the mesh is physical (`0ROAD`).
    named = classify_mesh(name, keys)
    if named.role == ROLE_MARKER:
        return None
    if named.surface is not None:
        return named.surface
    # Step 2: the caller's own visual meshes, then the name's leading word.
    for prefix, alias in aliases.items():
        if name.startswith(prefix):
            return alias
    match = _LEADING_WORD.match(name)
    return match.group(1).upper() if match else None


def material_roles(
    kn5s: Iterable[Kn5], keys: tuple[str, ...], aliases: Mapping[str, str]
) -> dict[str, str]:
    """The role of each material name used by a mesh in `kn5s`, sorted by name.

    A material whose meshes give two different roles is left out: listing it under
    both (say as grass and as road) would be wrong for one of them. So is a material
    any of whose meshes give no role (grass on a material trees use too would grow
    grass on the trees). `aliases` maps a visual mesh name prefix to a class.
    """
    # Step 1: every role each material's meshes give, across all the models.
    found: dict[str, set[str]] = defaultdict(set)
    for kn5 in kn5s:
        for node, _ in kn5.root.walk():
            material = _drawn_material(node, kn5)
            if material is None:
                continue
            role = CLASS_ROLES.get(mesh_class(node.name, keys, aliases) or "")
            found[material].add(role or NO_ROLE)
    # Step 2: keep the materials with exactly one role.
    return {
        name: next(iter(roles))
        for name, roles in sorted(found.items())
        if len(roles) == 1 and NO_ROLE not in roles
    }


def _drawn_material(node: Node, kn5: Kn5) -> str | None:
    """The material `node` draws with; None for a non-mesh, bad id or marker.

    Markers (`AC_*`) are never drawn in game, so they say nothing about the look of
    the material they happen to use.
    """
    mesh = node.mesh
    if mesh is None or not 0 <= mesh.material_id < len(kn5.materials):
        return None
    if classify_mesh(node.name, ()).role == ROLE_MARKER:
        return None
    return kn5.materials[mesh.material_id].name
