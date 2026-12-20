## Unit tests for addons/stbg_runtime/adapter/grass_adapter.gd.
extends "res://tests/unit_test.gd"

const Adapter := preload("res://addons/stbg_runtime/adapter/grass_adapter.gd")


func test_make_grass_mesh_is_a_tapered_blade_of_segments_per_blade() -> void:
	for blades in [1, 3]:
		var mesh := Adapter.make_grass_mesh(blades)
		check(mesh.surface_get_array_len(0) == blades * (Adapter.BLADE_TAPER.size() - 1) * 6, "vertices for %d blades" % blades)
		check(is_equal_approx(mesh.get_aabb().size.y, 1.0), "unit height")


func test_make_grass_material_uses_the_grass_shader() -> void:
	var material := Adapter.make_grass_material() as ShaderMaterial
	check(material != null and material.shader != null, "shader material")
	check(material.shader.code.contains("shader_type spatial"), "spatial shader")


func test_make_grass_node_sets_the_buffer_and_the_distance_range() -> void:
	var buffer := PackedFloat32Array()
	buffer.resize(2 * Adapter.GRASS_FLOATS_PER_INSTANCE)
	var node := Adapter.make_grass_node("near", Adapter.make_grass_mesh(1), Adapter.make_grass_material(), 2, buffer, 35.0, 160.0)
	check(node.multimesh.instance_count == 2 and node.multimesh.use_colors, "multimesh")
	check(node.multimesh.buffer.size() == buffer.size(), "buffer kept")
	check(node.visibility_range_begin == 35.0 and node.visibility_range_end == 160.0, "range")
	check(node.visibility_range_begin_margin == Adapter.GRASS_FADE_MARGIN_M, "fade in")
	check(node.cast_shadow == GeometryInstance3D.SHADOW_CASTING_SETTING_OFF, "no shadows")
	node.free()


func test_the_nearest_tier_does_not_fade_in() -> void:
	var node := Adapter.make_grass_node("near", Adapter.make_grass_mesh(1), Adapter.make_grass_material(), 0, PackedFloat32Array(), 0.0, 45.0)
	check(node.visibility_range_begin_margin == 0.0, "no fade in at the camera")
	node.free()
