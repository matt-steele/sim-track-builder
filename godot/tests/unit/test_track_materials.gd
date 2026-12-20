## Unit tests for ui/preview3d/track_materials.gd and the TrackShaders class it reads.
extends "res://tests/unit_test.gd"

const TrackMaterials := preload("res://ui/preview3d/track_materials.gd")

## A small texture side, so the tests do not spend time making full-size textures.
const TEST_SIDE := 8


## A factory that makes small textures.
func _materials() -> RefCounted:
	var made: RefCounted = TrackMaterials.new()
	made.texture_side = TEST_SIDE
	return made


func test_track_shaders_describe_the_road_as_exported() -> void:
	var d: Dictionary = TrackShaders.part_shading(TrackShaders.road_part())
	# The road is multilayer (T-165): its macro image, with the asphalt as a detail layer.
	check(d["shader"] == "res://shaders/track_multilayer.gdshader", "shader %s" % d["shader"])
	check_near(d["floats"]["ks_specular"], 0.1, "road specular")
	check_near(d["floats"]["ks_ambient"], 0.6, "road ambient")
	check(d["textures"]["tx_diffuse"] == "road_macro.dds", "road macro texture")
	check(d["textures"]["tx_detail_r"] == "road.dds", "road detail texture")
	check(d["emissive_uniform"] == "ks_emissive" and d["emissive"] == Color.BLACK, "emissive")
	check(TrackShaders.part_shading("lava").is_empty(), "unknown part")


func test_track_shaders_give_texture_pixels() -> void:
	var d: Dictionary = TrackShaders.texture_rgba("grass.dds", TEST_SIDE)
	check(d["width"] == TEST_SIDE and d["height"] == TEST_SIDE, "size")
	check(d["rgba"].size() == TEST_SIDE * TEST_SIDE * 4, "bytes")
	check(TrackShaders.texture_rgba("missing.dds", TEST_SIDE).is_empty(), "unknown texture")
	check(TrackShaders.land_part() == "land", "land part name")
	check(TrackShaders.kerb_part() == "kerb", "kerb part name")
	var kerb: Dictionary = TrackShaders.part_shading(TrackShaders.kerb_part())
	check(kerb["textures"].values().has("kerb.dds"), "kerb texture")
	# Walls (T-022): each kind has its own part, material and picture; the catch fence is cut out.
	var concrete: Dictionary = TrackShaders.part_shading("wall_concrete")
	var fence: Dictionary = TrackShaders.part_shading("wall_catchfence")
	check(concrete["textures"].values().has("wall_concrete.dds"), "wall texture")
	check(concrete["shader"] != fence["shader"], "the fence draws with a cut-out shader")
	check(TrackShaders.texture_rgba("wall_armco.dds", TEST_SIDE)["width"] == TEST_SIDE, "wall pixels")


func test_every_shader_variant_compiles() -> void:
	# Each family in each alpha mode must load, so any material the mapping picks can draw.
	for family in ["track_lit", "track_multilayer"]:
		for suffix in ["", "_cutout", "_blend"]:
			var path := "res://shaders/%s%s.gdshader" % [family, suffix]
			var shader: Shader = load(path)
			check(shader != null and shader.get_mode() == Shader.MODE_SPATIAL, path)
			check(not shader.get_shader_uniform_list().is_empty(), "%s has no uniforms" % path)
	var sky: Shader = load("res://shaders/track_sky.gdshader")
	check(sky != null and sky.get_mode() == Shader.MODE_SKY, "sky shader")
	var photo: Shader = load("res://shaders/track_sky_hdri.gdshader")
	check(photo != null and photo.get_mode() == Shader.MODE_SKY, "photo sky shader")


func test_for_part_builds_a_shader_material_with_values_and_texture() -> void:
	var made := _materials()
	var road: ShaderMaterial = made.for_part("road")
	check(road.shader.resource_path == "res://shaders/track_multilayer.gdshader", "road shader")
	check_near(road.get_shader_parameter("ks_specular"), 0.1, "specular set")
	var texture: Texture2D = road.get_shader_parameter("tx_diffuse")
	check(texture != null and texture.get_width() == TEST_SIDE, "texture bound")
	check(texture.get_image().has_mipmaps(), "mip maps")
	check(made.for_part("road") == road, "material reused")


func test_areas_share_textures_by_name() -> void:
	# The land and a grass area are both grass, so they share the one texture.
	var made := _materials()
	var land: ShaderMaterial = made.for_part("land")
	var grass: ShaderMaterial = made.for_part("grass")
	check(land.get_shader_parameter("tx_diffuse") == grass.get_shader_parameter("tx_diffuse"), "shared")
	var gravel: ShaderMaterial = made.for_part("gravel")
	check(gravel.get_shader_parameter("tx_diffuse") != land.get_shader_parameter("tx_diffuse"), "own texture")


func test_unknown_parts_and_missing_shaders_fall_back_to_grey() -> void:
	var made := _materials()
	var unknown: StandardMaterial3D = made.for_part("lava")
	check(unknown.albedo_color == TrackMaterials.FALLBACK_COLOUR, "unknown part")
	var missing: Material = made.build({"shader": "res://shaders/none.gdshader"})
	check(missing is StandardMaterial3D, "missing shader")


func test_texture_named_and_image_texture_handle_unknown_names() -> void:
	var made := _materials()
	check(made.texture_named("missing.dds") == null, "unknown name")
	check(TrackMaterials.image_texture({}) == null, "empty data")
	var data := {"width": 2, "height": 2, "rgba": PackedByteArray([255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 9, 9, 9, 255])}
	var texture := TrackMaterials.image_texture(data)
	check(texture.get_width() == 2 and texture.get_image().get_pixel(0, 0) == Color.RED, "pixels")


func test_set_road_macro_draws_the_tracks_wear_or_the_plain_macro() -> void:
	# The road's macro uniform takes the given image; an empty one puts the plain one back.
	var made := _materials()
	var road: ShaderMaterial = made.for_part("road")
	var plain: Texture2D = road.get_shader_parameter("tx_diffuse")
	var rgba := PackedByteArray()
	for i in 16:
		rgba.append_array(PackedByteArray([120, 120, 120, 255]))
	made.set_road_macro({"width": 4, "height": 4, "rgba": rgba})
	var worn: Texture2D = road.get_shader_parameter("tx_diffuse")
	check(worn != plain and worn.get_width() == 4, "wear drawn")
	check_near(worn.get_image().get_pixel(1, 1).r, 120.0 / 255.0, "wear pixels")
	made.set_road_macro({})
	check(road.get_shader_parameter("tx_diffuse") == plain, "plain macro back")
	check(road.get_shader_parameter("tx_detail_r") == made.texture_named("road.dds"), "details kept")


func test_set_kerb_texture_draws_the_kerbs_colour_patterns_or_the_plain_texture() -> void:
	var made := _materials()
	var kerb: ShaderMaterial = made.for_part(TrackShaders.kerb_part())
	var uniform := ""
	var textures: Dictionary = TrackShaders.part_shading(TrackShaders.kerb_part())["textures"]
	for name in textures:
		if textures[name] == "kerb.dds":
			uniform = name
	check(uniform != "", "the kerb has no texture")
	var plain: Texture2D = kerb.get_shader_parameter(uniform)
	var rgba := PackedByteArray()
	for i in 16:
		rgba.append_array(PackedByteArray([0, 0, 250, 255]))
	made.set_kerb_texture({"width": 4, "height": 4, "rgba": rgba})
	var own: Texture2D = kerb.get_shader_parameter(uniform)
	check(own != plain and own.get_width() == 4, "own texture drawn")
	made.set_kerb_texture({})
	check(kerb.get_shader_parameter(uniform) == plain, "plain texture back")


func test_set_land_macro_lays_the_photo_by_world_position_or_puts_the_plain_macro_back() -> void:
	var made := _materials()
	var land: ShaderMaterial = made.for_part(TrackShaders.land_part())
	var uniform := ""
	var textures: Dictionary = TrackShaders.part_shading(TrackShaders.land_part())["textures"]
	for name in textures:
		if textures[name] == "land_macro.dds":
			uniform = name
	check(uniform != "", "the land has no macro")
	var plain: Texture2D = land.get_shader_parameter(uniform)
	check_near(land.get_shader_parameter("plan_macro_size"), 0.0, "no square before a photo")
	var rgba := PackedByteArray()
	for i in 16:
		rgba.append_array(PackedByteArray([60, 120, 30, 255]))
	made.set_land_macro({"width": 4, "height": 4, "rgba": rgba, "min_x": -100.0, "min_z": -50.0, "size_m": 400.0})
	var photo: Texture2D = land.get_shader_parameter(uniform)
	check(photo != plain and photo.get_width() == 4, "photo drawn")
	check_near(photo.get_image().get_pixel(1, 1).g, 120.0 / 255.0, "photo pixels")
	check(land.get_shader_parameter("plan_macro_origin") == Vector2(-100.0, -50.0), "origin")
	check_near(land.get_shader_parameter("plan_macro_size"), 400.0, "size")
	# A material made after the photo arrived gets it too.
	var area: ShaderMaterial = made.for_part("grass")
	check_near(area.get_shader_parameter("plan_macro_size"), 400.0, "late material")
	made.set_land_macro({})
	check(land.get_shader_parameter(uniform) == plain, "plain macro back")
	check_near(land.get_shader_parameter("plan_macro_size"), 0.0, "square cleared")


func test_set_land_macro_picks_a_detail_texture_per_class_from_the_photos_mask() -> void:
	var made := _materials()
	var land: ShaderMaterial = made.for_part(TrackShaders.land_part())
	var plain_mask: Texture2D = land.get_shader_parameter("tx_mask")
	var grass: Texture2D = land.get_shader_parameter("tx_detail_r")
	check(land.get_shader_parameter("tx_detail_g") == grass, "one detail without a photo")
	var colour := PackedByteArray()
	for i in 16:
		colour.append_array(PackedByteArray([60, 120, 30, 255]))
	var mask_rgba := PackedByteArray()
	for i in 4:
		mask_rgba.append_array(PackedByteArray([0, 255, 0, 0]))
	var mask := {"width": 2, "height": 2, "rgba": mask_rgba}
	made.set_land_macro({"width": 4, "height": 4, "rgba": colour, "mask": mask, "min_x": 0.0, "min_z": 0.0, "size_m": 100.0})
	var picked: Texture2D = land.get_shader_parameter("tx_mask")
	check(picked != plain_mask and picked.get_width() == 2, "the photo's mask drawn")
	check_near(picked.get_image().get_pixel(0, 0).g, 1.0, "mask pixels")
	check(land.get_shader_parameter("tx_detail_r") == grass, "grass stays the first layer")
	var dirt: Texture2D = land.get_shader_parameter("tx_detail_g")
	check(dirt != grass, "dirt is the second layer")
	check(land.get_shader_parameter("tx_detail_b") != dirt, "scrub is the third")
	check(land.get_shader_parameter("tx_detail_a") != dirt, "gravel is the fourth")
	check(land.get_shader_parameter("tx_detail_nm") != null, "normal map kept")
	# Without the photo the plain mask and one detail come back.
	made.set_land_macro({})
	check(land.get_shader_parameter("tx_mask") == plain_mask, "plain mask back")
	check(land.get_shader_parameter("tx_detail_g") == grass, "one detail again")


func test_photo_land_textures_name_a_texture_for_every_detail_layer() -> void:
	var table: Dictionary = TrackShaders.photo_land_textures()
	var layers := ["tx_detail_r", "tx_detail_g", "tx_detail_b", "tx_detail_a"]
	var seen := {}
	for uniform in layers:
		check(table.has(uniform), "%s named" % uniform)
		seen[table[uniform]] = true
	check(seen.size() == 4, "four different details")


func test_set_ground_swaps_the_land_texture_on_built_materials() -> void:
	var made := _materials()
	var land: ShaderMaterial = made.for_part(TrackShaders.land_part())
	var uniform := ""
	var textures: Dictionary = TrackShaders.part_shading(TrackShaders.land_part())["textures"]
	for name in textures:
		if textures[name] in TrackShaders.ground_texture_names():
			uniform = name
	check(uniform != "", "the land has no ground texture")
	var before: Texture2D = land.get_shader_parameter(uniform)
	check(not made.set_ground(""), "the lawn is already shown")
	check(made.set_ground("dry_dirt"), "change not reported")
	var after: Texture2D = land.get_shader_parameter(uniform)
	check(after != before, "texture was not replaced")
	check(not made.set_ground("dry_dirt"), "same ground reported as a change")
	check(made.set_ground("dry_dirt#336699"), "a picked colour is a change")
	check(TrackShaders.texture_rgba_on("grass.dds", TEST_SIDE, "dry_dirt#336699")["rgba"] != TrackShaders.texture_rgba_on("grass.dds", TEST_SIDE, "dry_dirt")["rgba"], "colour changes the grass")
	# A texture that does not follow the ground is kept.
	var road: Material = made.for_part(TrackShaders.road_part())
	check(road is ShaderMaterial, "road material")
	var names: PackedStringArray = TrackShaders.ground_texture_names()
	check(names.size() == 2 and "grass.dds" in names, "ground texture names")
	check(TrackShaders.texture_rgba_on("grass.dds", TEST_SIDE, "scrub")["rgba"] != TrackShaders.texture_rgba("grass.dds", TEST_SIDE)["rgba"], "scrub differs from lawn")
	check(TrackShaders.texture_rgba_on("grass.dds", TEST_SIDE, "nonsense")["rgba"] == TrackShaders.texture_rgba("grass.dds", TEST_SIDE)["rgba"], "unknown ground is the lawn")
