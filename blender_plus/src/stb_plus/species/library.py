"""Writes the species library: the LOD meshes, impostor atlases and a record of each species.

Layout of the output folder (paths as the .stbg package uses them, so the packager copies
them without renaming):

    meshes/<species>_lod<n>.glb     one mesh per LOD, best first
    impostors/<species>.png         colour atlas (straight RGBA)
    impostors/<species>_normal.png  packed world normals, same layout
    species.json                    the record: see `record`

`species.json` holds, for each species, what the manifest's `meshes`, `lod_groups` and
`instances` entries need (mesh files, switch distances, impostor path) and the atlas
layout the runtime samples with.
"""

from __future__ import annotations

import json
from pathlib import Path

from stb_plus.species.atlas import AtlasSpec
from stb_plus.species.chain import Species
from stb_plus.species.gltf import MeshNames, glb_bytes
from stb_plus.species.impostor import Atlas, bake_atlas
from stb_plus.visual import encode_png

RECORD_FILE = "species.json"
"""Name of the record in the library folder."""
RECORD_VERSION = "0.1.0"
"""Version of the record's layout."""
GENERATOR = "stb-plus species"
"""The glTF generator string."""
MESH_DIR, IMPOSTOR_DIR = "meshes", "impostors"
"""Library folders, named as in the .stbg package."""


def record(species: Species, atlas: Atlas | None) -> dict[str, object]:
    """The record of one species; `atlas` is None for one without an impostor."""
    meshes = [f"{MESH_DIR}/{species.id}_lod{i}.glb" for i in range(len(species.lods))]
    entry: dict[str, object] = {
        "id": species.id,
        "kind": species.kind,
        "material": species.material,
        "meshes": meshes,
        "triangles": [len(lod.shape.triangles) for lod in species.lods],
        "lod_distances_m": [lod.from_m for lod in species.lods[1:]],
        "scale": list(species.scale),
        "cull_m": species.cull_m,
        "impostor": None,
    }
    if atlas is not None and species.impostor_from_m is not None:
        entry["impostor"] = {
            "colour": f"{IMPOSTOR_DIR}/{species.id}.png",
            "normal": f"{IMPOSTOR_DIR}/{species.id}_normal.png",
            "from_m": species.impostor_from_m,
            "grid": atlas.spec.grid,
            "cell_px": atlas.spec.cell_px,
            "mapping": "hemi_octahedral",
            "radius_m": round(atlas.radius_m, 4),
            "centre": [round(float(v), 4) for v in atlas.centre],
        }
    return entry


def write_library(species: list[Species], out: Path, spec: AtlasSpec) -> Path:
    """Writes every species' meshes and atlases and the record into `out`; returns the record.

    Raises ValueError for an empty list or a repeated species id.
    """
    ids = [s.id for s in species]
    if not ids or len(set(ids)) != len(ids):
        raise ValueError("a library needs at least one species, each with its own id")
    (out / MESH_DIR).mkdir(parents=True, exist_ok=True)
    (out / IMPOSTOR_DIR).mkdir(parents=True, exist_ok=True)
    records = []
    for item in species:
        for index, lod in enumerate(item.lods):
            data = glb_bytes(
                lod.shape, MeshNames(f"{item.id}_lod{index}", item.material, GENERATOR)
            )
            (out / MESH_DIR / f"{item.id}_lod{index}.glb").write_bytes(data)
        atlas = None
        if item.texture is not None and item.impostor_from_m is not None:
            atlas = bake_atlas(item.lods[0].shape, item.texture, spec)
            (out / IMPOSTOR_DIR / f"{item.id}.png").write_bytes(encode_png(atlas.colour))
            (out / IMPOSTOR_DIR / f"{item.id}_normal.png").write_bytes(encode_png(atlas.normal))
        records.append(record(item, atlas))
    path = out / RECORD_FILE
    document = {"version": RECORD_VERSION, "generator": GENERATOR, "species": records}
    path.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")
    return path
