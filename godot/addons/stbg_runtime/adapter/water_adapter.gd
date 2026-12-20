## Engine calls for open water: the surface mesh and its shader. Adapter layer.
extends RefCounted

## The water shader, next to this script.
const SHADER_PATH := "res://addons/stbg_runtime/adapter/water.gdshader"
## Name of the node holding the water surface.
const NODE_NAME := "Water"
## Subdivisions of the surface per side: enough for the waves to bend near the camera.
const SUBDIVISIONS := 255


## A `MeshInstance3D` named `Water`: a square of `size_m` metres on a side, centred at (`x`, `level_m`, `z`),
## drawn with the water shader in the given shallow and deep colours.
static func make_water_node(x: float, z: float, level_m: float, size_m: float, shallow: Color, deep: Color, params: Dictionary) -> MeshInstance3D:
	var plane := PlaneMesh.new()
	plane.size = Vector2(size_m, size_m)
	plane.subdivide_width = SUBDIVISIONS
	plane.subdivide_depth = SUBDIVISIONS
	var material := ShaderMaterial.new()
	material.shader = load(SHADER_PATH)
	material.set_shader_parameter("shallow_colour", shallow)
	material.set_shader_parameter("deep_colour", deep)
	for key: String in params:
		material.set_shader_parameter(key, params[key])
	var node := MeshInstance3D.new()
	node.name = NODE_NAME
	node.mesh = plane
	node.material_override = material
	node.position = Vector3(x, level_m, z)
	node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	return node
