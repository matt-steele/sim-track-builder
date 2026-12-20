## Unit tests for addons/stbg_runtime/features/material_library.gd.
extends "res://tests/unit_test.gd"

const Library := preload("res://addons/stbg_runtime/features/material_library.gd")
const Builder := preload("res://tests/runtime/stbg_fixture_builder.gd")

const SCRATCH := "user://stbg_materials_test"


## The 0.3.0 example, written out under SCRATCH.
func _package() -> Dictionary:
	var path := Builder.docs_root().path_join("0.3.0").path_join(Builder.EXAMPLE_FILE)
	var manifest: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(path))
	Builder.write_package(manifest, SCRATCH)
	return manifest


func test_build_makes_a_material_per_entry_with_its_textures() -> void:
	var manifest := _package()
	var errors: Array[String] = []
	var built := Library.build(manifest, SCRATCH, errors)
	check(errors.is_empty(), "errors %s" % [errors])
	check(built.size() == manifest["materials"].size(), "count")
	check(built["asphalt_main"].albedo_texture != null, "albedo loaded")
	Builder.remove_tree(SCRATCH)


func test_missing_textures_are_reported_and_skipped() -> void:
	var manifest := _package()
	Builder.remove_tree(SCRATCH.path_join("textures"))
	var errors: Array[String] = []
	var built := Library.build(manifest, SCRATCH, errors)
	check(errors.size() == 2, "expected 2 errors, got %s" % [errors])
	check(built["asphalt_main"].albedo_texture == null, "no texture")
	Builder.remove_tree(SCRATCH)


func test_a_texture_name_leaving_the_package_is_refused() -> void:
	var manifest := _package()
	manifest["materials"][0]["maps"]["albedo"] = "../../x.png"
	var errors: Array[String] = []
	var built := Library.build(manifest, SCRATCH, errors)
	check(errors.size() == 1 and built["asphalt_main"].albedo_texture == null, "errors %s" % [errors])
	Builder.remove_tree(SCRATCH)


func test_build_gives_a_decal_id_the_blended_decal_material() -> void:
	var manifest := _package()
	manifest["materials"].append({"id": "road_decal", "class": "generic", "maps": {}, "params": {"alpha_cutoff": 0.4}})
	var errors: Array[String] = []
	var built := Library.build(manifest, SCRATCH, errors)
	check(built["road_decal"] is StandardMaterial3D, "decal is a standard material")
	check(built["road_decal"].transparency == BaseMaterial3D.TRANSPARENCY_ALPHA, "blended")
	Builder.remove_tree(SCRATCH)


func test_ground_shader_classes_get_a_tile_size_unless_they_have_one() -> void:
	var entry := {"class": "terrain", "params": {"roughness": 1.0}}
	var params: Dictionary = Library._with_ground_shader(entry, ["terrain"])
	check(params.has("tile_m") and is_equal_approx(params["tile_m"], Library.GROUND_TILE_M), "tile size added")
	check(not entry["params"].has("tile_m"), "the manifest entry is untouched")
	check(not Library._with_ground_shader(entry, ["grass"]).has("tile_m"), "other classes are left alone")
	var own := {"class": "terrain", "params": {"tile_m": 3.0}}
	check(is_equal_approx(Library._with_ground_shader(own, ["terrain"])["tile_m"], 3.0), "an own tile size stays")
	var card := {"class": "terrain", "params": {"alpha_cutoff": 0.5}}
	check(not Library._with_ground_shader(card, ["terrain"]).has("tile_m"), "cut-out cards keep their material")
