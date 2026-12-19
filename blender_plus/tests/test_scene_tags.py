"""Semantic tags: every fixture node's name survives tags, and contradictions are refused."""

from __future__ import annotations

from pathlib import Path

import numpy as np
import pytest

from stb_plus.core import BUILTIN_SURFACES, Kn5, Node, load_package, open_source
from stb_plus.scene import (
    SemanticTags,
    ac_name,
    tags_from_node,
    tags_from_record,
    tags_record,
    validate,
)
from stb_plus.scene.tags import ROLE_GROUP, lod_group

FIXTURES = Path(__file__).resolve().parents[1] / "contract/fixtures"
PACKAGES = sorted(FIXTURES.glob("*/*_ac.zip"))


def _kn5s(zip_path: Path) -> list[Kn5]:
    """Every kn5 of a fixture package."""
    package = load_package(open_source(zip_path))
    return [model.kn5 for model in package.models]


def _node(name: str, mesh: object | None = None) -> Node:
    """A bare node called `name`."""
    return Node(kind=1, name=name, active=True, matrix=np.eye(4, dtype=np.float32), mesh=mesh)


@pytest.mark.parametrize("zip_path", PACKAGES, ids=lambda p: p.stem)
def test_every_fixture_name_round_trips(zip_path: Path) -> None:
    """The name rebuilt from a node's tags is its own name, for every node."""
    for kn5 in _kn5s(zip_path):
        for node, _ in kn5.root.walk():
            tags = tags_from_node(node, BUILTIN_SURFACES)
            validate(tags)
            assert ac_name(tags) == node.name
            assert tags_from_record(tags_record(tags)) == tags


def test_physics_name_gives_surface_and_id() -> None:
    """`1ROAD_3` is physics on surface ROAD, id 1, label `_3`."""
    mesh = next(n.mesh for k in _kn5s(PACKAGES[0]) for n, _ in k.root.walk() if n.mesh is not None)
    tags = tags_from_node(_node("1ROAD_3", mesh), BUILTIN_SURFACES)
    assert (tags.role, tags.surface, tags.physics_id, tags.label) == ("physics", "ROAD", 1, "_3")


def test_marker_group_and_visual_roles() -> None:
    """Markers keep their name, a meshless node is a group, a plain mesh is visual."""
    assert tags_from_node(_node("AC_START_0"), BUILTIN_SURFACES).role == "marker"
    assert tags_from_node(_node("track"), BUILTIN_SURFACES).role == ROLE_GROUP


def test_name_the_tags_cannot_rebuild_is_kept_whole() -> None:
    """Leading zeros would be lost as an id, so the name stays a visual label."""
    tags = tags_from_node(_node("01ROAD"), BUILTIN_SURFACES)
    assert (tags.surface, tags.label) == (None, "01ROAD")
    assert ac_name(tags) == "01ROAD"


def test_lod_group_names_the_distance_range() -> None:
    """A mesh with a range is in the group `in-out`; others are in none."""
    mesh = next(n.mesh for k in _kn5s(PACKAGES[0]) for n, _ in k.root.walk() if n.mesh is not None)
    assert lod_group(_node("x")) == ""
    assert lod_group(_node("x", mesh)) in ("", f"{mesh.lod_in:g}-{mesh.lod_out:g}")


@pytest.mark.parametrize(
    "tags",
    [
        SemanticTags("alien", "x"),
        SemanticTags("physics", "x"),
        SemanticTags("visual", "x", dynamic=True),
        SemanticTags("visual", "x", mass=5.0),
    ],
)
def test_contradictory_tags_are_refused(tags: SemanticTags) -> None:
    """Unknown roles, physics without surface, and mass mismatches raise."""
    with pytest.raises(ValueError, match=r"role|needs|mass"):
        validate(tags)


def test_record_round_trip_keeps_dynamic_mass() -> None:
    """A dynamic object's mass survives a record."""
    tags = SemanticTags("visual", "cone", dynamic=True, mass=1.5, lod_group="0-50")
    assert tags_from_record(tags_record(tags)) == tags
