## Fallback look of a material class (env-1, Temperate): the colour and roughness a material
## gets when the manifest names no albedo texture and no tint, so trees, walls and kerbs do not
## draw as plain white. A material that sets its own colour or texture never uses these.
## Adapter layer: depends on no other add-on layer.
extends RefCounted

## Class to `[linear red, green, blue, roughness]`. A class missing here keeps the engine default.
const DEFAULTS := {
	"asphalt": [0.10, 0.10, 0.11, 0.92],
	"concrete": [0.45, 0.45, 0.43, 0.9],
	"kerb_paint": [0.75, 0.12, 0.10, 0.7],
	"line_paint": [0.85, 0.85, 0.82, 0.7],
	"grass": [0.07, 0.22, 0.04, 1.0],
	"grass_blade": [0.08, 0.28, 0.04, 1.0],
	"gravel": [0.35, 0.32, 0.28, 1.0],
	"sand": [0.62, 0.52, 0.34, 1.0],
	"dirt": [0.22, 0.15, 0.09, 1.0],
	"rock": [0.30, 0.28, 0.26, 0.95],
	"terrain": [0.07, 0.22, 0.04, 1.0],
	"barrier": [0.55, 0.55, 0.53, 0.8],
	"fence": [0.30, 0.22, 0.14, 0.9],
	"foliage": [0.06, 0.26, 0.05, 0.85],
	"bark": [0.14, 0.09, 0.05, 1.0],
	"building": [0.60, 0.56, 0.50, 0.85],
	"metal": [0.50, 0.50, 0.52, 0.45],
}

## Class to a multiplier on its albedo texture, for classes whose authored textures read far
## brighter than the real surface: asphalt reflects 5 to 20 %, the exported road tile is paler.
const TEXTURE_GAIN := {"asphalt": 0.45}


## The default colour of `material_class`, or null when the class has none.
static func colour_for(material_class: String) -> Variant:
	if not DEFAULTS.has(material_class):
		return null
	var entry: Array = DEFAULTS[material_class]
	return Color(entry[0], entry[1], entry[2])


## The default roughness of `material_class`, or `fallback` when the class has none.
static func roughness_for(material_class: String, fallback: float) -> float:
	return float(DEFAULTS[material_class][3]) if DEFAULTS.has(material_class) else fallback


## The multiplier on the albedo texture of `material_class`: 1.0 when the class has none.
static func texture_gain_for(material_class: String) -> float:
	return float(TEXTURE_GAIN.get(material_class, 1.0))
