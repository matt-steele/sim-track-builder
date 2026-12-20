## Engine calls that make the grass tiers' meshes, material and multimesh nodes (STBG-15).
## Kept apart from `engine_adapter.gd` so a Godot upgrade touching one touches one file.
## Adapter layer: depends on no other add-on layer.
extends RefCounted

## Grass: floats per instance in a coloured multimesh buffer (3x4 transform, then RGBA), the
## distance over which a tier fades into the next, and the blade's base width in metres.
const GRASS_FLOATS_PER_INSTANCE := 16
const GRASS_FADE_MARGIN_M := 10.0
const GRASS_BLADE_WIDTH_M := 0.07


## Widths along a blade as a share of its base width, from the root up: it tapers to a point.
const BLADE_TAPER := [1.0, 0.85, 0.55, 0.0]
## The grass shader, next to this script.
const SHADER_PATH := "res://addons/stbg_runtime/adapter/grass.gdshader"
## How far each blade segment leans from straight, so a blade has a curve (share of its height).
const BLADE_LEAN := 0.12


## A grass mesh of `blades` tapered, slightly curved blades of unit height, turned evenly around
## the Y axis (one is a single blade, more make a clump). Normals point up so blades light like the
## ground; the blade is split in segments so wind bends it.
static func make_grass_mesh(blades: int) -> ArrayMesh:
	var vertices := PackedVector3Array()
	var normals := PackedVector3Array()
	var half := GRASS_BLADE_WIDTH_M * 0.5
	var segments := BLADE_TAPER.size() - 1
	for i in range(blades):
		# Each blade is turned a share of half a turn so the crossed blades read from any side.
		var turn := Basis(Vector3.UP, PI * float(i) / float(blades))
		for s in range(segments):
			var y0 := float(s) / float(segments)
			var y1 := float(s + 1) / float(segments)
			var w0: float = half * BLADE_TAPER[s]
			var w1: float = half * BLADE_TAPER[s + 1]
			var z0 := BLADE_LEAN * y0 * y0
			var z1 := BLADE_LEAN * y1 * y1
			var a := turn * Vector3(-w0, y0, z0)
			var b := turn * Vector3(w0, y0, z0)
			var c := turn * Vector3(-w1, y1, z1)
			var d := turn * Vector3(w1, y1, z1)
			vertices.append_array([a, b, c, b, d, c])
	normals.resize(vertices.size())
	normals.fill(Vector3.UP)
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = vertices
	arrays[Mesh.ARRAY_NORMAL] = normals
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	return mesh


## The material of every grass tier: the grass shader, tinted per instance.
static func make_grass_material() -> Material:
	var material := ShaderMaterial.new()
	material.shader = load(SHADER_PATH)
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
