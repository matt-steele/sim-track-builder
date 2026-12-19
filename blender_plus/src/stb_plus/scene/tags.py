"""Semantic tags on every exported object, and the AC node name derived from them.

Each node of a kn5 in the Game collection carries `SemanticTags`: what the object is
(`role`), its physics surface and id, whether it is static or dynamic, its mass and its
LOD group. The AC node name is not stored separately: `ac_name` rebuilds it from the
tags (`<physics id><SURFACE KEY><label>` for a mesh with a surface, the label alone
otherwise), so the `.stbg` writers can read the same tags without parsing names.
No Blender dependency.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from typing import Any

from stb_plus.core import Node, classify_mesh
from stb_plus.core.naming import ROLE_MARKER, ROLE_PHYSICS, ROLE_VISUAL

ROLE_GROUP = "group"
"""Role of a node that draws nothing and is not a gameplay marker (a dummy or root)."""
ROLES = (ROLE_PHYSICS, ROLE_VISUAL, ROLE_MARKER, ROLE_GROUP)
"""Every role a tagged object can have."""
TAGS_KEY = "stb_tags"
"""ID property under which every Game object keeps its tags."""
NO_LOD_GROUP = ""
"""LOD group of a mesh drawn at every distance."""
STATIC_MASS = 0.0
"""Mass of a static object (kg); a dynamic one must be heavier."""
_FIELDS = ("role", "label", "surface", "physics_id", "dynamic", "mass", "lod_group")


@dataclass(frozen=True)
class SemanticTags:
    """What one exported object is, in the terms both writers need.

    `label` is the part of the name no tag explains (`_3` in `1ROAD_3`, the whole
    name of a visual mesh). `physics_id` is the leading number of a collision name
    (0 or None for graphics only).
    """

    role: str
    label: str
    surface: str | None = None
    physics_id: int | None = None
    dynamic: bool = False
    mass: float = STATIC_MASS
    lod_group: str = NO_LOD_GROUP


def validate(tags: SemanticTags) -> None:
    """Raises ValueError when the tags contradict each other."""
    if tags.role not in ROLES:
        raise ValueError(f"unknown role {tags.role!r}")
    if tags.role == ROLE_PHYSICS and (tags.surface is None or not tags.physics_id):
        raise ValueError("a physics object needs a surface and a physics id above 0")
    if tags.dynamic and tags.mass <= STATIC_MASS:
        raise ValueError("a dynamic object needs a mass above 0")
    if not tags.dynamic and tags.mass != STATIC_MASS:
        raise ValueError("a static object has no mass")


def ac_name(tags: SemanticTags) -> str:
    """The AC node name the tags give: id and surface key before the label, when set."""
    if tags.surface is None or tags.physics_id is None:
        return tags.label
    return f"{tags.physics_id}{tags.surface}{tags.label}"


def lod_group(node: Node) -> str:
    """The LOD group of a node: its visible distance range, empty when it has no limit."""
    mesh = node.mesh
    if mesh is None or (mesh.lod_in == 0 and mesh.lod_out == 0):
        return NO_LOD_GROUP
    return f"{mesh.lod_in:g}-{mesh.lod_out:g}"


def tags_from_node(node: Node, surface_keys: tuple[str, ...]) -> SemanticTags:
    """The tags a kn5 node's name and mesh give, such that `ac_name` returns its name.

    A name the tags cannot rebuild exactly (leading zeros, say) is kept whole as a
    visual label, so the export never renames anything.
    """
    # Step 1: the role and the id and surface the name says.
    named = classify_mesh(node.name, surface_keys)
    group = lod_group(node)
    if named.role == ROLE_MARKER:
        return SemanticTags(ROLE_MARKER, node.name, lod_group=group)
    role = ROLE_VISUAL if node.mesh is not None else ROLE_GROUP
    if named.role == ROLE_PHYSICS and node.mesh is not None:
        role = ROLE_PHYSICS
    # Step 2: the label is what follows the id and surface; keep the name whole if unsure.
    if named.surface is not None and named.physics_id is not None:
        prefix = f"{named.physics_id}{named.surface}"
        if node.name.startswith(prefix):
            return SemanticTags(
                role, node.name[len(prefix) :], named.surface, named.physics_id, lod_group=group
            )
    # why: a physics role needs a surface and id, which this name cannot give back.
    role = ROLE_VISUAL if role == ROLE_PHYSICS else role
    return SemanticTags(role, node.name, lod_group=group)


def tags_record(tags: SemanticTags) -> dict[str, Any]:
    """The tags as plain values an ID property holds (None fields are left out)."""
    values = {name: getattr(tags, name) for name in _FIELDS}
    return {key: value for key, value in values.items() if value is not None}


def tags_from_record(record: Mapping[str, Any]) -> SemanticTags:
    """The tags a record holds; raises ValueError for an unknown role or contradiction."""
    surface = record.get("surface")
    physics_id = record.get("physics_id")
    tags = SemanticTags(
        role=str(record["role"]),
        label=str(record["label"]),
        surface=None if surface is None else str(surface),
        physics_id=None if physics_id is None else int(physics_id),
        dynamic=bool(record.get("dynamic", False)),
        mass=float(record.get("mass", STATIC_MASS)),
        lod_group=str(record.get("lod_group", NO_LOD_GROUP)),
    )
    validate(tags)
    return tags
