## Engine calls that make the grass tiers' meshes, material and multimesh nodes (STBG-15).
## Kept apart from `engine_adapter.gd` so a Godot upgrade touching one touches one file.
## Adapter layer: depends on no other add-on layer.
extends RefCounted

## Grass: floats per instance in a coloured multimesh buffer (3x4 transform, then RGBA), the
## distance over which a tier fades into the next, and the blade's base width in metres.
const GRASS_FLOATS_PER_INSTANCE := 16
const GRASS_FADE_MARGIN_M := 10.0
const GRASS_BLADE_WIDTH_M := 0.025


## Widths along a blade as a share of its base width, from the root up: it tapers to a point.
const BLADE_TAPER := [1.0, 0.85, 0.55, 0.0]
## The grass shader, next to this script.
const SHADER_PATH := "res://addons/stbg_runtime/adapter/grass.gdshader"
## How far each blade segment leans from straight, so a blade has a curve (share of its height).
const BLADE_LEAN := 0.12
## Patch layout: the golden angle (radians) spaces blades round a sunflower spiral, each blade
## turns a further step, and blade heights vary down to (1 - variation) of the tallest.
const GOLDEN_ANGLE := 2.399963
const GOLDEN_RATIO_FRACTION := 0.618034
const PATCH_YAW_STEP := 1.3
const PATCH_HEIGHT_VARIATION := 0.45


## A grass mesh of `blades` tapered, slightly curved blades of unit height. With no `spread_m`
## they cross at the origin, turned evenly around the Y axis (one is a single blade, more make a
## clump). With a spread they stand apart over a disc that wide, each turned and sized its own
## way, so one instance is a patch of grass. Normals point up so blades light like the ground;
## the blade is split in segments so wind bends it. Each vertex's UV is its blade's root (x, z),
## so the shader can widen a blade about its own root and sway each blade on its own phase.
static func make_grass_mesh(blades: int, spread_m: float = 0.0) -> ArrayMesh:
	var vertices := PackedVector3Array()
	var roots := PackedVector2Array()
	for i in range(blades):
		# Crossed: a share of half a turn each, so the blades read from any side.
		var yaw := PI * float(i) / float(blades)
		var base := Vector3.ZERO
		var tall := 1.0
		if spread_m > 0.0:
			# Spread: a sunflower spiral fills the disc evenly without a visible pattern.
			var radius := spread_m * 0.5 * sqrt((float(i) + 0.5) / float(blades))
			var angle := float(i) * GOLDEN_ANGLE
			base = Vector3(cos(angle) * radius, 0.0, sin(angle) * radius)
			yaw = float(i) * PATCH_YAW_STEP
			tall = 1.0 - PATCH_HEIGHT_VARIATION * fposmod(float(i) * GOLDEN_RATIO_FRACTION, 1.0)
		var blade := _blade(Basis(Vector3.UP, yaw), base, tall)
		vertices.append_array(blade)
		for v in range(blade.size()):
			roots.append(Vector2(base.x, base.z))
	var normals := PackedVector3Array()
	normals.resize(vertices.size())
	normals.fill(Vector3.UP)
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = vertices
	arrays[Mesh.ARRAY_NORMAL] = normals
	arrays[Mesh.ARRAY_TEX_UV] = roots
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	return mesh


## The triangles of one blade turned by `turn`, standing at `base`, `tall` units high.
static func _blade(turn: Basis, base: Vector3, tall: float) -> PackedVector3Array:
	var vertices := PackedVector3Array()
	var half := GRASS_BLADE_WIDTH_M * 0.5
	var segments := BLADE_TAPER.size() - 1
	for s in range(segments):
		var y0 := float(s) / float(segments)
		var y1 := float(s + 1) / float(segments)
		var w0: float = half * BLADE_TAPER[s]
		var w1: float = half * BLADE_TAPER[s + 1]
		var z0 := BLADE_LEAN * y0 * y0
		var z1 := BLADE_LEAN * y1 * y1
		var a := base + turn * Vector3(-w0, y0 * tall, z0 * tall)
		var b := base + turn * Vector3(w0, y0 * tall, z0 * tall)
		var c := base + turn * Vector3(-w1, y1 * tall, z1 * tall)
		var d := base + turn * Vector3(w1, y1 * tall, z1 * tall)
		vertices.append_array([a, b, c, b, d, c])
	return vertices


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
