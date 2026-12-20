## Engine calls that make the grass tiers' meshes, material and multimesh nodes (STBG-15).
## Kept apart from `engine_adapter.gd` so a Godot upgrade touching one touches one file.
## Adapter layer: depends on no other add-on layer.
extends RefCounted

## Grass: floats per instance in a coloured multimesh buffer (3x4 transform, then RGBA), the
## distance over which a tier fades into the next, and the blade's base width in metres.
const GRASS_FLOATS_PER_INSTANCE := 16
const GRASS_FADE_MARGIN_M := 10.0
const GRASS_BLADE_WIDTH_M := 0.04


## A grass mesh of `blades` upright triangles of unit height, crossed evenly around the Y axis
## (one is a single blade, more make a clump). Normals point up so the blades light like the ground.
static func make_grass_mesh(blades: int) -> ArrayMesh:
	var vertices := PackedVector3Array()
	var normals := PackedVector3Array()
	var half := GRASS_BLADE_WIDTH_M * 0.5
	for i in range(blades):
		# Each blade is turned a share of half a turn so the crossed blades read from any side.
		var turn := Basis(Vector3.UP, PI * float(i) / float(blades))
		vertices.append_array([turn * Vector3(-half, 0.0, 0.0), turn * Vector3(half, 0.0, 0.0), Vector3(0.0, 1.0, 0.0)])
		normals.append_array([Vector3.UP, Vector3.UP, Vector3.UP])
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = vertices
	arrays[Mesh.ARRAY_NORMAL] = normals
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	return mesh


## The grass blade shader, whose uniforms a manifest's grass look sets.
const GRASS_SHADER_PATH := "res://shaders/grass_blade.gdshader"
## The look keys a manifest may set, which are also the shader's uniform names.
const GRASS_LOOK_KEYS: Array[String] = [
	"wind_strength_m", "wind_speed", "wind_wavelength_m", "base_darken", "tip_lighten", "translucency",
]


## The material of every grass tier: lit from above, seen from both sides, tinted per instance.
## `look` holds optional shader settings (`GRASS_LOOK_KEYS`); a key it lacks keeps the shader's
## still-air default, and an unknown key is ignored.
static func make_grass_material(look: Dictionary = {}) -> Material:
	var material := ShaderMaterial.new()
	material.shader = load(GRASS_SHADER_PATH)
	for key in GRASS_LOOK_KEYS:
		if look.has(key):
			material.set_shader_parameter(key, float(look[key]))
	return material


## A node drawing `count` grass instances of `mesh` from `buffer` (`GRASS_FLOATS_PER_INSTANCE`
## floats each), visible from `begin_m` to `end_m` metres from the camera and fading at both ends.
static func make_grass_node(node_name: String, mesh: Mesh, material: Material, count: int, buffer: PackedFloat32Array, begin_m: float, end_m: float) -> MultiMeshInstance3D:
	var multimesh := MultiMesh.new()
	multimesh.transform_format = MultiMesh.TRANSFORM_3D
	multimesh.use_colors = true
	multimesh.mesh = mesh
	multimesh.instance_count = count
	multimesh.buffer = buffer
	var node := MultiMeshInstance3D.new()
	node.name = node_name
	node.multimesh = multimesh
	node.material_override = material
	# Grass is too small and too many to cast shadows.
	node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	node.visibility_range_begin = begin_m
	node.visibility_range_end = end_m
	node.visibility_range_begin_margin = GRASS_FADE_MARGIN_M if begin_m > 0.0 else 0.0
	node.visibility_range_end_margin = GRASS_FADE_MARGIN_M
	node.visibility_range_fade_mode = GeometryInstance3D.VISIBILITY_RANGE_FADE_SELF
	return node
