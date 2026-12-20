## Unit tests for addons/stbg_runtime/adapter/grass_adapter.gd.
extends "res://tests/unit_test.gd"

const Adapter := preload("res://addons/stbg_runtime/adapter/grass_adapter.gd")


## A layout of two blades: one at (1, 2) facing along x, one at (3, 0.5) turned a quarter.
func _layout() -> PackedFloat32Array:
	return PackedFloat32Array([1.0, 2.0, 0.0, 0.25, 0.8, 0.5, 3.0, 0.5, PI * 0.5, 0.75, 1.0, 0.001])


func test_make_field_mesh_is_one_triangle_a_blade() -> void:
	var mesh := Adapter.make_field_mesh(_layout(), 0.01)
	var arrays := mesh.surface_get_arrays(0)
	var vertices: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
	check(vertices.size() == 2 * Adapter.VERTICES_PER_BLADE, "three vertices a blade")
	# The first blade's root edge runs across x, its tip stands over its root at unit height.
	check(vertices[0].is_equal_approx(Vector3(0.995, 0.0, 2.0)) and vertices[1].is_equal_approx(Vector3(1.005, 0.0, 2.0)), "root edge %s" % [vertices])
	check(vertices[2].is_equal_approx(Vector3(1.0, 1.0, 2.0)), "tip")
	var roots: PackedVector2Array = arrays[Mesh.ARRAY_TEX_UV]
	var draws: PackedVector2Array = arrays[Mesh.ARRAY_TEX_UV2]
	var colours: PackedColorArray = arrays[Mesh.ARRAY_COLOR]
	check(roots[3] == Vector2(3.0, 0.5) and roots[5] == Vector2(3.0, 0.5), "each vertex has its blade's root")
	check(draws[0].is_equal_approx(Vector2(0.8, 0.5)) and is_equal_approx(draws[3].y, 0.001), "height share and flower draw")
	check(absf(colours[3].r - 0.75) < 0.01, "density draw")
	check(colours[0].g >= 0.0 and colours[0].g <= 1.0 and colours[0].b >= 0.0 and colours[0].b <= 1.0, "lean mapped into [0, 1]")


func test_make_field_maps_packs_two_textures() -> void:
	var colours := PackedByteArray([10, 20, 30, 255, 40, 50, 60, 255])
	var maps := Adapter.make_field_maps(colours, PackedByteArray([128, 255]), PackedByteArray([0, 255]), PackedFloat32Array([1.5, -2.0]), 2, 1)
	var field: Image = maps["field_map"].get_image()
	var ground: Image = maps["ground_map"].get_image()
	check(field.get_format() == Image.FORMAT_RGBA8 and field.get_width() == 2, "RGBA8 field")
	check(field.get_data()[3] == 128 and field.get_data()[4] == 40, "density in alpha, tint kept")
	check(ground.get_format() == Image.FORMAT_RGF, "two floats")
	check(is_equal_approx(ground.get_pixel(1, 0).r, -2.0) and is_equal_approx(ground.get_pixel(1, 0).g, 1.0), "height and share")
	check(colours[3] == 255, "the input is left alone")


func test_make_field_material_sets_the_grid_and_the_ring() -> void:
	var texture := ImageTexture.create_from_image(Image.create(1, 1, false, Image.FORMAT_RGBA8))
	var material := Adapter.make_field_material({"field_map": texture}, Vector3(-10.0, 2.0, 5.0), 4.0, Vector2(30, 20), 0.11, 0.003, Vector2(6.0, 10.0))
	check(material.shader != null and material.shader.code.contains("shader_type spatial"), "grass shader")
	check(material.get_shader_parameter("field_map") == texture, "maps")
	check(material.get_shader_parameter("grid_origin") == Vector2(-10.0, 5.0) and is_equal_approx(material.get_shader_parameter("ground_offset"), 2.0), "origin")
	check(is_equal_approx(material.get_shader_parameter("fade_end_m"), 10.0) and is_equal_approx(material.get_shader_parameter("blade_width_m"), 0.003), "ring")
	check(is_zero_approx(material.get_shader_parameter("fade_in_end_m")), "stands from the camera out by default")


func test_make_field_material_sets_an_outer_ring_s_fade_in() -> void:
	var material := Adapter.make_field_material({}, Vector3.ZERO, 1.0, Vector2(4, 4), 0.11, 0.02, Vector2(26.0, 34.0), Vector2(15.0, 20.0))
	check(is_equal_approx(material.get_shader_parameter("fade_in_begin_m"), 15.0) and is_equal_approx(material.get_shader_parameter("fade_in_end_m"), 20.0), "fade in")


func test_make_chunk_bounds_span_the_terrain() -> void:
	var node := Adapter.make_chunk("near_0", Adapter.make_field_mesh(_layout()), ShaderMaterial.new(), 4.0, Vector2(-3.0, 12.0))
	check(node.name == "near_0" and node.mesh != null, "named, with the mesh")
	check(node.custom_aabb.position.y == -3.0 and node.custom_aabb.size.y > 15.0 and node.custom_aabb.size.x == 4.0, "bounds %s" % [node.custom_aabb])
	check(node.cast_shadow == GeometryInstance3D.SHADOW_CASTING_SETTING_OFF, "no shadows")
	node.free()


func test_set_look_sets_numbers_and_colours() -> void:
	var material := Adapter.make_field_material({}, Vector3.ZERO, 1.0, Vector2(4, 4), 0.11, 0.003, Vector2(6.0, 10.0))
	check(Adapter.set_look(material, {"clump_cover": 0.4, "blade_gain": [1.4, 1.1, 0.5]}) == 2, "two entries")
	check(is_equal_approx(material.get_shader_parameter("clump_cover"), 0.4), "number")
	check(material.get_shader_parameter("blade_gain") == Vector3(1.4, 1.1, 0.5), "list of three as a vector")
