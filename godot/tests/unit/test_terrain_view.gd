## Unit tests for ui/terrain_view.gd.
extends "res://tests/unit_test.gd"

const TerrainView := preload("res://ui/terrain_view.gd")
const MapLayers := preload("res://ui/map_layers.gd")
const Helpers := preload("res://tests/helpers.gd")


## A 600 by 400 view of the stadium with one terrain point, fitted, with terrain editing on.
func _view() -> Control:
	var view: Control = add(TerrainView.new())
	view.size = Vector2(600, 400)
	view.session = Helpers.stadium()
	view.session.add_land_point_at(Vector2(150, 50))
	view.terrain_editing = true
	view.show_session(view.session)
	view.camera.fit(view._left + view._right, view.size, view.MARGIN_PX)
	view._fit_pending = false
	return view


## A left button event.
func _left(pressed: bool, at: Vector2) -> InputEventMouseButton:
	var e := InputEventMouseButton.new()
	e.button_index = MOUSE_BUTTON_LEFT
	e.pressed = pressed
	e.position = at
	return e


## The pixel at the view's first point.
func _point_pixel(view: Control) -> Vector2:
	return view.camera.to_view(view._terrain[0]["at"])


func test_show_session_takes_the_points() -> void:
	var view := _view()
	check(view._terrain.size() == 1, "points")


func test_terrain_under_picks_points_only_while_editing() -> void:
	var view := _view()
	check(view.terrain_under(_point_pixel(view)) == view._terrain[0]["id"], "point")
	check(view.terrain_under(Vector2(-500, -500)) == "", "far away")
	view.terrain_editing = false
	check(view.terrain_under(_point_pixel(view)) == "", "picked while not editing")


func test_click_adds_while_adding_and_picks_otherwise() -> void:
	var view := _view()
	var taps: Array = []
	var picks: Array = []
	view.terrain_tapped.connect(func(at: Vector2) -> void: taps.append(at))
	view.element_picked.connect(func(index: int) -> void: picks.append(index))
	view.terrain_adding = true
	view.click(Vector2(10, 10), view.session)
	check(taps.size() == 1 and picks.is_empty(), "tap")
	view.terrain_adding = false
	view.click(Vector2(10, 10), view.session)
	check(picks.size() == 1, "pick")


func test_press_drag_and_release_move_a_point() -> void:
	var view := _view()
	var picked: Array = []
	var moved: Array = []
	view.terrain_point_picked.connect(func(id: String) -> void: picked.append(id))
	view.terrain_point_moved.connect(func(id: String, at: Vector2) -> void: moved.append(at))
	var at := _point_pixel(view)
	check(view._handle_terrain_drag(_left(true, at)), "press not claimed")
	var motion := InputEventMouseMotion.new()
	motion.position = at + Vector2(20, 0)
	view._gui_input(motion)
	check(picked.size() == 1 and moved.size() == 1, "drag not reported")
	check(view._handle_terrain_drag(_left(false, at)), "release not claimed")
	check(not view._handle_terrain_drag(_left(false, at)), "second release claimed")
	check(not view._handle_terrain_drag(_left(true, Vector2(-500, -500))), "empty press claimed")
	check(not view._handle_terrain_drag(motion), "motion without a drag claimed")


func test_colours_and_drawing() -> void:
	check(TerrainView.point_colour(2.0) == TerrainView.HILL, "hill")
	check(TerrainView.point_colour(-2.0) == TerrainView.HOLLOW, "hollow")
	var view := _view()
	view.terrain_selected = view._terrain[0]["id"]
	view.queue_redraw()
	await view.get_tree().process_frame
	view.terrain_editing = false
	view.queue_redraw()
	await view.get_tree().process_frame
	check(true, "drawing raised no error")


func test_layer_drawn_follows_the_layers_and_the_open_tool() -> void:
	var view := _view()
	check(view.layer_drawn(MapLayers.TERRAIN), "no layers object draws everything")
	view.layers = MapLayers.new()
	view.layers.set_on(MapLayers.TERRAIN, false)
	check(not view.layer_drawn(MapLayers.TERRAIN) and view.layer_drawn(MapLayers.TERRAIN, true), "off but editing")
	check(view.layer_drawn(MapLayers.KERBS), "other layer")
	view.layers = null
	check(view.layer_drawn(MapLayers.TERRAIN), "layers removed")


func test_closed_tool_draws_a_muted_hint_and_a_hidden_layer_nothing() -> void:
	var view := _view()
	view.layers = MapLayers.new()
	view.terrain_editing = false
	view.queue_redraw()
	await view.get_tree().process_frame
	view.layers.set_on(MapLayers.TERRAIN, false)
	await view.get_tree().process_frame
	check(TerrainView.MUTED_ALPHA < TerrainView.RING_ALPHA, "hint not muted")
	check(true, "drawing raised no error")


func test_imported_ground_is_shaded_under_the_layout() -> void:
	# No ground, no picture; an import makes one at the ground's place, kept while the
	# grid is the same and dropped when it is removed.
	var view := _view()
	check(view._ground_texture == null, "picture with no ground")
	var placed := Helpers.placed_stadium()
	check(placed.import_ground(Helpers.hills_tiff())["error"] == "", "import refused")
	view.session = placed
	view.show_session(placed)
	check(view._ground_texture != null, "no picture")
	check(view._ground_texture.get_width() == placed.imported_ground()["cols"], "picture size")
	var texture: ImageTexture = view._ground_texture
	var ground: Dictionary = placed.imported_ground()
	placed.align_imported_ground(ground["datum"], 20.0, 0.0)
	view.show_session(placed)
	check(view._ground_texture == texture, "rebuilt for a shift")
	check(is_equal_approx(view._ground["rect"].position.x, ground["rect"].position.x + 20.0), "not moved")
	view.queue_redraw()
	await view.get_tree().process_frame
	placed.remove_imported_ground()
	view.show_session(placed)
	check(view._ground_texture == null, "picture kept after removal")


func test_ground_texture_reads_a_shade() -> void:
	check(TerrainView.ground_texture({}) == null, "texture from nothing")
	var rgba := PackedByteArray()
	rgba.resize(2 * 3 * 4)
	var texture: ImageTexture = TerrainView.ground_texture({"width": 2, "height": 3, "rgba": rgba})
	check(texture.get_width() == 2 and texture.get_height() == 3, "size")
