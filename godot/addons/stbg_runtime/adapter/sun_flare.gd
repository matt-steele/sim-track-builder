## The sun's lens-flare ghost: a full-screen layer drawing a few faint discs along the line from
## the sun through the middle of the screen. Every frame it finds the sun on the screen; with the
## sun behind the camera, off the screen or below the horizon the layer hides and costs nothing.
## Adapter layer: engine calls only.
extends CanvasLayer

## The flare shader, next to this script.
const SHADER_PATH := "res://addons/stbg_runtime/adapter/sun_flare.gdshader"
## Node name of the flare layer.
const NODE_NAME := "SunFlare"
## Drawn over the 3D frame but under any host interface.
const LAYER := 1
## How far toward the sun the point projected to the screen is, metres (well inside the far plane).
const SUN_PROBE_M := 1000.0
## The flare fades out as the sun nears the screen's edge, over this share of the screen.
const EDGE_FADE := 0.15
## Sun elevation (sine) over which the flare fades in above the horizon.
const HORIZON_FADE := 0.05

## The sun light whose direction is followed.
var _sun: DirectionalLight3D
## The full-screen rectangle drawing the shader.
var _rect: ColorRect


## A flare layer following `sun`.
static func make(sun: DirectionalLight3D) -> CanvasLayer:
	var flare: CanvasLayer = load("res://addons/stbg_runtime/adapter/sun_flare.gd").new()
	flare.name = NODE_NAME
	flare.layer = LAYER
	flare._sun = sun
	var rect := ColorRect.new()
	rect.set_anchors_preset(Control.PRESET_FULL_RECT)
	rect.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var material := ShaderMaterial.new()
	material.shader = load(SHADER_PATH)
	rect.material = material
	rect.visible = false
	flare.add_child(rect)
	flare._rect = rect
	return flare


## The flare's strength, 0 to 1, for the sun at `sun_uv` on the screen (0 to 1 each way) when it
## is in front of the camera (`ahead`) at elevation sine `elevation`: full in the middle of the
## screen, fading at the edges and at the horizon, nothing behind or below.
static func strength(sun_uv: Vector2, ahead: bool, elevation: float) -> float:
	if not ahead or elevation <= 0.0:
		return 0.0
	# Distance inside the screen's nearest edge, as a share of the screen.
	var inside := minf(minf(sun_uv.x, 1.0 - sun_uv.x), minf(sun_uv.y, 1.0 - sun_uv.y))
	var edge := clampf(inside / EDGE_FADE, 0.0, 1.0)
	return edge * clampf(elevation / HORIZON_FADE, 0.0, 1.0)


## Each frame: finds the sun on the screen and shows, places or hides the ghosts.
func _process(_delta: float) -> void:
	var camera := get_viewport().get_camera_3d() if is_inside_tree() else null
	if camera == null or _sun == null or _rect == null:
		return
	# The light shines along its -Z, so the sun lies along +Z.
	var toward := _sun.global_transform.basis.z.normalized()
	var probe := camera.global_position + toward * SUN_PROBE_M
	var size := get_viewport().get_visible_rect().size
	var uv := camera.unproject_position(probe) / size
	var amount := strength(uv, not camera.is_position_behind(probe), toward.y)
	_rect.visible = amount > 0.0
	if _rect.visible:
		var material := _rect.material as ShaderMaterial
		material.set_shader_parameter("sun_uv", uv)
		material.set_shader_parameter("strength", amount)
		material.set_shader_parameter("aspect", size.x / maxf(size.y, 1.0))
