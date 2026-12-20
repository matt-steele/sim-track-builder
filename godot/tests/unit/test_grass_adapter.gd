## Unit tests for addons/stbg_runtime/adapter/grass_adapter.gd.
extends "res://tests/unit_test.gd"

const Adapter := preload("res://addons/stbg_runtime/adapter/grass_adapter.gd")


func test_make_grass_mesh_is_a_tapered_blade_of_segments_per_blade() -> void:
	for blades in [1, 3]:
		var mesh := Adapter.make_grass_mesh(blades)
		check(mesh.surface_get_array_len(0) == blades * (Adapter.BLADE_TAPER.size() - 1) * 6, "vertices for %d blades" % blades)
		check(is_equal_approx(mesh.get_aabb().size.y, 1.0), "unit height")


func test_a_spread_mesh_is_a_patch_of_blades_over_the_disc() -> void:
	var mesh := Adapter.make_grass_mesh(24, 1.0)
	var box := mesh.get_aabb()
	check(mesh.surface_get_array_len(0) == 24 * (Adapter.BLADE_TAPER.size() - 1) * 6, "every blade")
	check(box.size.x > 0.7 and box.size.x <= 1.0 + Adapter.GRASS_BLADE_WIDTH_M, "spread over the width")
	check(is_equal_approx(box.size.y, 1.0), "the tallest blade is unit height")
	check(box.size.y > 0.0 and box.position.y == 0.0, "stands on the ground")
	# Each vertex carries its blade's root, which lies inside the disc.
	var uvs: PackedVector2Array = mesh.surface_get_arrays(0)[Mesh.ARRAY_TEX_UV]
	check(uvs.size() == mesh.surface_get_array_len(0), "a root per vertex")
	check(uvs[0].length() <= 0.5 and uvs[0] != uvs[uvs.size() - 1], "roots differ and sit in the disc")


func test_blade_is_three_tapered_segments_at_its_base() -> void:
	var blade := Adapter._blade(Basis(), Vector3(2.0, 0.0, 0.0), 0.5)
	check(blade.size() == (Adapter.BLADE_TAPER.size() - 1) * 6, "two triangles a segment")
	check(is_equal_approx(blade[0].x, 2.0 - Adapter.GRASS_BLADE_WIDTH_M * 0.5) and blade[0].y == 0.0, "root at its base")
	var top := 0.0
	for v in blade:
		top = maxf(top, v.y)
	check(is_equal_approx(top, 0.5), "as tall as asked")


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
