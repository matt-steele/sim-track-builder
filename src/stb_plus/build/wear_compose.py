"""The layered road material composed in numpy: masks plus a recipe make the wear maps.

`LayerRecipe` is what each wear layer (`wear_masks`) does: how much it darkens the
asphalt, what it adds to specular and gloss, how high it lifts the surface. `compose`
applies it texel by texel, exactly as the Blender road material's node groups do
(`blender/road_layers.py`), so the export without Blender and the bake agree:

- colour: the tone, darkened by rubber, marbles, tyre marks, joints and cracks, sealed
  with sealant, dusted at the edges, then the paint left on top. Stored as `NEUTRAL`
  times the multiplier of the asphalt, so wear can lighten as well as darken; the
  paint goes in the alpha, which the stock shader draws instead of the asphalt;
- maps: specular, gloss and reflection for the shader's `txMaps`;
- normal: tangent-space normals (x along u, across the road; y along v, along it) from
  the relief's slopes, by central differences one texel either side (edges held).

The masks are composed in bands of rows, so memory stays small on 4096 maps.
"""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

from stb_plus.build.wear_masks import RoadLayers

NEUTRAL = 0.8
"""Colour value (0 to 1) that leaves the asphalt as it is; the material's lighting is
divided by it, so a neutral texel draws exactly as the unworn road did."""
BAND_ROWS = 256
"""Rows of the maps composed at a time."""
FIELDS = (
    "rubber", "marbles", "marks", "dust", "crack", "sealant", "joint", "patch",
    "tone", "grime", "relief", "painted",
)  # fmt: skip
"""Every field a band reads."""


@dataclass(frozen=True)
class LayerRecipe:
    """What each wear layer does to the asphalt (the Blender groups' inputs default to these).

    Attributes:
        darkening: how much a layer darkens the asphalt at full strength, by field.
        sealant_tone: colour multiplier of crack sealant (near-black bitumen).
        dust_rgb: colour multiplier of the grit at the edges.
        dust_strength: how far full dust pulls the colour towards `dust_rgb`.
        maps_base: specular, gloss and reflection of plain asphalt.
        maps_gain: what a layer adds to specular and gloss at full strength, by field.
        height_m: height a layer gives the surface at full strength, metres, by field
            (`relief` is the long waves; `rubber` sinks the surface as ruts do).
        normal_gain: exaggeration of the relief's slopes, so millimetres read in low sun.
        paint_rgb: colour of clean paint as it should draw.
        paint_alpha: diffuse alpha of full paint (the rest lets the asphalt grain through).
        detail_mean: mean brightness of the asphalt detail texture.
        grime_amplitude: how much grime darkens or lightens the paint.
        rubber_on_paint: how much full rubber (or a tyre mark) darkens the paint under it.
        dust_colour: colour the edge dust draws as on paint.
        dust_on_paint: how far full dust pulls the paint towards `dust_colour`.

    """

    darkening: dict[str, float] = field(
        default_factory=lambda: {
            "rubber": 0.45, "marks": 0.6, "marbles": 0.4, "joint": 0.15, "crack": 0.65
        }
    )  # fmt: skip
    sealant_tone: float = 0.3
    dust_rgb: tuple[float, float, float] = (1.2, 1.1, 0.95)
    dust_strength: float = 0.5
    maps_base: tuple[float, float, float] = (0.75, 0.6, 0.0)
    maps_gain: dict[str, tuple[float, float]] = field(
        default_factory=lambda: {
            "rubber": (0.2, 0.25), "sealant": (0.25, 0.4),
            "dust": (-0.45, -0.4), "painted": (0.1, 0.25),
        }
    )  # fmt: skip
    height_m: dict[str, float] = field(
        default_factory=lambda: {
            "relief": 0.004, "rubber": -0.002, "sealant": 0.0015,
            "patch": -0.0015, "crack": -0.002, "painted": 0.0015,
        }
    )  # fmt: skip
    normal_gain: float = 6.0
    paint_rgb: tuple[float, float, float] = (0.86, 0.86, 0.83)
    paint_alpha: float = 0.85
    detail_mean: float = 90.0 / 255.0
    grime_amplitude: float = 0.07
    rubber_on_paint: float = 0.75
    dust_colour: tuple[float, float, float] = (0.45, 0.41, 0.35)
    dust_on_paint: float = 0.4


RECIPE = LayerRecipe()
"""The default recipe."""


@dataclass(frozen=True)
class WearMaps:
    """The three wear images, each uint8 (side, side, 3), first row v = 0.

    `alpha` (uint8, side square) goes with the colour: 0 where the asphalt shows, up
    to the recipe's `paint_alpha` where paint draws. `layers` are the masks they were
    composed from (None for maps made some other way, such as a test's).
    """

    colour: np.ndarray
    normal: np.ndarray
    maps: np.ndarray
    alpha: np.ndarray
    layers: RoadLayers | None = None


def compose(layers: RoadLayers, recipe: LayerRecipe = RECIPE) -> WearMaps:
    """The wear maps `layers` make under `recipe` (see the module note)."""
    side = layers.side
    colour = np.empty((side, side, 3), dtype=np.uint8)
    normal = np.empty((side, side, 3), dtype=np.uint8)
    maps = np.empty((side, side, 3), dtype=np.uint8)
    alpha = np.empty((side, side), dtype=np.uint8)
    for start in range(0, side, BAND_ROWS):
        rows = slice(start, min(side, start + BAND_ROWS))
        fields = {name: layers.field(name, rows) for name in FIELDS}
        colour[rows], alpha[rows] = colour_of(fields, recipe)
        maps[rows] = maps_of(fields, recipe)
        normal[rows] = normal_of(layers, rows, recipe)
    return WearMaps(colour, normal, maps, alpha, layers)


def asphalt_value(fields: dict[str, np.ndarray], recipe: LayerRecipe) -> np.ndarray:
    """The asphalt's colour multiplier (rows, cols, 3) before the paint: wear, sealant, dust."""
    value = fields["tone"].copy()
    for name, strength in recipe.darkening.items():
        value *= 1.0 - strength * fields[name]
    value = value * (1.0 - fields["sealant"]) + recipe.sealant_tone * fields["sealant"]
    dust = (recipe.dust_strength * fields["dust"])[..., None]
    return np.asarray(value[..., None] * (1.0 - dust) + np.asarray(recipe.dust_rgb) * dust)


def paint_value(fields: dict[str, np.ndarray], recipe: LayerRecipe) -> np.ndarray:
    """The paint's colour (rows, cols, 3) in the asphalt multiplier's units.

    Grimy paint, darkened by the rubber and tyre marks over it and dusted, divided by
    the blend the stock shader applies to a fully painted texel.
    """
    grime = 1.0 + recipe.grime_amplitude * fields["grime"]
    dirt = np.clip(fields["rubber"] + fields["marks"], 0.0, 1.0)
    value = (grime * (1.0 - recipe.rubber_on_paint * dirt))[..., None] * np.asarray(
        recipe.paint_rgb
    )
    dust = (recipe.dust_on_paint * fields["dust"])[..., None]
    value = value * (1.0 - dust) + np.asarray(recipe.dust_colour) * dust
    blend = (1.0 - recipe.paint_alpha) * recipe.detail_mean + recipe.paint_alpha
    return np.asarray(value / blend)


def colour_of(fields: dict[str, np.ndarray], recipe: LayerRecipe) -> tuple[np.ndarray, np.ndarray]:
    """(colour, alpha) texels as uint8: the asphalt multiplier with the paint left on top."""
    share = fields["painted"][..., None]
    rgb = asphalt_value(fields, recipe) * (1.0 - share) + paint_value(fields, recipe) * share
    return _bytes(rgb * NEUTRAL), _bytes(fields["painted"] * recipe.paint_alpha)


def maps_of(fields: dict[str, np.ndarray], recipe: LayerRecipe) -> np.ndarray:
    """Specular, gloss and reflection texels (rows, cols, 3) as uint8."""
    spec: np.ndarray = np.full(fields["tone"].shape, recipe.maps_base[0], dtype=np.float32)
    gloss: np.ndarray = np.full(fields["tone"].shape, recipe.maps_base[1], dtype=np.float32)
    for name, (spec_gain, gloss_gain) in recipe.maps_gain.items():
        spec = spec + spec_gain * fields[name]
        gloss = gloss + gloss_gain * fields[name]
    return _bytes(np.stack([spec, gloss, np.full_like(spec, recipe.maps_base[2])], axis=-1))


def height_of(fields: dict[str, np.ndarray], recipe: LayerRecipe) -> np.ndarray:
    """The surface's height, metres, from every layer that lifts or sinks it."""
    height: np.ndarray = np.zeros(fields["relief"].shape, dtype=np.float32)
    for name, metres in recipe.height_m.items():
        height = height + np.float32(metres) * fields[name]
    return height


def normal_of(layers: RoadLayers, rows: slice, recipe: LayerRecipe) -> np.ndarray:
    """Normal texels (rows, cols, 3) of the image `rows`, from the relief one texel either side.

    The row above the first and below the last are read too (held at the image's
    edges); columns are held at the edges in the same way.
    """
    # Step 1: the heights of the rows plus one either side, padded at the image edges.
    side = layers.side
    first, last = max(0, rows.start - 1), min(side, rows.stop + 1)
    fields = {name: layers.field(name, slice(first, last)) for name in recipe.height_m}
    height = height_of(fields, recipe)
    top = 1 if rows.start == 0 else 0
    bottom = 1 if rows.stop == side else 0
    height = np.pad(height, ((top, bottom), (1, 1)), mode="edge")
    # Step 2: central differences along u (columns) and v (rows), then the unit normal.
    span = np.float32(2.0 * layers.texel_m)
    du = (height[1:-1, 2:] - height[1:-1, :-2]) / span
    dv = (height[2:, 1:-1] - height[:-2, 1:-1]) / span
    gain = np.float32(recipe.normal_gain)
    vectors = np.stack([-du * gain, -dv * gain, np.ones_like(du)], axis=-1)
    vectors /= np.linalg.norm(vectors, axis=-1, keepdims=True)
    return _bytes(vectors * 0.5 + 0.5)


def _bytes(values: np.ndarray) -> np.ndarray:
    """Values in [0, 1] as rounded uint8 (clipped first)."""
    return np.asarray(np.rint(np.clip(values, 0.0, 1.0) * 255.0), dtype=np.uint8)
