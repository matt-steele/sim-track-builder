"""Visual regression check: cameras, flat colours, picture comparison and golden check.

Deterministic pictures need fixed cameras and one flat colour per object; the check
compares them with committed goldens. No Blender dependency.

Public entry point of the `visual` category. The pictures themselves are rendered by
`stb_plus.blender.snapshot` inside Blender (`scripts/blender/snapshot.sh`).
"""

from stb_plus.visual.check import (
    CheckOptions,
    CheckReport,
    check_pictures,
    main,
    update_goldens,
)
from stb_plus.visual.compare import Comparison, Tolerance, compare_images, diff_image
from stb_plus.visual.png_write import encode_png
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
    "CONTROL_HIDDEN_ROLES",
    "CONTROL_PREFIX",
    "PICTURE_SIZE",
    "CheckOptions",
    "CheckReport",
    "Comparison",
    "Tolerance",
    "View",
    "check_pictures",
    "colour_for",
    "compare_images",
    "diff_image",
    "drawn",
    "encode_png",
    "main",
    "update_goldens",
    "views_for",
]
