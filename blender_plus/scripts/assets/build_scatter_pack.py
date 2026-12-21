"""Builds the photoreal scatter pack from its `build` recipe (see build_scatter_pack.sh).

    python scripts/assets/build_scatter_pack.py fetch PACK WORK
    blender -b --factory-startup --python scripts/blender/build_scatter_assets.py -- PACK WORK
    python scripts/assets/build_scatter_pack.py pack PACK WORK

`fetch` downloads every Poly Haven scan the recipe names (glTF, 1k textures) into
WORK, each file checked against the md5 Poly Haven publishes, and notes each
model's source. Blender then decimates and bakes the rocks and renders the plant
cards, and their normals where a card recipe names a `normal` role
(`stb_plus.blender.scatter_assets`). `pack` lays the bakes and renders into
atlases, encodes them (BC1, or BC3 alpha tested with coverage-keeping mips), writes
each model's OBJ with its atlas UVs (rocks) or card planes (plants), and records
every file's sha256 and source in the pack's `pack.json`. Commit the pack after.
"""

from __future__ import annotations

import colorsys
import hashlib
import json
import sys
import urllib.request
from pathlib import Path
from typing import Any

import numpy as np

from stb_plus.core import MANIFEST, encode_dds, read_png
from stb_plus.scatter import CardView, atlas_rect, card_shape, fit_uvs, read_obj, write_obj
from stb_plus.scatter.shapes import Shape

API = "https://api.polyhaven.com/files/{}"
"""Poly Haven's file list for one asset."""
PAGE = "https://polyhaven.com/a/{}"
"""Poly Haven's page for one asset."""
AUTHORS = "https://api.polyhaven.com/info/{}"
"""Poly Haven's details (authors) for one asset."""
RESOLUTION = "1k"
"""Texture resolution of the downloaded scans."""
HEADERS = {"User-Agent": "stb-plus-asset-build/1.0"}
"""Poly Haven refuses requests without a user agent."""
TIMEOUT_S = 120
"""Seconds to wait for one download."""
DILATE_STEPS = 32
"""Texels colour is grown into the transparent parts of a card atlas."""
LUMA = np.array([0.2126, 0.7152, 0.0722])
"""Rec. 709 brightness weights."""
TINT_SHARE = 0.8
"""How much of a tinted texel is the tint (the rest keeps the scan's own colour)."""


def get(url: str) -> bytes:
    """The bytes at `url`."""
    request = urllib.request.Request(url, headers=HEADERS)
    with urllib.request.urlopen(request, timeout=TIMEOUT_S) as response:
        data: bytes = response.read()
    return data


def fetch(recipe: dict[str, Any], work: Path) -> None:
    """Downloads each scan the recipe names into `work/src/<asset>/`; notes their sources."""
    assets = {m["asset"] for m in recipe["rocks"]["models"]}
    assets |= {m["asset"] for c in recipe["cards"] for m in c["models"]}
    sources = {}
    for asset in sorted(assets):
        gltf = json.loads(get(API.format(asset)))["gltf"][RESOLUTION]["gltf"]
        folder = work / "src" / asset
        for name, entry in [("model.gltf", gltf), *gltf["include"].items()]:
            data = get(entry["url"])
            if hashlib.md5(data).hexdigest() != entry["md5"]:
                raise ValueError(f"{entry['url']} does not match its md5")
            (folder / name).parent.mkdir(parents=True, exist_ok=True)
            (folder / name).write_bytes(data)
        authors = sorted(json.loads(get(AUTHORS.format(asset))).get("authors", {}))
        sources[asset] = {
            "asset": asset,
            "author": ", ".join(authors),
            "page": PAGE.format(asset),
            "url": gltf["url"],
            "md5": gltf["md5"],
        }
        print(f"{asset}: fetched")
    (work / "sources.json").write_text(json.dumps(sources, indent=2), encoding="utf-8")


def dilate(rgba: np.ndarray) -> np.ndarray:
    """`rgba` with colour grown into its transparent texels, so filtering shows no halo."""
    rgb = rgba[:, :, :3].astype(np.float64)
    valid = rgba[:, :, 3] > 0
    for _ in range(DILATE_STEPS):
        total, count = np.zeros_like(rgb), np.zeros(valid.shape)
        for axis, step in ((0, 1), (0, -1), (1, 1), (1, -1)):
            total += np.roll(rgb * valid[:, :, None], step, axis)
            count += np.roll(valid, step, axis)
        grow = ~valid & (count > 0)
        rgb[grow] = total[grow] / count[grow][:, None]
        valid |= grow
    rgb[~valid] = rgb[valid].mean(axis=0) if valid.any() else 0.0
    out = rgba.copy()
    out[:, :, :3] = np.rint(rgb).astype(np.uint8)
    return out


def tint(rgba: np.ndarray, spec: dict[str, float]) -> np.ndarray:
    """`rgba` recoloured toward one hue at its own brightness (green grass to dry straw)."""
    hue = colorsys.hsv_to_rgb(spec["hueDeg"] / 360.0, spec["saturation"], 1.0)
    colour = np.array(hue) / float(np.dot(hue, LUMA))
    rgb = rgba[:, :, :3].astype(np.float64)
    toned = (rgb @ LUMA)[:, :, None] * colour * spec["brightness"]
    mixed = toned * TINT_SHARE + rgb * (1.0 - TINT_SHARE)
    out = rgba.copy()
    out[:, :, :3] = np.clip(np.rint(mixed), 0, 255).astype(np.uint8)
    return out


def rock_atlas(recipe: dict[str, Any], work: Path, pack: Path) -> dict[str, Shape]:
    """Lays the baked rocks into the diffuse and normal atlases; their shapes by name."""
    side, gutter = recipe["sidePx"], recipe["gutterPx"]
    columns, rows = recipe["columns"], recipe["rows"]
    cell = side // columns
    diffuse = np.zeros((side, side, 3), dtype=np.uint8)
    normal = np.full((side, side, 3), (128, 128, 255), dtype=np.uint8)
    shapes = {}
    for index, model in enumerate(recipe["models"]):
        rect = atlas_rect(index, columns, rows)
        top, left = round(rect[1] * side), round(rect[0] * side)
        for image, kind in ((diffuse, "diffuse"), (normal, "normal")):
            baked = fit_square(
                np.load(work / "rocks" / f"{model['name']}_{kind}.npy"), cell - 2 * gutter
            )
            padded = np.pad(baked, ((gutter, gutter), (gutter, gutter), (0, 0)), mode="edge")
            image[top : top + cell, left : left + cell] = padded
        shape = read_obj((work / "rocks" / f"{model['name']}.obj").read_text(encoding="utf-8"))
        # why: decimation can nudge a UV a hair past the edge; the bake margin covers it.
        uvs = fit_uvs(np.clip(shape.uvs, 0.0, 1.0), rect, gutter / cell)
        shapes[model["name"]] = Shape(shape.positions, shape.triangles, uvs, shape.normals)
    # why: `bake_detail` already hands the build's convention (green along the kn5's +v).
    (pack / file_of(pack, recipe["diffuse"])).write_bytes(encode_dds(diffuse, "BC1"))
    small = shrink_normals(normal, side // recipe["normalSidePx"])
    (pack / file_of(pack, recipe["normal"])).write_bytes(encode_dds(small, "BC1"))
    return shapes


def fit_square(image: np.ndarray, side: int) -> np.ndarray:
    """`image` (n, n, channels) resampled to (side, side) by bilinear filtering; as is if it fits.

    The normal bake makes power-of-two maps, a little larger than an atlas cell.
    """
    if image.shape[0] == side:
        return image
    count = image.shape[0]
    at = np.clip((np.arange(side) + 0.5) * count / side - 0.5, 0.0, count - 1.0)
    low = np.floor(at).astype(int)
    high, share = np.minimum(low + 1, count - 1), at - low
    pixels = image.astype(np.float64)
    rows = pixels[low] * (1 - share)[:, None, None] + pixels[high] * share[:, None, None]
    out = rows[:, low] * (1 - share)[None, :, None] + rows[:, high] * share[None, :, None]
    return np.asarray(np.clip(np.rint(out), 0, 255).astype(np.uint8))


def shrink_normals(normal: np.ndarray, factor: int) -> np.ndarray:
    """A normal map shrunk by box averaging `factor` x `factor` texels, then renormalised."""
    height, width = normal.shape[0] // factor, normal.shape[1] // factor
    vectors = normal.astype(np.float64) / 127.5 - 1.0
    mean = vectors.reshape(height, factor, width, factor, 3).mean(axis=(1, 3))
    mean /= np.maximum(np.linalg.norm(mean, axis=2, keepdims=True), 1e-6)
    return np.asarray(np.clip(np.rint((mean + 1.0) * 127.5), 0, 255).astype(np.uint8))


def card_atlas(recipe: dict[str, Any], work: Path, pack: Path) -> dict[str, Shape]:
    """Lays one card recipe's renders into its atlas; each plant's card shape by name."""
    width, height = recipe["sidePx"]
    cell_w, cell_h = recipe["cellPx"]
    atlas = np.zeros((height, width, 4), dtype=np.uint8)
    normals = np.zeros_like(atlas) if recipe.get("normal") else None
    shapes = {}
    folder = work / "cards" / recipe["texture"]
    for number, model in enumerate(recipe["models"]):
        info = json.loads((folder / f"{model['name']}.json").read_text(encoding="utf-8"))
        views = []
        for view in range(info["views"]):
            index = number * info["views"] + view
            rect = atlas_rect(index, recipe["columns"], recipe["rows"])
            top, left = round(rect[1] * height), round(rect[0] * width)
            picture = read_png((folder / f"{model['name']}_{view}.png").read_bytes())
            # why: some scans have very dark albedo (Searsia Burchellii); a recipe "gain"
            # lifts that plant's colour so it does not read as a black blob in AC's light.
            picture = brightened(picture, float(model.get("gain", 1.0)))
            atlas[top : top + cell_h, left : left + cell_w] = picture
            if normals is not None:
                rendered = folder / f"{model['name']}_{view}_normal.png"
                normals[top : top + cell_h, left : left + cell_w] = read_png(rendered.read_bytes())
            if view >= len(recipe["turnsDeg"]) and not recipe.get("levelPlanes", True):
                continue  # why: the top view stays in the atlas (cell numbering) but gets no plane
            views.append(card_view(recipe, info, view, rect))
        shapes[model["name"]] = card_shape(views)
    if recipe.get("tint"):
        atlas = tint(atlas, recipe["tint"])
    data = encode_dds(dilate(atlas), "BC3", alpha_ref=recipe["alphaRef"])
    (pack / file_of(pack, recipe["texture"])).write_bytes(data)
    if normals is not None:
        normal = card_normals(normals)
        (pack / file_of(pack, recipe["normal"])).write_bytes(encode_dds(normal, "BC1"))
    return shapes


def card_normals(rgba: np.ndarray) -> np.ndarray:
    """A card atlas's normal map from its rendered normals: grown past the leaves, unit length.

    Texels no leaf covers take their neighbours' normals (as the colour does), so
    filtering at a leaf's edge does not flatten it.
    """
    return shrink_normals(dilate(rgba)[:, :, :3], 1)


def brightened(rgba: np.ndarray, gain: float) -> np.ndarray:
    """`rgba` with its colour times `gain` (clipped), alpha kept; unchanged for a gain of 1."""
    if gain == 1.0:
        return rgba
    out = rgba.copy()
    out[:, :, :3] = np.clip(np.rint(rgba[:, :, :3] * gain), 0, 255).astype(np.uint8)
    return out


def card_view(
    recipe: dict[str, Any], info: dict[str, Any], view: int, rect: tuple[float, ...]
) -> CardView:
    """The card plane of render `view`: a side turn, or the top view after the turns."""
    turns = recipe["turnsDeg"]
    cell = (rect[0], rect[1], rect[2], rect[3])
    if view < len(turns):
        return CardView(float(turns[view]), info["sizeM"], info["frameHeightM"], cell)
    lift = recipe["topLiftShare"] * info["heightM"]
    size, frame_height = info["sizeM"], info["frameHeightM"]
    if frame_height > size:
        # why: in a tall cell (trees) the plant seen from above fills only the square
        # middle of the picture; a plane of the whole picture would reach metres past
        # the crown, over roads and run-off, so the top plane takes that square alone.
        middle = (cell[3] - cell[1]) * (1.0 - size / frame_height) / 2.0
        cell = (cell[0], cell[1] + middle, cell[2], cell[3] - middle)
        frame_height = size
    return CardView(0.0, size, frame_height, cell, lift_m=lift)


def file_of(pack: Path, role: str) -> str:
    """The file name of texture `role` in the pack's manifest."""
    manifest = json.loads((pack / MANIFEST).read_text(encoding="utf-8"))
    return str(next(t["file"] for t in manifest["textures"] if t["role"] == role))


def record(pack: Path, shapes: dict[str, Shape], work: Path) -> None:
    """Writes each model's OBJ and every file's sha256 and source into the manifest."""
    manifest = json.loads((pack / MANIFEST).read_text(encoding="utf-8"))
    sources = json.loads((work / "sources.json").read_text(encoding="utf-8"))
    recipe = manifest["build"]
    asset_of = {m["name"]: m["asset"] for m in recipe["rocks"]["models"]}
    asset_of |= {m["name"]: m["asset"] for c in recipe["cards"] for m in c["models"]}
    manifest["models"] = []
    for name, shape in shapes.items():
        text = write_obj(shape).encode("utf-8")
        (pack / f"{name}.obj").write_bytes(text)
        source = sources[asset_of[name]]
        entry = {"name": name, "file": f"{name}.obj", "sha256": sha256(text), "source": source}
        manifest["models"].append(entry)
    rocks = sorted({m["asset"] for m in recipe["rocks"]["models"]})
    used = {recipe["rocks"]["diffuse"]: rocks, recipe["rocks"]["normal"]: rocks}
    used |= {c["texture"]: sorted({m["asset"] for m in c["models"]}) for c in recipe["cards"]}
    used |= {c["normal"]: used[c["texture"]] for c in recipe["cards"] if c.get("normal")}
    for texture in manifest["textures"]:
        if texture["role"] not in used:
            continue  # why: the decal atlas is drawn by build_decal_atlas.py, not from scans.
        texture["sha256"] = sha256((pack / texture["file"]).read_bytes())
        texture["source"] = texture_source([sources[a] for a in used[texture["role"]]])
    (pack / MANIFEST).write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")


def texture_source(scans: list[dict[str, str]]) -> dict[str, Any]:
    """The source entry of an atlas baked or rendered from `scans`."""
    return {
        "asset": ", ".join(s["asset"] for s in scans),
        "author": ", ".join(sorted({a for s in scans for a in s["author"].split(", ")})),
        "page": scans[0]["page"],
        "url": scans[0]["url"],
        "built": "baked or rendered from these scans by scripts/assets/build_scatter_pack.sh",
        "scans": [s["url"] for s in scans],
    }


def sha256(data: bytes) -> str:
    """Hex sha256 of `data`."""
    return hashlib.sha256(data).hexdigest()


def main(argv: list[str]) -> int:
    """Runs `fetch` or `pack` for the pack folder and work folder given; the exit code."""
    command, pack, work = argv[0], Path(argv[1]), Path(argv[2])
    recipe = json.loads((pack / MANIFEST).read_text(encoding="utf-8"))["build"]
    if command == "fetch":
        fetch(recipe, work)
        return 0
    shapes = rock_atlas(recipe["rocks"], work, pack)
    for cards in recipe["cards"]:
        shapes |= card_atlas(cards, work, pack)
    record(pack, shapes, work)
    print(f"{len(shapes)} models written")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
