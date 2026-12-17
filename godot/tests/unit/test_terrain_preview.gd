## Unit tests for the TerrainPreview extension class (terrain_api.rs).
extends "res://tests/unit_test.gd"

const Helpers := preload("res://tests/helpers.gd")


## A preview of the closed stadium.
func _preview() -> TerrainPreview:
	var p := TerrainPreview.new()
	check(p.set_track(Helpers.stadium()) == "", "set_track failed")
	return p


func test_empty_preview_has_nothing() -> void:
	var p := TerrainPreview.new()
	check(p.tile_columns() == 0 and p.tile_rows() == 0, "tiles")
	check(p.tile_mesh(0).is_empty() and p.tile_mesh(-1).is_empty(), "tile mesh")
	check(p.road_mesh()["indices"].is_empty(), "road")
	check(p.kerb_meshes().is_empty(), "kerbs")
	check(p.pit_mesh().is_empty() and p.pit_paint_meshes().is_empty(), "pit lane")
	check(p.wall_meshes().is_empty(), "walls")
	check(not p.ground_hit(Vector3(0, 10, 0), Vector3.DOWN)["hit"], "ground hit")


func test_set_track_gives_tiles_and_road() -> void:
	var p := _preview()
	check(p.tile_columns() > 0 and p.tile_rows() > 0, "no tiles")
	var tile: Dictionary = p.tile_mesh(0)
	check(tile["positions"].size() == tile["normals"].size(), "normals")
	check(tile["uvs"].size() == tile["positions"].size(), "uvs")
	check(tile["indices"].size() % 3 == 0 and tile["indices"].size() > 0, "indices")
	check(p.tile_mesh(p.tile_columns() * p.tile_rows()).is_empty(), "past the end")
	check(p.road_mesh()["positions"].size() > 100, "road strip")
	check(p.kerb_meshes().is_empty(), "no kerbs yet")


func test_kerbs_give_meshes_beside_the_full_road() -> void:
	# The default kerbs come back as meshes; the road keeps its full width beside them.
	var session := Helpers.stadium()
	check(session.place_default_kerbs() == "", "place kerbs")
	var p := TerrainPreview.new()
	var full: Dictionary = _preview().road_mesh()
	check(p.set_track(session) == "", "set_track")
	var meshes: Array = p.kerb_meshes()
	check(meshes.size() > 0, "no kerb meshes")
	var first: Dictionary = meshes[0]
	check(first["positions"].size() == first["uvs"].size() and first["indices"].size() % 3 == 0, "arrays")
	check(p.road_mesh()["positions"] == full["positions"], "road was cut")


func test_ground_hit_finds_the_ground_and_moves_nothing() -> void:
	# A ray down onto the ground well outside the stadium lands on it; one into the sky misses.
	var p := _preview()
	var hit: Dictionary = p.ground_hit(Vector3(0, 100, -150), Vector3.DOWN)
	check(hit["hit"] and absf(hit["at"].z + 150.0) < 1.0, "ground not hit")
	check(not p.ground_hit(Vector3(0, 10, 0), Vector3.UP)["hit"], "hit the sky")
