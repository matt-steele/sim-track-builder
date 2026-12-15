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
	check(not p.has_handle() and p.handle_position() == Vector3.ZERO, "handle")
	check(p.pick(Vector3(0, 10, 0), Vector3.DOWN, 0.0, 1.0) == TerrainPreview.PICK_NOTHING, "pick")
	check(p.drag_to(Vector3.ZERO, Vector3.DOWN).is_empty() and not p.end_drag(), "drag")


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


func test_kerbs_give_meshes_and_narrow_the_road() -> void:
	# The default kerbs come back as meshes; the road under them moves in, not out.
	var session := Helpers.stadium()
	check(session.place_default_kerbs() == "", "place kerbs")
	var p := TerrainPreview.new()
	var full: Dictionary = _preview().road_mesh()
	check(p.set_track(session) == "", "set_track")
	var meshes: Array = p.kerb_meshes()
	check(meshes.size() > 0, "no kerb meshes")
	var first: Dictionary = meshes[0]
	check(first["positions"].size() == first["uvs"].size() and first["indices"].size() % 3 == 0, "arrays")
	check(p.road_mesh()["positions"] != full["positions"], "road not cut")
	check(p.road_mesh()["positions"].size() == full["positions"].size(), "same rows")


func test_pick_places_then_drag_raises() -> void:
	# Click the ground well outside the stadium, then grab the knob from the side and lift it.
	var p := _preview()
	check(p.pick(Vector3(0, 100, -150), Vector3.DOWN, 0.0, 2.0) == TerrainPreview.PICK_MOVED, "move")
	check(p.has_handle(), "no handle")
	var at := p.handle_position()
	var eye := at + Vector3(60, 0, 0)
	check(p.pick(eye, at - eye, 0.0, 2.0) == TerrainPreview.PICK_GRABBED, "grab")
	var changed := p.drag_to(eye, at + Vector3(0, 6, 0) - eye)
	check(changed.size() > 0, "no tiles changed")
	check_near(p.handle_position().y, 6.0, "height", 0.01)
	check(p.end_drag(), "end drag")


func test_grab_and_place_are_separate() -> void:
	var p := _preview()
	check(not p.grab(Vector3(0, 100, -150), Vector3.DOWN, 0.0, 2.0), "grabbed with no handle")
	check(p.place(Vector3(0, 100, -150), Vector3.DOWN), "place")
	var at := p.handle_position()
	var eye := at + Vector3(60, 0, 0)
	check(p.grab(eye, at - eye, 0.0, 2.0) and p.end_drag(), "grab")
	check(not p.place(Vector3(0, 10, 0), Vector3.UP), "placed on the sky")
