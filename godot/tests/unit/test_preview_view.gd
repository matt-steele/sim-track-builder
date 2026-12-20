## Unit tests for ui/preview3d/preview_view.gd.
extends "res://tests/unit_test.gd"

const PreviewView := preload("res://ui/preview3d/preview_view.gd")
const Helpers := preload("res://tests/helpers.gd")


## A 600 by 400 preview showing the stadium.
func _view() -> SubViewportContainer:
	var view: SubViewportContainer = add(PreviewView.new())
	view.size = Vector2(600, 400)
	view.show_session(Helpers.stadium())
	return view


## A mouse button event at `at`.
func _button(index: MouseButton, pressed: bool, at := Vector2.ZERO, shift := false) -> InputEventMouseButton:
	var e := InputEventMouseButton.new()
	e.button_index = index
	e.pressed = pressed
	e.position = at
	e.shift_pressed = shift
	return e


## A mouse motion event at `at`, moved by `relative`.
func _motion(at: Vector2, relative := Vector2.ZERO) -> InputEventMouseMotion:
	var e := InputEventMouseMotion.new()
	e.position = at
	e.relative = relative
	return e


func test_init_builds_the_scene() -> void:
	var view: SubViewportContainer = add(PreviewView.new())
	check(view.stretch and view.viewport.own_world_3d, "viewport")
	check(view.camera.get_parent() == view.viewport, "camera")
	check(view.trees.get_parent() == view.world and view.trees.track_materials == view.track_materials, "trees")
	check(view._hint.text == PreviewView.HINT_TEXT, "hint")


func test_environment_sets_the_sky() -> void:
	var view: SubViewportContainer = add(PreviewView.new())
	var world: WorldEnvironment = view._environment()
	check(world.environment.background_mode == Environment.BG_SKY, "sky background")
	var sky_material: ShaderMaterial = world.environment.sky.sky_material
	check(sky_material.shader == PreviewView.SKY_SHADER, "track sky shader")
	check(world.environment.ambient_light_source == Environment.AMBIENT_SOURCE_SKY, "ambient comes from the sky")
	world.free()


func test_road_and_ground_use_the_shared_track_materials() -> void:
	# Every preview shares one set, so the textures are made once per run.
	var view := _view()
	check(view.track_materials == PreviewView.shared_materials(), "shared")
	var other: SubViewportContainer = PreviewView.new()
	check(other.track_materials == view.track_materials, "same for a second preview")
	other.free()
	var road: ShaderMaterial = view.road.material_override
	check(road == view.track_materials.for_part("road"), "road material")
	# The ground is a copy of the shared land material (so the relief overlay can chain on).
	var land: ShaderMaterial = view.tiles[0].material_override
	check(land.shader == view.track_materials.for_part("land").shader, "land material")
	check(view.areas.track_materials == view.track_materials, "areas share them")


func test_the_road_draws_the_tracks_wear_once_painted() -> void:
	# The wear is painted on a worker after a redraw; once it arrives the road's macro
	# is the track's own, four times the texture side (T-175), darker along the line.
	var view := _view()
	view.finish_ground()
	var road: ShaderMaterial = view.road.material_override
	var worn: Texture2D = road.get_shader_parameter("tx_diffuse")
	check(worn.get_width() == view.track_materials.texture_side * 4, "macro size %d" % worn.get_width())
	check(view.wear.image_rgba().has("rgba"), "wear painted")
	# Nothing new arrives until the next edit.
	check(not view.wear.poll(), "no second image")
	view.update_track()
	view.finish_ground()
	check(road.get_shader_parameter("tx_diffuse") != worn, "a new image after an edit")
	view.track_materials.set_road_macro({})


func test_the_ground_tiles_follow_the_ground_material_and_the_site_photo() -> void:
	# The tiles draw a copy of the land material, so a change must be copied to them (T-216, T-218).
	var session := Helpers.stadium()
	var view: SubViewportContainer = add(PreviewView.new())
	view.size = Vector2(600, 400)
	view.show_session(session)
	view.finish_ground()
	var uniform := ""
	var textures: Dictionary = TrackShaders.part_shading(TrackShaders.land_part())["textures"]
	for name in textures:
		if textures[name] == "land_macro.dds":
			uniform = name
	var tile: ShaderMaterial = view.tiles[0].material_override
	check_near(tile.get_shader_parameter("plan_macro_size"), 0.0, "no photo yet")
	# A photo over the stadium, chosen as the ground.
	var image := Image.create_empty(8, 8, false, Image.FORMAT_RGB8)
	image.fill(Color.OLIVE)
	var bytes := image.save_jpg_to_buffer(0.9)
	check(session.load_photo(bytes, "image/jpeg", 8, 8) == "", "photo")
	check(session.set_ground_material("site_photo") == "", "ground")
	view.rebuild()
	view.finish_ground()
	tile = view.tiles[0].material_override
	check(tile.get_shader_parameter("plan_macro_size") > 0.0, "the tile has no photo square")
	check(tile.get_shader_parameter(uniform).get_width() == view.track_materials.texture_side * 2, "photo macro size")


func test_show_session_draws_and_frames_when_visible() -> void:
	var view := _view()
	check(view.tiles.size() == view.preview.tile_columns() * view.preview.tile_rows(), "tiles")
	check(view.tiles[0].mesh != null and view.road.mesh != null, "meshes")
	check(view.orbit.distance > 100.0, "not framed")


func test_kerbs_are_drawn_with_the_kerb_material_and_removed() -> void:
	# Placing kerbs and redrawing adds one instance per kerb mesh; removing them frees those.
	var view := _view()
	check(view.kerbs.is_empty(), "kerbs before placing")
	check(view._session.place_default_kerbs() == "", "place kerbs")
	view.update_track()
	check(view.kerbs.size() == view.preview.kerb_meshes().size() and view.kerbs.size() > 0, "kerb instances")
	check(view.kerbs[0].material_override == view.track_materials.for_part("kerb"), "kerb material")
	check(view.kerbs[0].mesh != null and view.kerbs[0].get_parent() == view._kerb_root, "kerb mesh")
	for kerb: Dictionary in view._session.kerbs():
		view._session.remove_kerb(kerb["id"])
	view.rebuild()
	check(view.kerbs.is_empty(), "kerbs after removing")


func test_the_pit_lane_is_drawn_in_the_road_material_and_removed() -> void:
	# Adding a pit lane and redrawing gives the lane a mesh; removing it clears the mesh.
	var view := _view()
	check(view.pit_lane.mesh == null, "pit lane before adding")
	check(view._session.add_pit_lane(0) == "", "add pit lane")
	view.update_track()
	check(view.pit_lane.mesh != null, "pit lane mesh")
	check(view.pit_lane.material_override == view.track_materials.for_part("road"), "pit lane material")
	check(view.pit_lane.get_parent() == view.world, "pit lane parent")
	# A new lane is painted: lane lines and box outlines in yellow and white.
	check(view.pit_paint.size() == view.preview.pit_paint_meshes().size() and view.pit_paint.size() > 1, "paint instances")
	check(view.pit_paint[0].material_override == view.track_materials.for_part("paint_yellow"), "yellow paint material")
	check(view.pit_paint[0].mesh != null and view.pit_paint[0].get_parent() == view._pit_paint_root, "paint mesh")
	check(view._session.remove_pit_lane() == "", "remove pit lane")
	view.rebuild()
	# Only the white edge line along the road is left, and without it there is no paint.
	check(view.pit_lane.mesh == null, "pit lane after removing")
	check(view.pit_paint.size() == 1 and view.pit_paint[0].material_override == view.track_materials.for_part("paint_white"), "edge line paint only")
	check(view._session.set_edge_lines(false) == "", "edge line off")
	view.rebuild()
	check(view.pit_paint.is_empty(), "no paint without a lane or the edge line")


func test_walls_are_drawn_in_their_kind_material_and_removed() -> void:
	# Adding a wall and redrawing adds instances for its meshes; removing it frees them.
	var view := _view()
	# The boundary wall is switched off so only the added wall is counted.
	check(view._session.set_boundary_wall(false) == "", "switch the boundary wall off")
	view.update_track()
	check(view.walls.is_empty(), "walls before adding")
	var edge: PackedVector2Array = view._session.edge(0)
	var made: Dictionary = view._session.add_wall_between("armco", edge[2], edge[10], true)
	check(made["id"] != "", "add wall")
	view.update_track()
	check(view.walls.size() == view.preview.wall_meshes().size() and view.walls.size() > 0, "wall instances")
	check(view.walls[0].material_override == view.track_materials.for_part("wall_armco"), "armco material")
	check(view.walls[0].mesh != null and view.walls[0].get_parent() == view._wall_root, "wall mesh")
	# Changing the kind swaps the material on the same instances.
	check(view._session.set_wall_kind(made["id"], "concrete") == "", "change kind")
	view.update_track()
	check(view.walls[0].material_override == view.track_materials.for_part("wall_concrete"), "concrete material")
	check(view._session.remove_wall(made["id"]) == "", "remove wall")
	view.rebuild()
	check(view.walls.is_empty(), "walls after removing")


func test_the_boundary_wall_is_collision_only_so_it_is_not_drawn() -> void:
	# The wall round the land's edge stops a car but is not drawn (T-217).
	var view := _view()
	check(view.walls.is_empty(), "boundary wall drawn")
	check(view._session.set_boundary_wall(false) == "", "switch off")
	view.update_track()
	check(view.walls.is_empty(), "walls after switching off")


func test_hidden_preview_waits_until_shown() -> void:
	var view: SubViewportContainer = add(PreviewView.new())
	view.visible = false
	view.show_session(Helpers.stadium())
	check(view.tiles.is_empty() and view._dirty, "drew while hidden")
	view.visible = true
	view._notification(Control.NOTIFICATION_VISIBILITY_CHANGED)
	check(not view.tiles.is_empty() and not view._dirty, "not drawn when shown")


func test_rebuild_reports_errors_and_reuses_tiles() -> void:
	var view: SubViewportContainer = add(PreviewView.new())
	check(view.rebuild() == "no track", "no track")
	view.show_session(Helpers.stadium())
	var first: MeshInstance3D = view.tiles[0]
	check(view.rebuild() == "" and view.tiles[0] == first, "tiles not reused")


func test_rebuild_tiles_trims_extra_tiles() -> void:
	var view := _view()
	var count: int = view.tiles.size()
	var extra := MeshInstance3D.new()
	view._terrain_root.add_child(extra)
	view.tiles.append(extra)
	view._rebuild_tiles()
	check(view.tiles.size() == count, "extra tile kept")


func test_update_tile_ignores_bad_indexes() -> void:
	var view := _view()
	view.tiles[0].mesh = null
	view.update_tile(0)
	view.update_tile(-1)
	view.update_tile(view.tiles.size())
	check(view.tiles[0].mesh != null, "not refilled")


func test_frame_targets_the_track_and_skips_an_empty_scene() -> void:
	var view := _view()
	view.orbit.target = Vector3(9999, 0, 9999)
	view.frame()
	check(view.orbit.target.distance_to(Vector3(9999, 0, 9999)) > 100.0, "not reframed")
	var empty: SubViewportContainer = add(PreviewView.new())
	var before: Vector3 = empty.orbit.target
	empty.frame()
	check(empty.orbit.target == before, "framed nothing")


func test_apply_camera_follows_the_orbit() -> void:
	var view := _view()
	view.orbit.distance = 321.0
	view._apply_camera()
	check(view.camera.transform.is_equal_approx(view.orbit.transform()), "camera")


func test_gui_input_and_handle_input_route_events() -> void:
	var view := _view()
	var yaw: float = view.orbit.yaw
	view._gui_input(_button(MOUSE_BUTTON_RIGHT, true))
	view._gui_input(_motion(Vector2(10, 10), Vector2(5, 0)))
	check(view.orbit.yaw != yaw, "right drag through gui input did not turn")
	var key := InputEventKey.new()
	key.pressed = true
	key.keycode = KEY_F
	check(view.handle_input(key), "F not handled")
	key.keycode = KEY_A
	check(not view.handle_input(key), "other key handled")
	check(not view.handle_input(InputEventMouseButton.new()), "button 0 handled")


func test_trackpad_pinch_and_scroll_move_the_camera() -> void:
	var view := _view()
	var d: float = view.orbit.distance
	var pinch := InputEventMagnifyGesture.new()
	pinch.factor = 2.0
	check(view.handle_input(pinch), "pinch not handled")
	check_near(view.orbit.distance, d / 2.0, "pinch did not zoom in", 0.5)
	check(view.camera.transform.is_equal_approx(view.orbit.transform()), "camera not moved")
	var target: Vector3 = view.orbit.target
	var scroll := InputEventPanGesture.new()
	scroll.delta = Vector2(1, 0)
	check(view.handle_input(scroll) and view.orbit.target != target, "two-finger scroll did not pan")


func test_left_drag_on_the_ground_pans() -> void:
	var view := _view()
	var target: Vector3 = view.orbit.target
	var from: Vector2 = view.camera.unproject_position(target + Vector3(0, 0, -200))
	view.handle_input(_button(MOUSE_BUTTON_LEFT, true, from))
	check(view.handle_input(_motion(from + Vector2(30, 0), Vector2(30, 0))), "drag not used")
	view.handle_input(_button(MOUSE_BUTTON_LEFT, false, from + Vector2(30, 0)))
	check(view.orbit.target != target, "left drag did not pan")


## The preview in elevation mode with one point 100 m along the stadium, seen from
## low down outside it so the knobs are easy to aim at.
func _elevation_view() -> SubViewportContainer:
	var view := _view()
	var s: TrackSession = view._session
	s.add_elevation_at(s.road_hit(Vector3(-152, 50, 0), Vector3.DOWN)["at"])
	view.elevation_editing = true
	var p: Dictionary = s.elevation_points()[0]
	view.orbit.target = p["centre"]
	view.orbit.pitch = view.orbit.MIN_PITCH
	view.orbit.distance = 60.0
	view._apply_camera()
	return view


func test_elevation_mode_shows_knobs_and_its_hint() -> void:
	var view := _elevation_view()
	check(view.knobs.visible and view.knobs.points.size() == 1, "knobs")
	check(view._hint.text == PreviewView.HINT_ELEVATION_TEXT, "hint")
	view.elevation_selected = view.knobs.points[0]["id"]
	check(view.knobs.selected == view.elevation_selected, "selection")
	view.elevation_adding = true
	view.elevation_editing = false
	check(not view.knobs.visible and not view.elevation_adding, "not turned off")
	check(view._hint.text == PreviewView.HINT_TEXT, "hint kept")


func test_dragging_a_knob_raises_the_road_live() -> void:
	var view := _elevation_view()
	var picked := [""]
	var edited := [0]
	view.elevation_picked.connect(func(id: String) -> void: picked[0] = id)
	view.elevation_edited.connect(func() -> void: edited[0] += 1)
	var p: Dictionary = view.knobs.points[0]
	var eye: Vector3 = view.camera.transform.origin
	var knob: Vector3 = view.knobs.part_position(p, "right", eye)
	var press_px: Vector2 = view.camera.unproject_position(knob)
	check(view.handle_input(_button(MOUSE_BUTTON_LEFT, true, press_px)), "press")
	check(view._elevation_dragging and picked[0] == p["id"], "not grabbed")
	var up_px: Vector2 = view.camera.unproject_position(knob + Vector3(0, 4, 0))
	check(view.handle_input(_motion(up_px)), "drag")
	check(view._session.elevation_points()[0]["right_m"] > 1.0, "not raised")
	check(view.handle_input(_button(MOUSE_BUTTON_LEFT, false, up_px)), "release")
	check(not view._elevation_dragging and edited[0] == 1, "drag not ended")


func test_a_press_and_release_without_moving_reports_no_edit() -> void:
	var view := _elevation_view()
	var edited := [0]
	view.elevation_edited.connect(func() -> void: edited[0] += 1)
	var p: Dictionary = view.knobs.points[0]
	var px: Vector2 = view.camera.unproject_position(view.knobs.part_position(p, "slide", view.camera.transform.origin))
	view._on_left(true, px)
	view._on_left(false, px)
	check(edited[0] == 0, "an unmoved grab reported an edit")


func test_adding_clicks_put_a_point_on_the_road() -> void:
	var view := _elevation_view()
	var added := [""]
	view.elevation_added.connect(func(id: String) -> void: added[0] = id)
	# A click while not adding does nothing; while adding, it adds where the road is.
	var road_px: Vector2 = view.camera.unproject_position(view._session.elevation_points()[0]["centre"] + Vector3(20, 0, 0))
	view._on_left(true, road_px)
	view._on_left(false, road_px)
	check(added[0] == "", "added without adding on")
	view.elevation_adding = true
	view._on_left(true, road_px)
	view._on_left(false, road_px)
	check(added[0] != "" and view._session.elevation_points().size() == 2, "not added")
	check(view._add_elevation(view.camera.transform.origin, Vector3.UP) == "", "added in the sky")


func test_elevation_without_a_track_is_ignored() -> void:
	var view: SubViewportContainer = add(PreviewView.new())
	view.elevation_editing = true
	check(not view._on_left_elevation(true, Vector2.ZERO, Vector3.ZERO, Vector3.DOWN), "used with no track")
	view.update_track()
	check(view.road.mesh == null, "drew with no track")


func test_drag_elevation_with_nothing_grabbed_changes_nothing() -> void:
	var view := _elevation_view()
	var before: Array = view._session.elevation_points()
	check(view._drag_elevation(Vector2(10, 10)), "not handled")
	check(view._session.elevation_points() == before, "changed")


## A preview of the stadium with gravel trap `a1`, in drivable area editing mode.
func _runoff_view() -> SubViewportContainer:
	var session := Helpers.stadium()
	Helpers.add_area(session)
	var view: SubViewportContainer = add(PreviewView.new())
	view.size = Vector2(600, 400)
	view.show_session(session)
	view.runoff_editing = true
	return view


func test_areas_are_drawn_and_their_knobs_show_while_editing() -> void:
	var view := _runoff_view()
	check(view.areas._meshes.size() == 1 and view.areas._meshes[0].mesh != null, "ground")
	check(view.areas.knobs.size() == 2, "knobs")
	check(view._hint.text == PreviewView.HINT_RUNOFF_TEXT, "hint")
	view.runoff_selected = "a1/1"
	check(view.areas.selected == "a1/1", "selection")
	view.elevation_editing = true
	check(view._hint.text == PreviewView.HINT_ELEVATION_TEXT, "elevation hint wins")
	view.elevation_editing = false
	view.runoff_editing = false
	check(view.areas.knobs.is_empty() and view._hint.text == PreviewView.HINT_TEXT, "off")
	check(view.areas._meshes.size() == 1, "ground hidden when not editing")


func test_a_click_on_bare_ground_while_editing_areas_reports_no_pick() -> void:
	var view := _runoff_view()
	var picked := [0]
	view.runoff_picked.connect(func(_id: String) -> void: picked[0] += 1)
	var pixel := Vector2(300, 380)
	check(view.handle_input(_button(MOUSE_BUTTON_LEFT, true, pixel)), "press used")
	check(view.handle_input(_button(MOUSE_BUTTON_LEFT, false, pixel)), "release used")
	check(picked[0] == 0, "bare ground reported a pick")


func test_dragging_an_area_knob_raises_its_point_live() -> void:
	var view := _runoff_view()
	var picked := [""]
	var edited := [0]
	view.runoff_picked.connect(func(id: String) -> void: picked[0] = id)
	view.runoff_edited.connect(func() -> void: edited[0] += 1)
	var knob: Dictionary = view.areas.knobs[0]
	var eye: Vector3 = view.camera.transform.origin
	var size: float = view.areas.size_for(knob["at"], eye)
	var top: Vector3 = knob["at"] + Vector3.UP * view.areas.STALK_LENGTH * size
	var press_px: Vector2 = view.camera.unproject_position(top)
	check(view.handle_input(_button(MOUSE_BUTTON_LEFT, true, press_px)), "press")
	check(view._runoff_dragging and picked[0] == knob["id"], "not grabbed")
	var up_px: Vector2 = view.camera.unproject_position(top + Vector3(0, 3, 0))
	check(view.handle_input(_motion(up_px)), "drag")
	var info: Dictionary = view._session.runoff_handle_info(knob["id"])
	check(info["height_offset_m"] > 1.0, "not raised: %s" % info["height_offset_m"])
	check(view.handle_input(_button(MOUSE_BUTTON_LEFT, false, up_px)), "release")
	check(not view._runoff_dragging and edited[0] == 1, "drag not ended")
	# A press and release without moving reports no edit.
	view._on_left_runoff(true, press_px, view.camera.project_ray_origin(press_px), view.camera.project_ray_normal(press_px))
	view._on_left_runoff(false, press_px, Vector3.ZERO, Vector3.DOWN)
	check(edited[0] == 1, "an unmoved grab reported an edit")
	check(view._drag_runoff(Vector2(10, 10)), "a drag with nothing grabbed is still handled")


func test_sync_areas_without_a_track_does_nothing() -> void:
	var view: SubViewportContainer = add(PreviewView.new())
	view.runoff_editing = true
	view._sync_areas()
	check(view.areas._meshes.is_empty() and view.areas.knobs.is_empty(), "drew with no track")


func test_sync_area_knobs_without_a_track_does_nothing() -> void:
	var view: SubViewportContainer = add(PreviewView.new())
	view._sync_area_knobs()
	check(view.areas.knobs.is_empty() and not view._dirty, "drew with no track")


func test_selecting_an_area_point_keeps_the_ground_meshes() -> void:
	# Solving the ground is the costly part on a big track, so a selection must not redo it.
	var view := _runoff_view()
	var ground: Mesh = view.areas._meshes[0].mesh
	view.runoff_selected = "a1/1"
	view.runoff_editing = false
	check(view.areas._meshes[0].mesh == ground, "the ground was rebuilt")
	check(view.areas.selected == "a1/1" and view.areas.knobs.is_empty(), "knobs not redrawn")


func test_setting_an_unchanged_editing_state_redraws_nothing() -> void:
	var view := _runoff_view()
	view.runoff_selected = "a1/0"
	view.elevation_selected = ""
	var knob: Node3D = view.areas._knob_nodes[0]
	view.runoff_editing = true
	view.runoff_selected = "a1/0"
	view.elevation_editing = false
	view.elevation_selected = ""
	check(view.areas._knob_nodes[0] == knob, "the knobs were redrawn")
	check(not view._dirty, "marked out of date")


func test_a_hidden_preview_waits_until_shown_to_redraw() -> void:
	# The editor passes the editing state on every refresh, also while the map is showing.
	var view := _runoff_view()
	view.runoff_editing = false
	view.visible = false
	var ground: Mesh = view.areas._meshes[0].mesh
	view.runoff_editing = true
	view.runoff_selected = "a1/1"
	check(view.areas._meshes[0].mesh == ground and view.areas.knobs.is_empty(), "drew while hidden")
	check(view._dirty, "not marked out of date")
	view.visible = true
	check(view.areas.knobs.size() == 2 and view.areas.selected == "a1/1", "not redrawn when shown")
	check(not view._dirty, "still out of date")


func test_a_hidden_preview_does_not_redraw_elevation_points() -> void:
	var view := _elevation_view()
	view.visible = false
	var shown: Array = view.knobs.points
	view.elevation_selected = shown[0]["id"]
	check(view.knobs.selected == "" and view._dirty, "drew while hidden")
	view.visible = true
	check(view.knobs.selected == shown[0]["id"], "not redrawn when shown")


func test_a_redraw_keeps_the_ground_tiles_an_edit_did_not_change() -> void:
	# A kerb changes no ground, so no tile is rebuilt; raising the road rebuilds some.
	var view := _view()
	var session: TrackSession = view._session
	var before: Array[Mesh] = []
	for tile in view.tiles:
		before.append(tile.mesh)
	session.place_default_kerbs()
	check(view.rebuild() == "", "rebuild failed")
	check(view.preview.changed_tiles().is_empty(), "a kerb changed the ground")
	var kept := 0
	for i in view.tiles.size():
		kept += 1 if view.tiles[i].mesh == before[i] else 0
	check(kept == view.tiles.size(), "tiles were rebuilt for a kerb edit")
	check(not view.kerbs.is_empty(), "the kerbs were not drawn")
	session.add_elevation_at(session.road_hit(Vector3(-152, 50, 0), Vector3.DOWN)["at"])
	session.set_elevation_height(session.elevation_points()[0]["id"], "both", 6.0)
	check(view.rebuild() == "", "rebuild failed")
	# The hill's ground is fitted on the worker (T-183); wait for it.
	view.finish_ground()
	var changed: PackedInt32Array = view.preview.changed_tiles()
	check(not changed.is_empty(), "a hill changed no ground")
	for index in changed:
		check(view.tiles[index].mesh != before[index], "changed tile %d was not redrawn" % index)


func test_sync_tiles_rebuilds_every_tile_when_the_grid_changes() -> void:
	var view := _view()
	view.tiles.pop_back().queue_free()
	view._sync_tiles()
	check(view.tiles.size() == view.preview.tile_columns() * view.preview.tile_rows(), "tile missing")
	check(view.tiles.back().mesh != null, "new tile left empty")


func test_frame_fits_the_road_not_the_whole_ground_square() -> void:
	var view := _view()
	view.frame()
	var road_box: AABB = view.road.get_aabb()
	var ground_box: AABB = view.tiles[0].get_aabb()
	for tile: MeshInstance3D in view.tiles:
		ground_box = ground_box.merge(tile.get_aabb())
	check(ground_box.size.length() > road_box.size.length() * 1.5, "ground should be much bigger than the road")
	var expected: float = road_box.size.length() * 0.5 * view.orbit.FRAME_FACTOR
	check_near(view.orbit.distance, expected, "framed distance follows the road", 1.0)
	check(view.orbit.min_distance >= view.orbit.MIN_DISTANCE, "zoom limit set from the frame")


func test_exaggeration_stretches_the_world_and_keeps_picking_true() -> void:
	var view := _view()
	view.set_exaggeration(3.0)
	check_near(view.world.scale.y, 3.0, "world stretched")
	check_near(view.world.scale.x, 1.0, "flat size untouched")
	# A ray through the screen centre maps back into the track's own space unit length.
	var direction: Vector3 = view._ray_direction(view.size / 2.0)
	check_near(direction.length(), 1.0, "ray direction normalised")
	var eye: Vector3 = view._eye()
	check_near(eye.y * 3.0, view.camera.transform.origin.y, "eye mapped back to track space")
	view.set_exaggeration(0.2)
	check_near(view.world.scale.y, 1.0, "never squashed below true height")


func test_relief_switch_chains_the_overlay_on_the_ground_only() -> void:
	var view := _view()
	var shared: Material = view.track_materials.for_part(TrackShaders.land_part())
	check(view.tiles[0].material_override.next_pass != null, "relief on by default")
	check(shared.next_pass == null, "shared ground material left alone")
	view.set_relief(false)
	check(view.tiles[0].material_override.next_pass == null, "overlay removed")
	view.set_relief(true)
	check(view.tiles[0].material_override.next_pass != null, "overlay back")


func test_options_row_drives_the_view() -> void:
	var view := _view()
	view.options.exaggeration_box.select(2)
	view.options.exaggeration_box.item_selected.emit(2)
	check_near(view.world.scale.y, 3.0, "height choice applied")
	view.options.relief_box.toggled.emit(false)
	check(not view.relief_on, "relief switch applied")


func test_zoom_wheel_goes_toward_the_cursor() -> void:
	# T-159: the ground under the cursor stays under it as the wheel zooms.
	var view := _view()
	var pixel := Vector2(450, 300)
	var ground: Variant = view._ground_under(pixel)
	check(ground != null, "the ground is under the cursor")
	view.handle_input(_button(MOUSE_BUTTON_WHEEL_UP, true, pixel))
	var after: Vector2 = view.camera.unproject_position(ground)
	check(after.distance_to(pixel) < 2.0, "the ground point stayed under the cursor: %s" % after)


func test_driving_swaps_the_camera_and_the_controls_and_exits() -> void:
	var view := _view()
	var orbit_pose: Transform3D = view.camera.transform
	view.start_drive()
	check(view.drive.active and not view.options.visible, "driving")
	check(view.camera.transform != orbit_pose and view.camera.fov == view.drive.camera.FIELD_OF_VIEW_DEG, "driver's camera")
	check(view._hint.text == PreviewView.HINT_DRIVE_TEXT, "driving hint")
	# While driving, the click that would place the handle only looks around.
	check(view.handle_input(_button(MOUSE_BUTTON_LEFT, true, Vector2(300, 200))), "used by the drive mode")
	view.handle_input(_button(MOUSE_BUTTON_LEFT, false, Vector2(300, 200)))
	var key := InputEventKey.new()
	key.keycode = KEY_ESCAPE
	key.pressed = true
	view.handle_input(key)
	check(not view.drive.active and view.options.visible, "left")
	check(view.camera.fov == PreviewView.ORBIT_FOV_DEG and view.camera.near == PreviewView.CAMERA_NEAR_M, "orbit lens")
	check(view.camera.transform.is_equal_approx(orbit_pose), "back on the orbit camera")
	check(view._hint.text == PreviewView.HINT_TEXT, "orbit hint")


func test_playing_moves_the_driver_and_a_track_edit_keeps_it_driving() -> void:
	var view := _view()
	view.start_drive()
	view.drive.toggle_play()
	var before: Transform3D = view.camera.transform
	view._process(1.0)
	check(view.camera.transform != before, "the camera moved")
	view.update_track()
	check(view.drive.active, "still driving after an edit")
	view.drive.stop()


func test_drive_changes_are_reported_for_the_wheel_button() -> void:
	var view := _view()
	var seen := []
	view.drive_changed.connect(func(on: bool) -> void: seen.append(on))
	view.start_drive()
	view.drive.stop()
	check(seen == [true, false], "reported %s" % [seen])


func test_start_drive_without_a_track_does_nothing() -> void:
	var view: SubViewportContainer = add(PreviewView.new())
	view.start_drive()
	check(not view.drive.active, "no track, no drive")


## The preview editing Land terrain points, looking down on the open ground 200 m north
## of the stadium's middle; returns it with that spot's map position in `spot[0]`.
func _terrain_view(spot: Array) -> SubViewportContainer:
	var view := _view()
	var ground: Vector3 = view.orbit.target + Vector3(0, 0, -200)
	spot.append(Vector2(ground.x, ground.z))
	view.orbit.target = ground
	view.orbit.distance = 120.0
	view._apply_camera()
	view.terrain_editing = true
	return view


## The pixel over map position `at` on the ground shown.
func _pixel_over(view: SubViewportContainer, at: Vector2) -> Vector2:
	var height: float = view.preview.ground_height(at.x, at.y)
	return view.camera.unproject_position(Vector3(at.x, height, at.y))


## A left click (press and release, no movement) at `pixel`.
func _click(view: SubViewportContainer, pixel: Vector2) -> void:
	view.handle_input(_button(MOUSE_BUTTON_LEFT, true, pixel))
	view.handle_input(_button(MOUSE_BUTTON_LEFT, false, pixel))


func test_terrain_mode_shows_pins_and_its_hint() -> void:
	var spot := []
	var view := _terrain_view(spot)
	var id: String = view._session.add_land_point_at(spot[0])["id"]
	view.terrain_selected = id
	check(view._hint.text == PreviewView.HINT_TERRAIN_TEXT, "hint")
	check(view.land_markers.pins.size() == 1, "pin not shown")
	check(view.land_markers.pins[0].get_meta("id") == id, "selection not shown")
	view.terrain_adding = true
	view.terrain_editing = false
	check(view.land_markers.pins.is_empty() and not view.terrain_adding, "not turned off")
	check(view._hint.text == PreviewView.HINT_TEXT, "hint not restored")


func test_terrain_click_adds_a_point_and_never_places_the_handle() -> void:
	var spot := []
	var view := _terrain_view(spot)
	var tapped := []
	view.terrain_tapped.connect(func(at: Vector2) -> void: tapped.append(at))
	view.terrain_adding = true
	_click(view, _pixel_over(view, spot[0]))
	check(tapped.size() == 1 and tapped[0].distance_to(spot[0]) < 1.0, "not tapped at the spot")


func test_terrain_click_picks_the_point_and_a_drag_pans() -> void:
	var spot := []
	var view := _terrain_view(spot)
	var id: String = view._session.add_land_point_at(spot[0])["id"]
	view.terrain_selected = ""
	var picked := []
	view.terrain_point_picked.connect(func(p: String) -> void: picked.append(p))
	var pixel := _pixel_over(view, spot[0])
	_click(view, pixel)
	check(picked == [id], "point not picked")
	# A press that moves pans the camera and picks nothing.
	view.handle_input(_button(MOUSE_BUTTON_LEFT, true, pixel))
	view.handle_input(_motion(pixel + Vector2(80, 0), Vector2(80, 0)))
	view.handle_input(_button(MOUSE_BUTTON_LEFT, false, pixel + Vector2(80, 0)))
	check(picked.size() == 1, "drag picked a point")


func test_a_terrain_point_over_the_road_can_be_picked() -> void:
	# A point placed on the road stays reachable: its pin rises above the road surface.
	var view := _view()
	var s: TrackSession = view._session
	var on_road: Vector2 = s.edge(TrackSession.EDGE_CENTRE)[10]
	var id: String = s.add_land_point_at(on_road)["id"]
	view.terrain_editing = true
	var pin: Node3D = view.land_markers.pins[0]
	var head: Vector3 = pin.position + Vector3.UP * view.land_markers.SHAFT_LENGTH_M * pin.scale.y
	var picked := []
	view.terrain_point_picked.connect(func(p: String) -> void: picked.append(p))
	check(view._click_terrain(head + Vector3(0, 50, 0), Vector3.DOWN), "pin not picked")
	check(picked == [id], "wrong point picked")


func test_click_terrain_misses_and_without_a_track() -> void:
	var bare: SubViewportContainer = add(PreviewView.new())
	check(not bare._click_terrain(Vector3.ZERO, Vector3.DOWN), "used with no track")
	var spot := []
	var view := _terrain_view(spot)
	var sky: Vector3 = view.camera.transform.origin
	check(not view._click_terrain(sky, Vector3.UP), "picked in the sky")
	view.terrain_adding = true
	check(not view._click_terrain(sky, Vector3.UP), "added in the sky")
	view.terrain_adding = false
	var empty := Vector3(spot[0].x, 100, spot[0].y)
	check(not view._click_terrain(empty, Vector3.DOWN), "picked with no points")


func test_on_left_terrain_only_clicks_on_release() -> void:
	var spot := []
	var view := _terrain_view(spot)
	var tapped := []
	view.terrain_tapped.connect(func(at: Vector2) -> void: tapped.append(at))
	view.terrain_adding = true
	var origin := Vector3(spot[0].x, 100, spot[0].y)
	check(view._on_left_terrain(true, Vector2.ZERO, origin, Vector3.DOWN), "press not used")
	check(tapped.is_empty(), "tapped on press")
	check(view._on_left_terrain(false, Vector2.ZERO, origin, Vector3.DOWN), "release not used")
	check(tapped.size() == 1, "not tapped on release")


func test_set_terrain_selected_redraws_the_pins() -> void:
	var spot := []
	var view := _terrain_view(spot)
	var id: String = view._session.add_land_point_at(spot[0])["id"]
	view.terrain_selected = id
	check(view.land_markers.pins[0].get_meta("base") == view.land_markers.SELECTED_SCALE, "not highlighted")
	view.terrain_selected = ""
	check(view.land_markers.pins[0].get_meta("base") == 1.0, "highlight kept")


func test_sync_land_markers_follows_the_track() -> void:
	var spot := []
	var view := _terrain_view(spot)
	view._session.add_land_point_at(spot[0])
	view.update_track()
	check(view.land_markers.pins.size() == 1, "new point not shown")
	view.terrain_editing = false
	view._sync_land_markers()
	check(view.land_markers.pins.is_empty(), "pins shown while not editing")


func test_the_scene_is_lit_from_the_tracks_sky() -> void:
	var view := _view()
	var sky_state: Dictionary = JSON.parse_string(view._session.sky_json())
	check(view.sun.shadow_enabled, "the sun casts shadows")
	check_near(view.sun.light_energy, sky_state["rig"]["sun_energy"], "sun strength from the rig")
	check(view.viewport.get_child(0).environment.fog_enabled, "haze is on")


func test_sky_button_shows_the_card_and_edits_are_reported() -> void:
	var view := _view()
	var seen := [0]
	view.sky_edited.connect(func() -> void: seen[0] += 1)
	check(not view.sky.panel.visible, "the card starts hidden")
	view.options.sky_button.toggled.emit(true)
	check(view.sky.panel.visible, "the Sky button shows the card")
	view.sky.panel.close_pressed.emit()
	check(not view.sky.panel.visible and not view.options.sky_button.button_pressed, "close switches the button off")
	view.options.sky_button.toggled.emit(true)
	view.sky.panel.cover_slider.value = 0.9
	check(seen[0] == 1, "the edit is reported once")


## Raises the stadium's road 6 m at one point, so the ground must be refitted.
func _raise_road(session: TrackSession) -> void:
	session.add_elevation_at(session.road_hit(Vector3(-152, 50, 0), Vector3.DOWN)["at"])
	session.set_elevation_height(session.elevation_points()[0]["id"], "both", 6.0)


func test_a_road_edit_fits_the_ground_on_the_worker_and_finish_ground_draws_it() -> void:
	var view := _view()
	var before: Array = view.tiles.map(func(t: MeshInstance3D) -> Mesh: return t.mesh)
	# Raising the road refits the ground off the main thread: the edit keeps the old tiles.
	_raise_road(view._session)
	view.update_track()
	check(view.preview.ground_busy(), "no fit on its way")
	view.finish_ground()
	check(not view.preview.ground_busy(), "still fitting")
	var changed: PackedInt32Array = view.preview.changed_tiles()
	check(changed.size() > 0, "no tile changed")
	for index in changed:
		check(view.tiles[index].mesh != before[index], "changed tile %d was not redrawn" % index)
	# With nothing on its way, polling finds nothing.
	view.finish_ground()
	check(not view.preview.poll_ground(), "polled a fit twice")


func test_process_shows_the_ground_when_the_fit_arrives() -> void:
	var view := _view()
	_raise_road(view._session)
	view.update_track()
	# Wait for the worker the way the editor's frames would, then let _process take it.
	while view.preview.ground_busy():
		OS.delay_msec(1)
	view._process(0.0)
	check(not view.preview.poll_ground(), "_process left the fit uncollected")


## A preview showing the stadium with one 10 m structure on the ground at `spot`'s map position.
func _structure_view(spot: Array) -> SubViewportContainer:
	var view := _terrain_view(spot)
	view.terrain_editing = false
	view._session.add_structure_at("building", spot[0])
	view.set_structure_editing(true, false)
	return view


func test_structure_editing_changes_the_hint_and_back() -> void:
	var view := _view()
	view.set_structure_editing(true, true)
	check(view._hint.text == PreviewView.HINT_STRUCTURE_TEXT and view.structure_tool.adding, "not on")
	view.set_structure_editing(true, false)
	check(not view.structure_tool.adding and view._hint.text == PreviewView.HINT_STRUCTURE_TEXT, "adding not dropped")
	view.set_structure_editing(false, false)
	check(view._hint.text == PreviewView.HINT_TEXT, "hint not restored")


func test_a_click_on_a_structure_picks_it_and_a_click_on_ground_adds_while_adding() -> void:
	var spot := []
	var view := _structure_view(spot)
	var picked := []
	var tapped := []
	view.structure_picked.connect(func(id: String) -> void: picked.append(id))
	view.structure_tapped.connect(func(at: Vector2) -> void: tapped.append(at))
	var id: String = view._session.structures()[0]["id"]
	_click(view, _pixel_over(view, spot[0]))
	check(picked == [id], "structure not picked")
	# Bare ground well away from the structure adds one only while adding.
	var away: Vector2 = spot[0] + Vector2(60, 0)
	_click(view, _pixel_over(view, away))
	check(tapped.is_empty(), "added without adding")
	view.set_structure_editing(true, true)
	_click(view, _pixel_over(view, away))
	check(tapped.size() == 1 and tapped[0].distance_to(away) < 1.0, "not added where clicked")


func test_dragging_a_structure_moves_it_instead_of_panning() -> void:
	var spot := []
	var view := _structure_view(spot)
	var moved := []
	view.structure_moved.connect(func(id: String, at: Vector2) -> void: moved.append([id, at]))
	var from := _pixel_over(view, spot[0])
	var target: Vector2 = spot[0] + Vector2(30, 0)
	var to := _pixel_over(view, target)
	var camera_before: Vector3 = view.orbit.target
	view.handle_input(_button(MOUSE_BUTTON_LEFT, true, from))
	view.handle_input(_motion(to, to - from))
	view.handle_input(_button(MOUSE_BUTTON_LEFT, false, to))
	check(moved.size() == 1 and (moved[0][1] as Vector2).distance_to(target) < 2.0, "not moved to the cursor")
	check(view.orbit.target == camera_before and not view.structure_tool.dragging(), "panned or still dragging")


func test_structure_press_without_a_track_is_ignored() -> void:
	var bare: SubViewportContainer = add(PreviewView.new())
	bare.set_structure_editing(true, false)
	check(not bare._on_left_structure(true, Vector2.ZERO, Vector3.ZERO, Vector3.DOWN), "used with no track")


func test_the_field_overlay_follows_the_options_choice() -> void:
	var view: SubViewportContainer = _view()
	view.rebuild()
	view.options.field_overlay_changed.emit("sun")
	check(view.field_overlay.visible and view.field_overlay.kind == "sun", "sun is drawn")
	# A rebuild redraws the same kind; choosing none hides it.
	view.rebuild()
	check(view.field_overlay.visible, "still drawn after a rebuild")
	view.options.field_overlay_changed.emit("")
	check(not view.field_overlay.visible, "none hides it")
