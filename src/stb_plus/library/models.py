"""The library's own-work models by name, with their kn5 groups and an OBJ export.

Each model builds a high- and a low-detail variant from code (no files ship). The
presets stage sets LOD distances per top-level kn5 group (`polish_*`), so each model
names the group its high variant goes in; the low variant goes in the same group
with `LOW_SUFFIX`, so one preset row per group drives the swap.
"""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass

import numpy as np

from stb_plus.library.mesh import PropMesh
from stb_plus.library.props_structures import grandstand, light_pole, start_gantry
from stb_plus.library.props_track import cone, distance_board, hoarding, marshal_post, tecpro_run

PROPS_GROUP = "polish_props"
"""kn5 group of small trackside furniture (seen up close, culled early)."""
STRUCTURES_GROUP = "polish_structures"
"""kn5 group of large structures (seen from far away)."""
LOW_SUFFIX = "_lod1"
"""Appended to a model's group for its low-detail variant."""
DISTANCES_M = (300, 200, 100, 50)
"""Distance boards in the library, metres before the braking point."""


@dataclass(frozen=True)
class ModelSpec:
    """One library model: what it is, its kn5 group and how to build a variant."""

    name: str
    description: str
    group: str
    build: Callable[[bool], list[PropMesh]]


@dataclass(frozen=True)
class Model:
    """A built model variant: its name, kn5 group and one mesh per material."""

    name: str
    group: str
    meshes: tuple[PropMesh, ...]

    @property
    def triangle_count(self) -> int:
        """Triangles over all meshes."""
        return sum(m.triangle_count for m in self.meshes)

    @property
    def materials(self) -> tuple[str, ...]:
        """Catalogue material ids the model draws with, in mesh order."""
        return tuple(m.material for m in self.meshes)

    def bounds(self) -> tuple[np.ndarray, np.ndarray]:
        """(lowest, highest) corner of the model's bounding box, metres."""
        points = np.vstack([m.positions for m in self.meshes])
        return points.min(axis=0), points.max(axis=0)


def _distance(metres: int) -> Callable[[bool], list[PropMesh]]:
    """A builder for the distance board of `metres`."""
    return lambda low: distance_board(metres, low)


_SPECS = (
    ModelSpec(
        "marshal_post", "Marshal post: roof, number board, light panel.", PROPS_GROUP, marshal_post
    ),
    *(
        ModelSpec(f"distance_board_{m}", f"{m} m braking board.", PROPS_GROUP, _distance(m))
        for m in DISTANCES_M
    ),
    ModelSpec("hoarding", "6 m advertising hoarding.", PROPS_GROUP, lambda low: hoarding(low=low)),
    ModelSpec("cone", "Traffic cone with a white band.", PROPS_GROUP, cone),
    ModelSpec("tecpro_run", "Eight Tecpro blocks.", PROPS_GROUP, lambda low: tecpro_run(low=low)),
    ModelSpec("light_pole", "14 m light and camera pole.", STRUCTURES_GROUP, light_pole),
    ModelSpec(
        "start_gantry",
        "Start gantry, five light columns.",
        STRUCTURES_GROUP,
        lambda low: start_gantry(low=low),
    ),
    ModelSpec(
        "grandstand",
        "Covered grandstand module.",
        STRUCTURES_GROUP,
        lambda low: grandstand(low=low),
    ),
)
MODELS: dict[str, ModelSpec] = {spec.name: spec for spec in _SPECS}
"""Every library model by name."""


def build_model(name: str, low: bool = False) -> Model:
    """The high (or, with `low`, the low-detail) variant of model `name`.

    Raises KeyError naming the known models for an unknown name.
    """
    spec = MODELS.get(name)
    if spec is None:
        raise KeyError(f"no library model {name!r}; known: {sorted(MODELS)}")
    group = spec.group + (LOW_SUFFIX if low else "")
    return Model(name, group, tuple(spec.build(low)))


def build_gantry(span_m: float, low: bool = False, drop_m: float = 0.0) -> Model:
    """The start gantry fitted over a track `span_m` wide (columns just outside it).

    Its columns reach `drop_m` below its base, to a leg standing lower than the road.
    """
    spec = MODELS["start_gantry"]
    group = spec.group + (LOW_SUFFIX if low else "")
    return Model(spec.name, group, tuple(start_gantry(span_m, low, drop_m)))


def to_obj(model: Model) -> str:
    """Wavefront OBJ text of `model` in Blender's frame (Z up), one object per material.

    For looking at a model in any 3D tool; kn5 export stays the build's job.
    """
    lines = [f"# {model.name} ({model.group}), stb-plus asset library"]
    offset = 1
    for mesh in model.meshes:
        # Step 1: kn5 (x, y, z) is Blender (x, -z, y); v flips because OBJ's v grows upward.
        lines.append(f"o {model.name}_{mesh.material}")
        lines.append(f"usemtl {mesh.material}")
        lines += [f"v {x:.4f} {-z:.4f} {y:.4f}" for x, y, z in mesh.positions]
        lines += [f"vt {u:.4f} {-v:.4f}" for u, v in mesh.uvs]
        lines += [f"vn {x:.4f} {-z:.4f} {y:.4f}" for x, y, z in mesh.normals]
        lines += [
            "f " + " ".join(f"{i + offset}/{i + offset}/{i + offset}" for i in tri)
            for tri in mesh.triangles
        ]
        offset += len(mesh.positions)
    return "\n".join(lines) + "\n"
