## Engine calls that make the grass field's chunk meshes, material, map textures and chunk nodes
## (STBG-15). Kept apart from `engine_adapter.gd` so a Godot upgrade touching one touches one file.
## Adapter layer: depends on no other add-on layer.
extends RefCounted

## The grass shader, next to this script.
const SHADER_PATH := "res://addons/stbg_runtime/adapter/grass.gdshader"
## A blade's width at its root, metres: a fine lawn blade, a few millimetres.
const BLADE_WIDTH_M := 0.003
## Floats per blade in a layout (as in `loader/grass_field.gd`) and their places.
const FLOATS_PER_BLADE := 6
const AT_X := 0
const AT_Z := 1
const AT_YAW := 2
const AT_DENSITY_DRAW := 3
const AT_HEIGHT_SHARE := 4
const AT_FLOWER_DRAW := 5
## Vertices per blade: one triangle, root left, root right, tip.
const VERTICES_PER_BLADE := 3
## Where a blade leans: toward its face, by a share of its height up to this (the shader scales it).
const LEAN_SPREAD := 1.0
## Multiplier that turns the flower draw into an unrelated lean draw (any large non-integer).
const LEAN_HASH := 37.13
## The range of a map byte.
const BYTE_MAX := 255.0
## Headroom over the terrain's highest point in a chunk's bounds, metres (the tallest blade).
const BOUNDS_HEADROOM_M := 0.5


## A chunk mesh of the blades in `layout` (`FLOATS_PER_BLADE` floats each): one unit-height
## triangle per blade, `width_m` wide at its root. Each vertex carries its blade's root in UV, its
## height share and flower draw in UV2 (floats: the flower share is small), and its density draw
## and lean in COLOR (bytes are fine for those), which the grass shader reads. Normals point up so blades light like the ground under them.
static func make_field_mesh(layout: PackedFloat32Array, width_m: float = BLADE_WIDTH_M) -> ArrayMesh:
	var blades := layout.size() / FLOATS_PER_BLADE
	var vertices := PackedVector3Array()
	var roots := PackedVector2Array()
	var draws := PackedVector2Array()
	var colours := PackedColorArray()
	vertices.resize(blades * VERTICES_PER_BLADE)
	roots.resize(blades * VERTICES_PER_BLADE)
	draws.resize(blades * VERTICES_PER_BLADE)
	colours.resize(blades * VERTICES_PER_BLADE)
	for b in range(blades):
		var at := b * FLOATS_PER_BLADE
		var root := Vector2(layout[at + AT_X], layout[at + AT_Z])
		var yaw := layout[at + AT_YAW]
		# Across the blade, half its width each way; the tip stands over the root.
		var across := Vector2(cos(yaw), sin(yaw)) * width_m * 0.5
		var shape := [Vector3(root.x - across.x, 0.0, root.y - across.y), Vector3(root.x + across.x, 0.0, root.y + across.y), Vector3(root.x, 1.0, root.y)]
		# It leans toward its face (square to its width) by a share hashed from its flower draw.
		var bend := (fposmod(layout[at + AT_FLOWER_DRAW] * LEAN_HASH, 1.0) * 2.0 - 1.0) * LEAN_SPREAD
		var lean := Vector2(-sin(yaw), cos(yaw)) * bend
		var colour := Color(layout[at + AT_DENSITY_DRAW], lean.x * 0.5 + 0.5, lean.y * 0.5 + 0.5)
		for v in range(VERTICES_PER_BLADE):
			var i := b * VERTICES_PER_BLADE + v
			vertices[i] = shape[v]
			roots[i] = root
			draws[i] = Vector2(layout[at + AT_HEIGHT_SHARE], layout[at + AT_FLOWER_DRAW])
			colours[i] = colour
	var normals := PackedVector3Array()
	normals.resize(vertices.size())
	normals.fill(Vector3.UP)
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = vertices
	arrays[Mesh.ARRAY_NORMAL] = normals
	arrays[Mesh.ARRAY_TEX_UV] = roots
	arrays[Mesh.ARRAY_TEX_UV2] = draws
	arrays[Mesh.ARRAY_COLOR] = colours
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	return mesh


## The two textures the grass shader reads, packed so a blade costs two reads: `field_map`
## (RGBA8: the tint, and the density in alpha) and `ground_map` (two floats: the terrain height,
## and the blade height share). Built from `colours` (RGBA8 bytes), `density` and `heights` (a
## byte a cell) and `ground` (a float a cell) over a `width` x `rows` grid; no mipmaps, since the
## shader reads them per blade root.
static func make_field_maps(colours: PackedByteArray, density: PackedByteArray, heights: PackedByteArray, ground: PackedFloat32Array, width: int, rows: int) -> Dictionary:
	var field := colours.duplicate()
	var packed := PackedFloat32Array()
	packed.resize(width * rows * 2)
	for cell in range(width * rows):
		# Density goes in the tint's alpha; heights pair with the ground under them.
		field[cell * 4 + 3] = density[cell]
		packed[cell * 2] = ground[cell]
		packed[cell * 2 + 1] = float(heights[cell]) / BYTE_MAX
	return {
		"field_map": ImageTexture.create_from_image(Image.create_from_data(width, rows, false, Image.FORMAT_RGBA8, field)),
		"ground_map": ImageTexture.create_from_image(Image.create_from_data(width, rows, false, Image.FORMAT_RGF, packed.to_byte_array())),
	}


## The grass material of one ring: the grass shader reading `maps` (texture by shader name, as
## `make_field_maps` gives them) over a grid of `cells` cells of `cell_m`
## whose first sample is at `origin` (x, y, z; y is added to the ground map's heights), with
## blades up to `max_height_m` tall and `width_m` wide that shrink into the ground over `fade`
## (begin, end metres from the camera) and grow out of it over `fade_in` (begin, end; an end of 0
## means they stand from the camera out).
static func make_field_material(maps: Dictionary, origin: Vector3, cell_m: float, cells: Vector2, max_height_m: float, width_m: float, fade: Vector2, fade_in := Vector2.ZERO) -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = load(SHADER_PATH)
	for name: String in maps:
		material.set_shader_parameter(name, maps[name])
	material.set_shader_parameter("grid_origin", Vector2(origin.x, origin.z))
	material.set_shader_parameter("ground_offset", origin.y)
	material.set_shader_parameter("cell_m", cell_m)
	material.set_shader_parameter("grid_cells", cells)
	material.set_shader_parameter("max_height_m", max_height_m)
	material.set_shader_parameter("blade_width_m", width_m)
	material.set_shader_parameter("fade_begin_m", fade.x)
	material.set_shader_parameter("fade_end_m", fade.y)
	material.set_shader_parameter("fade_in_begin_m", fade_in.x)
	material.set_shader_parameter("fade_in_end_m", fade_in.y)
	return material


## Sets each entry of `look` (shader uniform name to number, or to a list of three numbers for a
## colour or vector) on `material`, so a preset tunes the blades with data: straw for dry country,
## tufts for bunch grass. Returns the number of entries set.
static func set_look(material: ShaderMaterial, look: Dictionary) -> int:
	for key: String in look:
		var value: Variant = look[key]
		# Lists of three are colours or vectors in the shader; numbers pass through.
		if value is Array and value.size() == 3:
			value = Vector3(value[0], value[1], value[2])
		material.set_shader_parameter(key, value)
	return look.size()


## A chunk node `node_name` drawing `mesh` with `material`. The shader lifts blades onto the
## terrain, so its bounds span `heights` (lowest, highest ground) and the chunk's `side_m` square.
static func make_chunk(node_name: String, mesh: Mesh, material: Material, side_m: float, heights: Vector2) -> MeshInstance3D:
	var node := MeshInstance3D.new()
	node.name = node_name
	node.mesh = mesh
	node.material_override = material
	node.custom_aabb = AABB(Vector3(0.0, heights.x, 0.0), Vector3(side_m, heights.y - heights.x + BOUNDS_HEADROOM_M, side_m))
	# Grass is too small and too many to cast shadows.
	node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	return node
