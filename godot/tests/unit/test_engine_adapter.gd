## Unit tests for addons/stbg_runtime/adapter/engine_adapter.gd.
extends "res://tests/unit_test.gd"

const Adapter := preload("res://addons/stbg_runtime/adapter/engine_adapter.gd")
const Builder := preload("res://tests/runtime/stbg_fixture_builder.gd")

const SCRATCH := "user://stbg_adapter_test"


## A quad mesh to build multimeshes and bodies from.
func _quad() -> Mesh:
	return Builder._quad(["m"])


func test_load_glb_wraps_the_scene_and_reports_bad_files() -> void:
	var errors: Array[String] = []
	Builder._write_glb(SCRATCH.path_join("a.glb"), ["m"])
	var scene := Adapter.load_glb(SCRATCH.path_join("a.glb"), errors)
	check(scene != null and errors.is_empty(), "good glb: %s" % [errors])
	check(scene.get_child_count() == 1, "wrapper holds the root")
	scene.free()
	check(Adapter.load_glb(SCRATCH.path_join("none.glb"), errors) == null and errors.size() == 1, "missing glb")
	Builder.remove_tree(SCRATCH)


func test_load_texture_reads_png_and_reports_bad_files() -> void:
	var errors: Array[String] = []
	Builder._write_texture(SCRATCH.path_join("t.png"))
	check(Adapter.load_texture(SCRATCH.path_join("t.png"), errors) != null, "png")
	check(Adapter.load_texture(SCRATCH.path_join("none.png"), errors) == null and errors.size() == 1, "missing")
	Builder.remove_tree(SCRATCH)


func test_make_material_applies_maps_params_and_class() -> void:
	var texture := ImageTexture.create_from_image(Image.create(2, 2, false, Image.FORMAT_RGB8))
	var material: StandardMaterial3D = Adapter.make_material("asphalt", {"albedo": texture, "normal": texture, "emission": texture}, {"roughness": 0.4, "metallic": 0.2, "tint": [0.5, 0.25, 1.0]})
	check(material.albedo_texture == texture and material.normal_enabled and material.emission_enabled, "maps")
	check_near(material.roughness, 0.4, "roughness")
	check_near(material.metallic, 0.2, "metallic")
	check(material.albedo_color.is_equal_approx(Color(0.5, 0.25, 1.0, 1.0)), "tint")
	check(material.transparency == BaseMaterial3D.TRANSPARENCY_DISABLED, "asphalt is opaque")
	var leaf: StandardMaterial3D = Adapter.make_material("foliage", {}, {"tint": [1, 1, 1, 0.5]})
	check(leaf.transparency == BaseMaterial3D.TRANSPARENCY_ALPHA_SCISSOR, "foliage is cut out")
	check_near(leaf.albedo_color.a, 0.5, "tint alpha")


func test_make_multimesh_keeps_the_buffer() -> void:
	var transforms := Builder.instance_buffer(2).slice(16).to_float32_array()
	var multimesh := Adapter.make_multimesh(_quad(), 2, transforms)
	check(multimesh.instance_count == 2, "count")
	# Read the buffer back: the headless renderer keeps no per-instance transforms.
	check(multimesh.buffer.size() == 24, "buffer size")
	check_near(multimesh.buffer[12 + 3], 1.0, "second origin x")


func test_make_collision_body_carries_the_surface() -> void:
	var body := Adapter.make_collision_body(_quad(), "road")
	check(body.get_meta("surface") == "road", "surface")
	check(body.get_child(0).shape is ConcavePolygonShape3D, "trimesh")
	body.free()
