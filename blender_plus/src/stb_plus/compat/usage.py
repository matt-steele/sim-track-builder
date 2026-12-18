"""What a track package asks of its loader, read from the package itself (FR-14).

The summary lists only what a profile can refuse: kn5 versions, shaders (with the
materials that use them), how many UV sets those shaders need, the largest texture, vertex colours,
meshes with LOD distances, the models `models.ini` lists, and files under
`extension/`. It is read from the written package, so it checks the consequence
(what the loader will be handed), not the code that produced it.
"""

from __future__ import annotations

from collections import defaultdict
from dataclasses import dataclass

from stb_plus.core import FormatError, TrackPackage, read_info

EXTENSION_PREFIX = "extension/"
"""Folder of Custom Shaders Patch config inside a track package."""
BASE_UV_SETS = 1
"""UV sets every kn5 v6 static mesh carries (its vertex has one uv)."""
SHADER_UV_SETS = {"ksPerPixelNM_UV2": 2}
"""Shaders that need more UV sets than the base (named for a second set; a guess to verify)."""


@dataclass(frozen=True)
class Usage:
    """What one package asks of its loader; every list is sorted."""

    kn5_versions: dict[str, int]
    """Each model file and its kn5 version."""
    shaders: dict[str, tuple[str, ...]]
    """Each shader and the materials using it, as `<model file>/<material>`."""
    uv_sets: int
    """UV sets the most demanding shader needs."""
    texture_sides: dict[str, int]
    """Each DDS texture's longer side in texels, as `<model file>/<texture>`."""
    vertex_colours: bool
    lod_meshes: tuple[str, ...]
    """Meshes with a LOD distance, as `<model file>/<node>`."""
    models: tuple[str, ...]
    extension_files: tuple[str, ...]


def package_usage(package: TrackPackage) -> Usage:
    """Summarises what `package` asks of its loader (see `Usage`)."""
    # Step 1: per model, its version, its materials' shaders and its LOD meshes.
    shaders: defaultdict[str, list[str]] = defaultdict(list)
    lods: list[str] = []
    for model in package.models:
        for material in model.kn5.materials:
            shaders[material.shader].append(f"{model.file}/{material.name}")
        lods += [
            f"{model.file}/{node.name}"
            for node, _ in model.kn5.root.walk()
            if node.mesh is not None and (node.mesh.lod_in != 0 or node.mesh.lod_out != 0)
        ]
    # Step 2: UV sets follow from the shaders; the files from the package listing.
    uv_sets = max([BASE_UV_SETS] + [SHADER_UV_SETS.get(s, BASE_UV_SETS) for s in shaders])
    extension = [f.path for f in package.files if f.path.startswith(EXTENSION_PREFIX)]
    return Usage(
        kn5_versions={m.file: m.kn5.version for m in package.models},
        shaders={s: tuple(sorted(names)) for s, names in sorted(shaders.items())},
        uv_sets=uv_sets,
        texture_sides=_texture_sides(package),
        # why: a kn5 v6 vertex (the only version the reader accepts) has no colour channel.
        vertex_colours=False,
        lod_meshes=tuple(sorted(lods)),
        models=tuple(m.file for m in package.models),
        extension_files=tuple(sorted(extension)),
    )


def _texture_sides(package: TrackPackage) -> dict[str, int]:
    """The longer side of every DDS texture in the package's models (PNGs are left out)."""
    sides = {}
    for model in package.models:
        for texture in model.kn5.textures:
            try:
                info = read_info(texture.data)
            except FormatError:
                continue
            sides[f"{model.file}/{texture.name}"] = max(info.width, info.height)
    return dict(sorted(sides.items()))
