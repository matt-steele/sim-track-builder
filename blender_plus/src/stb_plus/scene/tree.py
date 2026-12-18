"""The kn5 node tree as a flat list with parents, and node heads as records, both ways.

Blender keeps the tree as object parents; it keeps no order among an object's
children, so each node's record carries its place among its siblings (`order`).
"""

from __future__ import annotations

from collections.abc import Hashable, Sequence
from dataclasses import dataclass, replace

import numpy as np

from stb_plus.core import Mesh, Node
from stb_plus.scene.records import Record

MATRIX_SHAPE = (4, 4)
"""Shape of a dummy node's transform."""
Children = dict[Hashable | None, list[tuple[int, Hashable]]]
"""(order, key) of each node's children, by parent key."""


@dataclass(frozen=True)
class FlatNode:
    """One node without its children, its parent's position in the list and its sibling order."""

    node: Node
    parent: int | None
    order: int


def flat_nodes(root: Node) -> list[FlatNode]:
    """Every node under `root`, depth first, parents before children; the root has no parent."""
    out: list[FlatNode] = []
    pending: list[tuple[Node, int | None, int]] = [(root, None, 0)]
    while pending:
        node, parent, order = pending.pop()
        index = len(out)
        out.append(FlatNode(replace(node, children=()), parent, order))
        # why: reversed, so the first child is popped (and listed) first.
        pending.extend((child, index, at) for at, child in reversed(list(enumerate(node.children))))
    return out


def node_record(node: Node, order: int) -> Record:
    """A node's head: name, kind, active flag, sibling order and (dummies) its 16 floats."""
    matrix = [] if node.matrix is None else [float(v) for v in np.asarray(node.matrix).ravel()]
    return {
        "name": node.name,
        "kind": node.kind,
        "active": node.active,
        "order": order,
        "matrix": matrix,
    }


def node_from_record(record: Record, mesh: Mesh | None) -> Node:
    """The childless node a record (and, for a mesh node, its mesh) describes."""
    values = list(record["matrix"])
    matrix = np.asarray(values, dtype=np.float32).reshape(MATRIX_SHAPE) if values else None
    return Node(
        kind=int(record["kind"]),
        name=str(record["name"]),
        active=bool(record["active"]),
        matrix=matrix,
        mesh=mesh,
    )


def tree(nodes: Sequence[tuple[Hashable, Hashable | None, int, Node]]) -> Node:
    """The tree of (key, parent key, order, childless node) entries; returns its root.

    Children follow their `order`. Raises ValueError unless exactly one entry has no
    parent, every parent key names an entry, and every entry hangs from that root.
    """
    # Step 1: children by parent, the one root, and every parent known.
    children: Children = {}
    roots = [key for key, parent, _, _ in nodes if parent is None]
    if len(roots) != 1:
        raise ValueError(f"a kn5 tree has one root, not {len(roots)}")
    by_key = {key: node for key, _, _, node in nodes}
    for key, parent, order, _ in nodes:
        if parent is not None and parent not in by_key:
            raise ValueError(f"node {key!r} hangs from {parent!r}, which is not in the tree")
        children.setdefault(parent, []).append((order, key))
    # Step 2: build bottom up from the root, refusing what it cannot reach.
    seen: set[Hashable] = set()
    root = _built(roots[0], by_key, children, seen)
    if len(seen) != len(by_key):
        raise ValueError(f"{len(by_key) - len(seen)} nodes do not hang from the root")
    return root


def _built(
    key: Hashable, by_key: dict[Hashable, Node], children: Children, seen: set[Hashable]
) -> Node:
    """The node `key` with its children (sorted by order, stably) built under it."""
    seen.add(key)
    ordered = sorted(children.get(key, []), key=lambda entry: entry[0])
    kids = tuple(_built(k, by_key, children, seen) for _, k in ordered)
    return replace(by_key[key], children=kids)
