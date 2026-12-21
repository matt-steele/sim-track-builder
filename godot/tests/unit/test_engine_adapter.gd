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
	var texture := Adapter.load_texture(SCRATCH.path_join("t.png"), errors)
	check(texture != null, "png")
	check(texture.get_image().has_mipmaps(), "mipmaps generated so samplers filter")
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


func test_make_environment_sets_sky_fog_exposure_and_gi() -> void:
	var environment := Adapter.make_environment(null, 0.02, Color(0.1, 0.2, 0.3), -1.0, false)
	check(environment.sky.sky_material is ProceduralSkyMaterial, "procedural")
	check(environment.fog_enabled and is_equal_approx(environment.fog_density, 0.02), "fog")
	check_near(environment.tonemap_exposure, 0.5, "minus one stop")
	check(not environment.sdfgi_enabled, "gi off")
	var panorama := Adapter.make_environment(ImageTexture.new(), 0.0, Color.WHITE, 0.0, true)
	check(panorama.sky.sky_material is PanoramaSkyMaterial, "panorama")
	check(panorama.sdfgi_enabled == Adapter.supports_sdfgi() and not panorama.fog_enabled, "sdfgi, no fog")


func test_make_sun_casts_shadows() -> void:
	var sun := Adapter.make_sun()
	check(sun.shadow_enabled and sun.name == "Sun", "sun")
	sun.free()


func test_make_voxel_gi_doubles_the_half_extent() -> void:
	var gi := Adapter.make_voxel_gi(Vector3(10.0, 20.0, 30.0))
	check(gi.size == Vector3(20.0, 40.0, 60.0), "size")
	gi.free()


func test_supports_sdfgi_matches_the_renderer() -> void:
	var forward_plus := RenderingServer.get_current_rendering_method() == "forward_plus"
	check(Adapter.supports_sdfgi() == forward_plus, "renderer check")


func test_make_multimesh_node_sets_range_and_shadows() -> void:
	var node: MultiMeshInstance3D = Adapter.make_multimesh_node("n", _quad(), 1, PackedFloat32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0]), 10.0, 40.0, false)
	check(node.name == "n" and node.multimesh.instance_count == 1, "node")
	check_near(node.visibility_range_begin, 10.0, "begin")
	check_near(node.visibility_range_end, 40.0, "end")
	check(node.cast_shadow == GeometryInstance3D.SHADOW_CASTING_SETTING_OFF, "shadows off")
	check(node.visibility_range_fade_mode == GeometryInstance3D.VISIBILITY_RANGE_FADE_SELF, "fades")
	check_near(node.visibility_range_end_margin, 40.0 * Adapter.VISIBILITY_FADE_FRACTION, "end margin")
	node.free()
	var always: MultiMeshInstance3D = Adapter.make_multimesh_node("a", _quad(), 1, PackedFloat32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0]), 0.0, 0.0, true)
	check(always.visibility_range_fade_mode == GeometryInstance3D.VISIBILITY_RANGE_FADE_DISABLED, "no range, no fade")
	always.free()


## A stand-in with some of Terrain3D's methods and properties.
class Stub:
	extends Object
	var last_lod := 0
	var last_shadow_lod := 0

	func set_mesh_asset(_id: int, _asset: Object) -> void:
		pass

	func get_mesh_count() -> int:
		return 0

	func add_transforms(_id: int, _transforms: Array) -> void:
		pass

	func set_scene_file(_scene: Object) -> void:
		pass


## A stand-in missing every method the instancer path needs.
class Bare:
	extends Object


func test_terrain3d_instancing_ok_needs_every_method_and_property() -> void:
	var good := Stub.new()
	var bare := Bare.new()
	check(Adapter.terrain3d_instancing_ok(good, good, good), "complete stub")
	check(not Adapter.terrain3d_instancing_ok(bare, good, good), "assets lacks methods")
	check(not Adapter.terrain3d_instancing_ok(good, bare, good), "instancer lacks methods")
	check(not Adapter.terrain3d_instancing_ok(good, good, bare), "asset lacks methods")
	check(not Adapter.terrain3d_instancing_ok(null, good, good), "null assets")
	check(Adapter.has_methods(good, ["add_transforms"]) and not Adapter.has_methods(bare, ["add_transforms"]), "has_methods")
	check(Adapter.has_properties(good, ["last_lod"]) and not Adapter.has_properties(bare, ["last_lod"]), "has_properties")
	good.free()
	bare.free()


func test_add_instances_to_terrain3d_declines_without_the_extension() -> void:
	var meshes: Array[Mesh] = [_quad()]
	var ends: Array[float] = []
	var none: Array[Transform3D] = []
	if Adapter.has_terrain3d():
		return
	check(not Adapter.add_instances_to_terrain3d(null, "s", meshes, ends, none), "null terrain")
	var plain := Node3D.new()
	check(not Adapter.add_instances_to_terrain3d(plain, "s", meshes, ends, none), "no extension")
	plain.free()


func test_make_material_draws_alpha_cut_cards_with_the_foliage_shader() -> void:
	var texture := PlaceholderTexture2D.new()
	for material_class in ["foliage", "generic"]:
		var params := {"alpha_cutoff": 0.5} if material_class == "generic" else {}
		var material := Adapter.make_material(material_class, {"albedo": texture}, params)
		check(material is ShaderMaterial, "%s card uses the foliage shader" % material_class)
	check(Adapter.make_material("generic", {"albedo": texture}, {}) is StandardMaterial3D, "plain material stays standard")
	check(Adapter.make_material("foliage", {}, {}) is StandardMaterial3D, "no colour map stays standard")


func test_make_material_with_detail_uses_the_detail_shader() -> void:
	var texture := ImageTexture.create_from_image(Image.create(2, 2, false, Image.FORMAT_RGBA8))
	var maps := {"albedo": texture, "detail_albedo": texture, "detail_normal": texture}
	var params := {"detail_scale": 0.1, "detail_magic": 1.2, "detail_normal_scale": 256.0, "roughness": 0.8}
	var material := Adapter.make_material("asphalt", maps, params) as ShaderMaterial
	check(material != null and material.shader.resource_path == Adapter.DETAIL_SHADER_PATH, "detail shader")
	check(is_equal_approx(material.get_shader_parameter("detail_scale"), 0.1), "scale")
	check(is_equal_approx(material.get_shader_parameter("detail_normal_scale"), 256.0), "normal scale")
	check(is_equal_approx(material.get_shader_parameter("use_detail_normal"), 1.0), "normal on")
	check(Adapter.make_material("asphalt", {"detail_albedo": texture}, {}) is StandardMaterial3D, "no scale keeps the standard material")
	check(material.get_shader_parameter("albedo_ceiling") == null, "ceiling keeps the shader default")
	params["albedo_ceiling"] = 0.2
	var capped := Adapter.make_material("asphalt", maps, params) as ShaderMaterial
	check(is_equal_approx(capped.get_shader_parameter("albedo_ceiling"), 0.2), "ceiling override")
	check(material.get_shader_parameter("tint") == null, "no tint keeps the shader default")
	params["tint"] = [0.5, 0.8, 0.6]
	var tinted := Adapter.make_material("grass", maps, params) as ShaderMaterial
	check(tinted.get_shader_parameter("tint").is_equal_approx(Color(0.5, 0.8, 0.6)), "tint from params")


func test_asphalt_texture_is_darkened_by_its_class_gain() -> void:
	var texture := ImageTexture.create_from_image(Image.create(2, 2, false, Image.FORMAT_RGB8))
	var road := Adapter.make_material("asphalt", {"albedo": texture}, {}) as StandardMaterial3D
	check(road.albedo_color.r < 1.0, "asphalt darkened")
	var grass := Adapter.make_material("grass", {"albedo": texture}, {}) as StandardMaterial3D
	check(is_equal_approx(grass.albedo_color.r, 1.0), "grass untouched")


func test_decal_material_blends_and_does_not_write_depth() -> void:
	var texture := ImageTexture.create_from_image(Image.create(2, 2, false, Image.FORMAT_RGBA8))
	var decal := Adapter.make_decal_material({"albedo": texture, "normal": texture}, {"roughness": 0.5})
	check(decal.transparency == BaseMaterial3D.TRANSPARENCY_ALPHA, "blended")
	check(decal.depth_draw_mode == BaseMaterial3D.DEPTH_DRAW_DISABLED, "no depth write")
	check(decal.render_priority == Adapter.DECAL_RENDER_PRIORITY and decal.normal_enabled, "priority and normal")
	check(not decal.texture_repeat, "clamped, so the quad shows no outline")


func test_asphalt_detail_material_reads_paint_from_alpha_other_classes_do_not() -> void:
	var texture := ImageTexture.create_from_image(Image.create(2, 2, false, Image.FORMAT_RGBA8))
	var maps := {"albedo": texture, "detail_albedo": texture}
	var params := {"detail_scale": 0.25}
	var road := Adapter.make_material("asphalt", maps, params) as ShaderMaterial
	var land := Adapter.make_material("terrain", maps, params) as ShaderMaterial
	check(is_equal_approx(road.get_shader_parameter("alpha_is_paint"), 1.0), "road paints")
	check(is_equal_approx(land.get_shader_parameter("alpha_is_paint"), 0.0), "land does not")


func test_surface_positions_and_uv2_work_or_report_a_headless_renderer() -> void:
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = PackedVector3Array([Vector3.ZERO, Vector3.RIGHT, Vector3.BACK])
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	var material := StandardMaterial3D.new()
	mesh.surface_set_material(0, material)
	var uv2 := PackedVector2Array([Vector2.ZERO, Vector2.RIGHT, Vector2.DOWN])
	if mesh.surface_get_arrays(0).is_empty():
		# The headless renderer keeps no geometry: both report it rather than guess.
		check(Adapter.surface_positions(mesh, 0).is_empty(), "no positions headless")
		check(not Adapter.set_surface_uv2(mesh, 0, uv2), "not written headless")
		return
	check(Adapter.surface_positions(mesh, 0).size() == 3, "three vertices")
	check(not Adapter.set_surface_uv2(mesh, 0, PackedVector2Array([Vector2.ZERO])), "wrong length refused")
	check(Adapter.set_surface_uv2(mesh, 0, uv2), "written")
	check(mesh.surface_get_arrays(0)[Mesh.ARRAY_TEX_UV2] == uv2, "uv2 stored")
	check(mesh.surface_get_material(0) == material, "material kept")
	check(Adapter.surface_indices(mesh, 0).is_empty(), "unindexed surface")
	# A seam copy of vertex 2 (one lap on) rewrites the triangle to use it.
	var seam := {"copies": PackedInt32Array([2]), "indices": PackedInt32Array([0, 1, 3])}
	var seamed := uv2.duplicate()
	seamed.append(Vector2(1.0, -1.0))
	check(Adapter.set_surface_uv2(mesh, 0, seamed, seam), "seam written")
	check(mesh.surface_get_arrays(0)[Mesh.ARRAY_VERTEX].size() == 4, "vertex copied")
	check(Adapter.surface_indices(mesh, 0) == PackedInt32Array([0, 1, 3]), "indices replaced")


func test_road_materials_finds_the_detail_materials_of_road_holders() -> void:
	var root := Node3D.new()
	var road := _holder(root, Adapter.ROAD_ROLE)
	var detail := ShaderMaterial.new()
	detail.shader = load(Adapter.DETAIL_SHADER_PATH)
	var verge := _holder(root, "verge")
	_mesh_with(road, detail)
	_mesh_with(road, detail)
	_mesh_with(road, StandardMaterial3D.new())
	_mesh_with(verge, detail.duplicate())
	var found := Adapter.road_materials(root)
	check(found.size() == 1 and found[0] == detail, "only the road's detail material, once")
	check(Adapter.road_materials(Node3D.new()).is_empty(), "none in an empty scene")
	root.free()


## A holder node under `root` tagged with `role`.
func _holder(root: Node3D, role: String) -> Node3D:
	var holder := Node3D.new()
	holder.set_meta(Adapter.ROLE_META, role)
	root.add_child(holder)
	return holder


## A mesh instance under `holder` with a one-triangle mesh using `material`.
func _mesh_with(holder: Node3D, material: Material) -> void:
	var mesh := ArrayMesh.new()
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = PackedVector3Array([Vector3.ZERO, Vector3.RIGHT, Vector3.BACK])
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	mesh.surface_set_material(0, material)
	var instance := MeshInstance3D.new()
	instance.mesh = mesh
	holder.add_child(instance)
