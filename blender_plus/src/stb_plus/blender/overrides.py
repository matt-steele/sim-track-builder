"""The protected collection: hand edits kept across rebuilds, keyed by the kn5 node they replace.

A person edits a copy of a Game object (`protect` makes it) in the protected collection.
`capture` reads every copy as an `Override` before a rebuild empties the scene,
`restore` puts them back afterwards, and the build applies them to the freshly
composed models (`stb_plus.overrides.apply_overrides`), so the edit reaches the kn5
whatever the rebuild generated. Only the mesh is carried: vertex positions (moved by
edit mode or the object's own transform), faces, and the point attributes the object
holds (normals, UVs and tangents of vertices added by hand get defaults). The collection
never renders or bakes (`hide_render`), so a copy does not occlude the AO bake.
"""

from __future__ import annotations

from pathlib import Path

import bpy
import numpy as np

from stb_plus.blender.game import ATTRIBUTES, GAME, TRIANGLE, kn5_display_matrix, kn5_mesh
from stb_plus.blender.game_meshes import fan_corners, mesh_corners
from stb_plus.blender.game_read import POINT_WIDTH
from stb_plus.blender.objects import collection
from stb_plus.overrides import Override, OverrideKey, override_from_arrays
from stb_plus.scene import RECORD_KEY, split_vertices

COLLECTION = "STB overrides (protected)"
"""The collection a rebuild never empties: its objects are the person's edits."""
FILE_KEY, NODE_KEY = "stb_override_file", "stb_override_node"
"""Object properties naming the kn5 file and node an override replaces."""
LABEL = "override {file}/{node}"
"""An override object's name: readable, not a node name, so no scene mesh lends to it."""
IN_PLACE_TOLERANCE = 1e-6
"""Largest difference from the display matrix at which an override counts as unmoved."""


def protected_collection() -> bpy.types.Collection:
    """The protected collection, made if missing, never drawn into a render or a bake."""
    found = collection(COLLECTION)
    found.hide_render = True
    return found


def protect(source: bpy.types.Object) -> bpy.types.Object:
    """A copy of the Game mesh object `source` in the protected collection, ready to edit.

    Raises ValueError when `source` is not a Game mesh object, or its node is protected.
    """
    # Step 1: which kn5 file and node it is (the object's own name may carry a suffix).
    part = next((c for c in source.users_collection if RECORD_KEY in c), None)
    if source.type != "MESH" or RECORD_KEY not in source or part is None:
        raise ValueError(f"{source.name!r} is not a mesh object of the {GAME} collection")
    key = OverrideKey(str(part[RECORD_KEY]["file"]), str(source[RECORD_KEY]["name"]))
    label = LABEL.format(file=key.file, node=key.node)
    if label in bpy.data.objects:
        raise ValueError(f"{key.file}/{key.node} is already protected")
    # Step 2: its own copy of the mesh, in place, in the protected collection.
    copy = bpy.data.objects.new(label, source.data.copy())
    copy[FILE_KEY], copy[NODE_KEY] = key
    copy.matrix_world = source.matrix_world.copy()
    protected_collection().objects.link(copy)
    return copy


def read_override(obj: bpy.types.Object) -> Override:
    """The override an object holds: its mesh in the kn5 frame, whole."""
    data = obj.data
    count = len(data.vertices)
    # Step 1: positions, through the object's transform when it was moved as a whole.
    points = np.empty(count * 3, dtype=np.float32)
    data.vertices.foreach_get("co", points)
    shaped = points.reshape(-1, 3)
    into_kn5 = np.linalg.inv(np.array(kn5_display_matrix())) @ np.array(obj.matrix_world)
    if not np.allclose(into_kn5, np.eye(4), rtol=0.0, atol=IN_PLACE_TOLERANCE):
        shaped = (shaped @ into_kn5[:3, :3].T + into_kn5[:3, 3]).astype(np.float32)
    parts = {"position": shaped}
    # Step 2: the other vertex parts from their point attributes (zeros where absent).
    for part, name in ATTRIBUTES.items():
        found = data.attributes.get(name)
        values = np.zeros(count * POINT_WIDTH[part], dtype=np.float32)
        if found is not None and found.domain == "POINT":
            found.data.foreach_get("vector", values)
        parts[part] = values.reshape(count, -1)
    # Step 3: faces as triangles (a quad or n-gon is cut into a fan).
    totals, corners = mesh_corners(data)
    indices = corners if np.all(totals == TRIANGLE) else fan_corners(totals, corners)
    key = OverrideKey(str(obj[FILE_KEY]), str(obj[NODE_KEY]))
    return override_from_arrays(key, parts, indices)


def capture() -> tuple[list[Override], list[str]]:
    """Every override in the open file, and a problem for each object that cannot be one."""
    found = bpy.data.collections.get(COLLECTION)
    overrides: list[Override] = []
    problems: list[str] = []
    for obj in sorted(found.objects if found else [], key=lambda o: o.name):
        if obj.type != "MESH" or FILE_KEY not in obj or NODE_KEY not in obj:
            problems.append(f"{obj.name!r} in {COLLECTION} is not an override (no key)")
            continue
        try:
            overrides.append(read_override(obj))
        except ValueError as error:
            problems.append(str(error))
    return overrides, problems


def capture_from(path: Path) -> tuple[list[Override], list[str]]:
    """Opens the `.blend` at `path` and captures its overrides; none when it is not there."""
    if not path.is_file():
        return [], []
    try:
        bpy.ops.wm.open_mainfile(filepath=str(path))
    except RuntimeError as error:
        return [], [f"could not read the earlier {path.name} for its overrides: {error}"]
    return capture()


def restore(overrides: list[Override]) -> list[bpy.types.Object]:
    """Puts `overrides` back in the protected collection, in place over Game's display."""
    if not overrides:
        return []
    target = protected_collection()
    made = []
    for override in overrides:
        label = LABEL.format(file=override.key.file, node=override.key.node)
        faces = np.asarray(override.indices, dtype=np.int32)
        obj = bpy.data.objects.new(label, kn5_mesh(label, split_vertices(override.vertices), faces))
        obj[FILE_KEY], obj[NODE_KEY] = override.key
        obj.matrix_world = kn5_display_matrix()
        target.objects.link(obj)
        made.append(obj)
    return made
