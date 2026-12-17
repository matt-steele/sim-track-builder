"""Deterministic pictures of a built `.blend` for the visual regression check.

Workbench engine, flat lighting, one colour per object from its role tags, no
anti-aliasing, fixed size: the same scene gives the same pixels on every run under
software GL. Cameras come from the document (`stb_plus.visual.views_for`). One extra
picture, `control_<first view>.png`, hides the road and its edges: the check must
reject it, which proves the comparison can see a missing road.
"""

from __future__ import annotations

import json
from collections.abc import Iterable
from pathlib import Path
from typing import Any

import bpy
from mathutils import Vector

from stb_plus.visual import (
    BACKGROUND,
    CONTROL_HIDDEN_ROLES,
    CONTROL_PREFIX,
    PICTURE_SIZE,
    View,
    colour_for,
    drawn,
    views_for,
)

CAMERA_NAME = "stb_snapshot_camera"
"""Name of the camera object the snapshot adds."""
CLIP_END_M = 50000.0
"""Far clip distance: the aerial camera sits high above the track."""
TAG_PREFIX = "stb_"
"""Custom properties that hold an object's role tags."""


def snapshot(document_path: Path, out_dir: Path) -> list[Path]:
    """Renders every view of the open scene into `out_dir`; returns the files written."""
    document = json.loads(document_path.read_text(encoding="utf-8"))
    views = views_for(document)
    scene = bpy.context.scene
    _flat_look(scene)
    _colour_objects(scene.objects)
    camera = make_camera(scene)
    out_dir.mkdir(parents=True, exist_ok=True)
    written = [_render(scene, camera, view, out_dir / f"{view.name}.png") for view in views]
    # The deliberately wrong picture: the first view with the road and its edges hidden.
    hidden = [o for o in scene.objects if o.get("stb_role") in CONTROL_HIDDEN_ROLES]
    for obj in hidden:
        obj.hide_render = True
    control = views[0]
    written.append(_render(scene, camera, control, out_dir / f"{CONTROL_PREFIX}{control.name}.png"))
    for obj in hidden:
        obj.hide_render = False
    return written


def _flat_look(scene: Any) -> None:
    """Workbench, flat object colours, no AA, fixed size, plain background, no colour grading."""
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.render.resolution_x, scene.render.resolution_y = PICTURE_SIZE
    scene.render.resolution_percentage = 100
    scene.render.film_transparent = False
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGB"
    scene.display.render_aa = "OFF"
    shading = scene.display.shading
    shading.light = "FLAT"
    shading.color_type = "OBJECT"
    shading.show_shadows = False
    shading.show_cavity = False
    shading.show_object_outline = False
    scene.view_settings.view_transform = "Standard"
    scene.view_settings.look = "None"
    if scene.world is None:
        scene.world = bpy.data.worlds.new("stb_snapshot_world")
    scene.world.color = BACKGROUND


def _colour_objects(objects: Iterable[Any]) -> None:
    """Gives every mesh object its flat colour from its `stb_*` tags; hides covered physics."""
    for obj in objects:
        if obj.type != "MESH":
            continue
        # why: Blender ID properties are not a dict; keys() is their documented listing.
        tags = {key: obj[key] for key in obj.keys() if key.startswith(TAG_PREFIX)}  # noqa: SIM118
        obj.color = (*colour_for(tags), 1.0)
        obj.hide_render = not drawn(tags)


def make_camera(scene: Any) -> Any:
    """A camera object for the snapshots, made the scene's camera."""
    data = bpy.data.cameras.new(CAMERA_NAME)
    data.clip_end = CLIP_END_M
    camera = bpy.data.objects.new(CAMERA_NAME, data)
    scene.collection.objects.link(camera)
    scene.camera = camera
    return camera


def _render(scene: Any, camera: Any, view: View, path: Path) -> Path:
    """Points `camera` as `view` says, renders, and writes the picture to `path`."""
    point_camera(camera, view)
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)
    return path


def point_camera(camera: Any, view: View) -> None:
    """Places `camera` at `view`'s eye, looking at its target, with its lens or frame."""
    eye, target = Vector(view.eye), Vector(view.target)
    camera.location = eye
    # why: '-Z' looks along the view and 'Y' keeps north up even looking straight down.
    camera.rotation_euler = (target - eye).to_track_quat("-Z", "Y").to_euler()
    if view.ortho_m is None:
        camera.data.type = "PERSP"
        camera.data.lens = view.lens_mm
    else:
        camera.data.type = "ORTHO"
        camera.data.ortho_scale = view.ortho_m
