"""Applying overrides to freshly composed kn5 models, and what became of each (TP-FR-37).

`apply_overrides` runs between composing the models and realising them in Game, so a
hand edit replaces the generated mesh whatever the rebuild made. An override that finds
no node (its element was removed in the editor) is reported as orphaned and kept for
the person to move or delete; one that names a physics mesh is refused, because physics
passes through unchanged (hard rule 3) and the export check would fail it anyway.
"""

from __future__ import annotations

from collections.abc import Iterable, Sequence
from dataclasses import dataclass, field, replace

from stb_plus.build import bounding_sphere
from stb_plus.core import BUILTIN_SURFACES, ROLE_PHYSICS, Kn5, Node, classify_mesh
from stb_plus.overrides.records import Override, OverrideKey

REFUSED_PHYSICS = "is a physics mesh, which passes through unchanged"
"""Why an override of a physics mesh is refused (hard rule 3)."""
NODE_MISSING = "names a node the rebuild did not make"
"""Why an override is orphaned: its element no longer exists."""
REPEATED = "repeats the key of an earlier override"
"""Why a second override of one node is refused."""
NODE_NOT_MESH = "names a node that is not a mesh"
"""Why an override of a dummy is refused."""


@dataclass(frozen=True)
class AppliedOverrides:
    """The models after their overrides, and what each override did."""

    models: list[tuple[str, Kn5]]
    applied: list[OverrideKey] = field(default_factory=list)
    orphaned: list[OverrideKey] = field(default_factory=list)
    """Overrides whose node the rebuild did not make: kept, reported, not a failure."""
    problems: list[str] = field(default_factory=list)
    """One sentence per refused override (physics, a dummy, a repeated key): a failure."""

    def as_dict(self) -> dict[str, object]:
        """The build report's part: the keys applied and the problems."""
        return {
            "applied": [f"{key.file}/{key.node}" for key in self.applied],
            "orphaned": [f"{key.file}/{key.node}" for key in self.orphaned],
            "problems": list(self.problems),
        }


def apply_overrides(
    models: Sequence[tuple[str, Kn5]],
    overrides: Iterable[Override],
    surface_keys: tuple[str, ...] = BUILTIN_SURFACES,
) -> AppliedOverrides:
    """`models` with each override's mesh in place of its node's; refused ones reported.

    `surface_keys` are the track's surface keys (to tell physics meshes by their names).
    """
    # Step 1: one pass per override, replacing the node's mesh in its file's tree.
    done = list(models)
    result = AppliedOverrides(done)
    seen: set[OverrideKey] = set()
    for override in overrides:
        key = override.key
        at = next((i for i, (file, _) in enumerate(done) if file == key.file), None)
        reason = _refusal(None if at is None else done[at][1].root, key.node, surface_keys)
        if key in seen:
            result.problems.append(f"override {key.file}/{key.node} {REPEATED}")
        elif reason == NODE_MISSING or at is None:
            result.orphaned.append(key)
        elif reason is not None:
            result.problems.append(f"override {key.file}/{key.node} {reason}")
        else:
            file, kn5 = done[at]
            done[at] = (file, replace(kn5, root=_replaced(kn5.root, override)))
            result.applied.append(key)
        seen.add(key)
    return result


def _refusal(root: Node | None, name: str, surface_keys: tuple[str, ...]) -> str | None:
    """Why an override of node `name` in the tree `root` cannot apply; None when it can."""
    if classify_mesh(name, surface_keys).role == ROLE_PHYSICS:
        return REFUSED_PHYSICS
    if root is None or not _has_node(root, name):
        return NODE_MISSING
    return None if _has_mesh(root, name) else NODE_NOT_MESH


def element_of(node: str, element_ids: Iterable[str]) -> str:
    """The editor element a generated node was made for ('' if none): the longest id in its name.

    Edge meshes are named `polish_<kind>_<element>_<part><index>`, so the id sits
    between underscores; the longest match wins so `k1` does not claim `k10`'s mesh.
    """
    matches = [e for e in element_ids if e and f"_{e}_" in node]
    return max(matches, key=len, default="")


def _has_node(node: Node, name: str) -> bool:
    """Whether a node called `name` is in the tree."""
    return node.name == name or any(_has_node(child, name) for child in node.children)


def _has_mesh(node: Node, name: str) -> bool:
    """Whether a mesh node called `name` is in the tree."""
    if node.name == name and node.mesh is not None:
        return True
    return any(_has_mesh(child, name) for child in node.children)


def _replaced(node: Node, override: Override) -> Node:
    """The tree with the override's mesh in the node it names (every other node as it was)."""
    children = tuple(_replaced(child, override) for child in node.children)
    if node.name != override.key.node or node.mesh is None:
        return replace(node, children=children)
    mesh = replace(
        node.mesh,
        vertices=override.vertices,
        indices=override.indices,
        sphere=bounding_sphere(override.vertices[:, 0:3]),
    )
    return replace(node, mesh=mesh, children=children)


def overridden_nodes(report: dict[str, object]) -> frozenset[str]:
    """The node names an `AppliedOverrides.as_dict()` report applied (exempt from the check)."""
    # Step 1: each applied entry is "<file>/<node>"; the node is what follows the last slash.
    applied = report.get("applied", [])
    return frozenset(str(entry).rsplit("/", 1)[-1] for entry in applied)  # type: ignore[attr-defined]
