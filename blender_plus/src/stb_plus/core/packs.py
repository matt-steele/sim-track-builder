"""Style packs: folders of open-licence textures, each with its licence and a manifest.

A pack is a folder holding `pack.json`, a licence file, the DDS textures the
manifest lists and, optionally, the meshes it lists under `models` (OBJ text). The
manifest names the licence (only CC0 and similar are allowed, NFR-5), the source of
every texture and model (URL, author, checksum of the download) and the sha256 of
every file shipped, so a check can prove that nothing unlisted or changed is in the
pack. `build_texture` turns a downloaded PNG into the DDS a pack
ships by the texture's recipe (`paint`; used by `scripts/assets/build_pack.py`).
"""

from __future__ import annotations

import hashlib
import json
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

import numpy as np

from stb_plus.core.dds_chain import encode_chain_link
from stb_plus.core.dds_encode import encode_dds
from stb_plus.core.paint import TextureRecipe, apply_paint, even_out, renormalise, shrink
from stb_plus.core.png import read_png

MANIFEST = "pack.json"
"""The manifest file of every pack."""
EXTENDS_KEY = "extends"
"""Manifest key of a look-only pack: the sibling pack whose assets and rules it borrows."""
ALLOWED_LICENCES = ("CC0-1.0",)
"""SPDX ids a pack may carry (NFR-5: CC0 or similarly permissive)."""
LUMA = np.array([0.2126, 0.7152, 0.0722])
"""Rec. 709 weights for the mean brightness `build_texture` levels to."""
MAX_GAIN = 8.0
"""Largest brightness gain `build_texture` will apply, so a near-black source is refused."""


@dataclass(frozen=True)
class PackTexture:
    """One texture of a pack: its role, file, real-world tile size and bytes."""

    role: str
    file: str
    tile_m: float
    data: bytes


@dataclass(frozen=True)
class StylePack:
    """A loaded pack: name, licence id and text, its textures by role and its models by name."""

    name: str
    licence: str
    licence_file: str
    licence_text: str
    textures: dict[str, PackTexture]
    models: dict[str, bytes] = field(default_factory=dict)


def pack_problems(folder: Path) -> list[str]:
    """Everything wrong with the pack in `folder`; empty when it may ship.

    Checks: the manifest reads, its licence is allowed, the licence file exists,
    every listed file exists with the listed sha256, every texture and model names
    its source, and no file in the folder is unlisted.
    """
    # Step 1: the manifest and the licence.
    try:
        manifest = json.loads((folder / MANIFEST).read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        return [f"{folder.name}: no readable {MANIFEST} ({error})"]
    if EXTENDS_KEY in manifest:
        return _look_only_problems(folder, manifest)
    problems = []
    if manifest.get("licence") not in ALLOWED_LICENCES:
        problems.append(f"{folder.name}: licence {manifest.get('licence')!r} is not allowed")
    listed = {manifest.get("licenceFile", ""): None}
    # Step 2: every texture and model is sourced and matches its checksum.
    for entry in [*manifest.get("textures", []), *manifest.get("models", [])]:
        listed[entry.get("file", "")] = entry.get("sha256")
        if not entry.get("source", {}).get("url"):
            problems.append(f"{folder.name}: {entry.get('file')} names no source")
    for name, digest in listed.items():
        path = folder / name
        if not name or not path.is_file():
            problems.append(f"{folder.name}: listed file {name!r} is missing")
        elif digest is not None and _sha256(path.read_bytes()) != digest:
            problems.append(f"{folder.name}: {name} does not match its sha256")
    # Step 3: nothing ships that the manifest does not list.
    for path in sorted(folder.iterdir()):
        if path.name != MANIFEST and path.name not in listed:
            problems.append(f"{folder.name}: {path.name} is not listed in {MANIFEST}")
    return problems


def _look_only_problems(folder: Path, manifest: dict[str, Any]) -> list[str]:
    """What is wrong with a look-only pack: it must extend a pack here and hold only its manifest.

    Its assets and licence are the base pack's, which `pack_problems` checks on its own.
    """
    # Step 1: the pack it extends must be a sibling folder with a manifest.
    problems = []
    base = folder.parent / str(manifest[EXTENDS_KEY])
    if not (base / MANIFEST).is_file():
        problems.append(
            f"{folder.name}: extends {manifest[EXTENDS_KEY]!r}, which is not a pack here"
        )
    # Step 2: no asset of its own, so nothing ships unlisted.
    problems.extend(
        f"{folder.name}: {path.name} is not allowed in a look-only pack"
        for path in sorted(folder.iterdir())
        if path.name != MANIFEST
    )
    return problems


def load_pack(folder: Path) -> StylePack:
    """Loads the pack in `folder`. Raises ValueError listing its problems if it may not ship."""
    problems = pack_problems(folder)
    if problems:
        raise ValueError("; ".join(problems))
    manifest: dict[str, Any] = json.loads((folder / MANIFEST).read_text(encoding="utf-8"))
    textures = {
        entry["role"]: PackTexture(
            entry["role"],
            entry["file"],
            float(entry["tileM"]),
            (folder / entry["file"]).read_bytes(),
        )
        for entry in manifest["textures"]
    }
    models = {m["name"]: (folder / m["file"]).read_bytes() for m in manifest.get("models", [])}
    licence_file = manifest["licenceFile"]
    text = (folder / licence_file).read_text(encoding="utf-8")
    return StylePack(manifest["name"], manifest["licence"], licence_file, text, textures, models)


def build_texture(png: bytes, recipe: TextureRecipe) -> tuple[bytes, float]:
    """(DDS bytes, gain applied) for a PNG source made by `recipe`.

    The source is shrunk to `recipe.side` if set (and a normal map's texels made unit
    length again), evened out if `recipe.even_px` is set, then either painted (its grain
    times the paint's colours, which fix the brightness; gain 1) or, with
    `recipe.mean_luma` (0..255), scaled so its mean Rec. 709 brightness lands there.
    A chain-link paint is encoded with its own mip chain (`encode_chain_link`) and needs
    BC3. Raises ValueError when levelling needs a gain above `MAX_GAIN` or the paint has
    no grain to work with, and FormatError (a ValueError) for a PNG `read_png` refuses.
    """
    # Step 1: decode, drop alpha (a pack's own alpha comes only from its paint), shrink.
    pixels = read_png(png)[:, :, :3]
    if pixels.shape[2] == 1:
        pixels = np.repeat(pixels, 3, axis=2)
    if recipe.side is not None:
        pixels = shrink(pixels, recipe.side)
    if recipe.normal_map:
        pixels = renormalise(pixels)
    if recipe.even_px is not None:
        pixels = even_out(pixels, recipe.even_px)
    # Step 2: paint, or level the brightness if asked, then encode.
    gain = 1.0
    if recipe.paint is not None:
        pixels = apply_paint(pixels, recipe.paint)
        if recipe.paint.mesh is not None:
            if recipe.fmt != "BC3":
                raise ValueError(
                    f"a chain-link texture needs alpha, so format BC3, not {recipe.fmt}"
                )
            return encode_chain_link(pixels[:, :, :3], recipe.paint.mesh), gain
    elif recipe.mean_luma is not None:
        current = float(np.mean(pixels.astype(np.float64) @ LUMA))
        gain = recipe.mean_luma / max(current, 1e-6)
        if gain > MAX_GAIN:
            raise ValueError(f"source is too dark to level to {recipe.mean_luma} (gain {gain:.1f})")
        pixels = np.clip(np.rint(pixels * gain), 0, 255).astype(np.uint8)
    return encode_dds(np.ascontiguousarray(pixels), recipe.fmt), gain


def _sha256(data: bytes) -> str:
    """Hex sha256 of `data`."""
    return hashlib.sha256(data).hexdigest()
