## The height handle drawn in the 3D preview: a vertical arrow with a round
## knob on top, kept the same size on screen whatever the camera distance.
## It only draws; TerrainPreview (Rust) decides where it is and what a drag does.
extends Node3D

const MeshBuilder := preload("res://ui/preview3d/mesh_builder.gd")

## Size on screen, as a fraction of the camera distance.
const SCREEN_FRACTION := 0.04
## Shape at scale 1, metres: shaft length and radius, knob radius.
const SHAFT_LENGTH := 2.0
const SHAFT_RADIUS := 0.06
const KNOB_RADIUS := 0.35
## Colours at rest and while hovered or dragged.
const COLOUR := Color(0.25, 0.55, 0.95)
const COLOUR_HOT := Color(1.0, 0.8, 0.25)

var _material := MeshBuilder.material(COLOUR, true)
var _shaft := MeshInstance3D.new()
var _knob := MeshInstance3D.new()


func _init() -> void:
	# The shaft rises from the ground point; the knob sits on its top.
	var shaft := CylinderMesh.new()
	shaft.top_radius = SHAFT_RADIUS
	shaft.bottom_radius = SHAFT_RADIUS
	shaft.height = SHAFT_LENGTH
	_shaft.mesh = shaft
	_shaft.position.y = SHAFT_LENGTH / 2.0
	var knob := SphereMesh.new()
	knob.radius = KNOB_RADIUS
	knob.height = KNOB_RADIUS * 2.0
	_knob.mesh = knob
	_knob.position.y = SHAFT_LENGTH
	for part in [_shaft, _knob]:
		part.material_override = _material
		part.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		add_child(part)
	visible = false


## Puts the handle on `ground` and sizes it for a camera `camera_distance` metres away.
func place(ground: Vector3, camera_distance: float) -> void:
	position = ground
	scale = Vector3.ONE * camera_scale(camera_distance)
	visible = true


## The handle's scale for a camera at `camera_distance` metres.
static func camera_scale(camera_distance: float) -> float:
	return maxf(camera_distance, 0.0) * SCREEN_FRACTION


## Where the knob is, world metres; aim drags here.
func knob_position() -> Vector3:
	return position + Vector3.UP * SHAFT_LENGTH * scale.y


## The radius a click must come within to grab the knob, metres.
func grab_radius() -> float:
	return KNOB_RADIUS * scale.y


## Highlights the handle while it is hovered or dragged.
func set_hot(hot: bool) -> void:
	_material.albedo_color = COLOUR_HOT if hot else COLOUR
