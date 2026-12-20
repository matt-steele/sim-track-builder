"""Visual regression check: cameras, flat colours, picture comparison and the base-build check.

Deterministic pictures need fixed cameras and one flat colour per object; the check
compares them with the pictures of the base build. No Blender dependency.

Public entry point of the `visual` category. The pictures themselves are rendered by
`stb_plus.blender.snapshot` inside Blender (`scripts/blender/snapshot.sh`). The
textured previews of a package (`stb_plus.blender.preview`) take their meshes and
materials from `kn5_preview`.
"""

from stb_plus.core import encode_png
from stb_plus.visual.check import (
    CheckOptions,
    CheckReport,
    check_pictures,
    main,
)
from stb_plus.visual.compare import Comparison, Tolerance, compare_images, diff_image
from stb_plus.visual.kn5_preview import (
    BLEND,
    CLIP,
    DETAIL,
    MULTILAYER,
    OPAQUE,
    PLAIN,
    PreviewMaterial,
    PreviewMesh,
    is_colour_sampler,
    preview_material,
    preview_meshes,
)
from stb_plus.visual.views import (
    BACKGROUND,
    CONTROL_HIDDEN_ROLES,
    CONTROL_PREFIX,
    PICTURE_SIZE,
    View,
    colour_for,
    drawn,
    views_for,
)

__all__ = [
    "BACKGROUND",
    "BLEND",
    "CLIP",
    "CONTROL_HIDDEN_ROLES",
    "CONTROL_PREFIX",
    "DETAIL",
    "MULTILAYER",
    "OPAQUE",
    "PICTURE_SIZE",
    "PLAIN",
    "CheckOptions",
    "CheckReport",
    "Comparison",
    "PreviewMaterial",
    "PreviewMesh",
    "Tolerance",
    "View",
    "check_pictures",
    "colour_for",
    "compare_images",
    "diff_image",
    "drawn",
    "encode_png",
    "is_colour_sampler",
    "main",
    "preview_material",
    "preview_meshes",
    "views_for",
]
