## The 3D preview's relief overlay (U-23): a preview-only shader pass over the ground
## (hillshade, height tint and contour lines) and the height exaggeration that scales
## the drawn world up, so hills show at a glance. Neither touches the export or the
## track data, and the overlay is built once and reused.
extends RefCounted

const SHADER := preload("res://shaders/preview_relief.gdshader")

## Height exaggeration choices offered in the preview, and the default (index 0 is 1x).
const EXAGGERATIONS: Array[float] = [1.0, 2.0, 3.0, 5.0]
## Preview defaults: relief on, no exaggeration.
const DEFAULT_RELIEF := true
const DEFAULT_EXAGGERATION := 1.0
## Contour spacing, metres of real height (not stretched by the exaggeration).
const CONTOUR_INTERVAL_M := 5.0

## The overlay material, made on first use.
var _overlay: ShaderMaterial


## The overlay pass to chain after the ground's own material.
func overlay() -> ShaderMaterial:
	if _overlay == null:
		_overlay = ShaderMaterial.new()
		_overlay.shader = SHADER
		_overlay.set_shader_parameter("contour_interval_m", CONTOUR_INTERVAL_M)
	return _overlay


## A copy of `base` (the shared ground material, left untouched) that draws the overlay
## after it when `on`, and nothing extra when not.
func ground_material(base: Material, on: bool) -> Material:
	var copy: Material = base.duplicate()
	copy.next_pass = overlay() if on else null
	return copy


## The vertical scale for exaggeration choice `index`, clamped to the list.
static func exaggeration_at(index: int) -> float:
	return EXAGGERATIONS[clampi(index, 0, EXAGGERATIONS.size() - 1)]


## The label of choice `index`, such as "2×".
static func exaggeration_label(index: int) -> String:
	return "%d×" % int(exaggeration_at(index))
