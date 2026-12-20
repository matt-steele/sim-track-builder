## Unit tests for the TrackSession extension class (lib.rs and glue.rs).
extends "res://tests/unit_test.gd"

const Helpers := preload("res://tests/helpers.gd")

## How long a test waits for a background export, and how often it checks, milliseconds.
const EXPORT_WAIT_LIMIT_MS := 10000
const EXPORT_WAIT_STEP_MS := 10


func test_static_queries() -> void:
	check(TrackSession.core_version() != "", "no version")
	check(TrackSession.kind_names() == PackedStringArray(["straight", "corner"]), "kinds")
	check(TrackSession.preset_names().size() == 7, "presets")
	check(TrackSession.length_field() == "lengthM", "length field")


func test_add_insert_remove_and_change_kind() -> void:
	var s := TrackSession.new()
	check(s.append("corner") == "", "append")
	check(s.append("chicane") != "", "a chicane is no kind any more")
	check(s.prepend("corner") == "", "prepend")
	check(s.insert("straight", 2) == "", "insert")
	check(s.element_count() == 6 and s.selected() == 2, "count or selection")
	check(s.change_kind(2, "corner") == "" and s.kind_name(2) == "corner", "change kind")
	check(s.remove(0) == "", "remove")
	check(s.append("hairpin") != "", "bad kind accepted")
	check(s.remove(-1) != "", "negative index accepted")
	check(s.kind_name(99) == "" and s.summary(99) == "", "past the end")


func test_set_field_converts_values() -> void:
	var s := TrackSession.new()
	check(s.set_field(1, "direction", "left") == "", "string")
	check(s.set_field(1, "turnDeg", 90) == "", "int")
	check(s.set_field(1, "turnDeg", 45.5) == "", "float")
	check(s.set_field(0, "lengthM", 30.0) == "" and not s.length_is_auto(0), "length")
	check(s.set_field(0, "lengthM", null) == "" and s.length_is_auto(0), "null clears")
	check(s.set_field(0, "lengthM", NAN) != "", "nan accepted")
	check(s.set_field(0, "lengthM", Vector2.ONE) != "", "vector accepted")
	check(s.set_field(0, "lengthM", true) != "", "bool accepted for a number")
	check(s.summary(1).contains("left 46°"), "summary: " + s.summary(1))


func test_fields_describe_choices_and_sliders() -> void:
	var s := TrackSession.new()
	var fields: Array = s.fields(1)
	check(fields.size() == 7, "corner fields")
	var direction: Dictionary = fields[0]
	check(direction["type"] == "choice" and direction["value"] == "right", "direction")
	check(direction["options"][0]["value"] == "left", "options")
	var degrees: Dictionary = fields[2]
	check(degrees["type"] == "slider" and degrees["max"] == 270.0 and degrees["unit"] == "°", "degrees")
	check(fields[3]["name"] == "radiusM" and fields[3]["unit"] == "m" and fields[3]["start_label"] == "Hairpin", "radius in metres")
	check(fields[3]["value"] == 25.0 and is_equal_approx(fields[3]["min"], 4.0 + 0.3048) and fields[3]["max"] == 50.0, "radius range")
	check(s.fields(-1).is_empty(), "missing element")


func test_layout_fields_loop_and_rotation() -> void:
	var s := TrackSession.new()
	var fields: Array = s.layout_fields()
	check(fields.size() == 2, "layout fields")
	check(s.set_layout_field(fields[1]["name"], 30.0) == "", "rotate")
	check_near(s.rotation_deg(), 30.0, "rotation")
	check(s.set_layout_field(fields[0]["name"], 10) == "", "widths")
	check(s.set_layout_field("tilt", 1.0) != "", "unknown setting")
	var state: Dictionary = s.loop_state()
	check(not state["wanted"] and not state["closed"] and state["gap_m"] > 1.0, "open loop")
	check(s.set_closed(true) == "" and s.loop_state()["wanted"], "close")
	check(Helpers.stadium().loop_state()["closed"], "stadium closes")


func test_select_undo_redo() -> void:
	var s := TrackSession.new()
	check(not s.can_undo() and not s.can_redo(), "fresh history")
	check(s.select(1) == "" and s.selected() == 1, "select")
	check(s.select(-1) == "" and s.selected() == -1, "clear")
	check(s.select(9) != "", "bad select")
	s.append("straight")
	check(s.can_undo() and s.undo() and s.can_redo() and s.redo(), "undo and redo")


func test_preview_geometry() -> void:
	var s := TrackSession.new()
	var left: PackedVector2Array = s.edge(TrackSession.EDGE_LEFT)
	check(left.size() == s.edge(TrackSession.EDGE_CENTRE).size(), "edge sizes")
	check(s.edge(9).is_empty(), "bad edge")
	check(s.element_edge(1, TrackSession.EDGE_RIGHT).size() > 2, "element edge")
	check(s.element_edge(1, 9).is_empty(), "bad element edge")
	check(s.pick(Vector2(10, 0)) == 0 and s.pick(Vector2(10, -500)) == -1, "pick")
	check(s.open_ends().size() == 2 and Helpers.stadium().open_ends().is_empty(), "open ends")
	check(s.seams().size() == 2, "seams")
	check(s.length_m() > 100.0, "length")


func test_files_presets_and_export() -> void:
	var dir := Helpers.temp_folder("session")
	var s := Helpers.stadium()
	var path := dir.path_join("t.stbtrack")
	check(s.save_file(path, "Oval") == "", "save")
	var t := TrackSession.new()
	check(t.open_file(path) == "" and t.track_name() == "Oval", "open")
	check(t.open_file(dir.path_join("missing.stbtrack")) != "", "missing file")
	check(t.load_preset(0) == "" and t.load_preset(99) != "", "presets")
	var result: Dictionary = _export_and_wait(s, dir, "gd_track")
	check(result["ok"], "export: %s" % result["message"])
	check(not _export_and_wait(TrackSession.new(), dir, "x")["ok"], "open layout exported")
	Helpers.remove_folder(dir)


## Exports through the background API (`start_export` then `poll_export`) and waits
## for the result. A start that is refused comes back as a failed result.
func _export_and_wait(session: TrackSession, dir: String, id: String) -> Dictionary:
	var problem: String = session.start_export(dir, id)
	if not problem.is_empty():
		return {"ready": true, "ok": false, "message": problem, "note": ""}
	var waited := 0
	while waited < EXPORT_WAIT_LIMIT_MS:
		var result: Dictionary = session.poll_export()
		if result["ready"]:
			return result
		OS.delay_msec(EXPORT_WAIT_STEP_MS)
		waited += EXPORT_WAIT_STEP_MS
	return {"ready": true, "ok": false, "message": "export timed out", "note": ""}


func test_racing_line_queries() -> void:
	check(TrackSession.line_kind_names() == PackedStringArray(["entry", "apex", "exit"]), "kinds")
	var s := Helpers.stadium()
	check(s.line_points().size() > 100, "line points")
	var points: Array = s.line_handles()
	check(points.size() >= 5, "handles")
	var first: Dictionary = points[0]
	check(first["kind"] in ["entry", "apex", "exit", "point"] and not first["edited"] and not first["added"], "handle keys")
	check(s.line_handle_at(first["at"], 1.0) == first["id"], "pick at a point")
	check(s.line_handle_at(Vector2(1e5, 1e5), 1.0) == "", "pick far away")
	check(not s.line_edited(), "fresh line edited")


func test_racing_line_edits() -> void:
	var s := Helpers.stadium()
	var first: Dictionary = s.line_handles()[0]
	check(s.move_line_point(first["id"], first["at"] + Vector2(1, 1)) == "" and s.line_edited(), "move")
	check(s.move_line_point("nope", Vector2.ZERO) != "", "moved a missing point")
	check(s.reset_line() == "" and not s.line_edited(), "reset")
	var added: Dictionary = s.add_line_point(first["at"], 4.0, "apex")
	check(added["error"] == "" and added["id"] != "", "add")
	check(s.line_handles().any(func(p: Dictionary) -> bool: return p["id"] == added["id"] and p["added"]), "added point shown")
	check(s.remove_line_point(added["id"]) == "", "remove")
	var bad: Dictionary = s.add_line_point(first["at"], 4.0, "hairpin")
	check(bad["error"] != "" and bad["id"] == "", "bad kind accepted")


## The stadium with one elevation point added 100 m along its first straight (x = -152).
func _with_elevation() -> TrackSession:
	var s := Helpers.stadium()
	var hit: Dictionary = s.road_hit(Vector3(-152, 50, 0), Vector3.DOWN)
	check(hit["hit"], "road not hit")
	check(s.add_elevation_at(hit["at"]) != "", "point not added")
	return s


func test_elevation_queries() -> void:
	check(TrackSession.max_elevation_m() > 100.0, "limit")
	var s := _with_elevation()
	var points: Array = s.elevation_points()
	check(points.size() == 1, "points")
	var p: Dictionary = points[0]
	for key in ["id", "s", "left", "right", "centre", "heading", "left_m", "right_m", "linked", "grade_in", "grade_out"]:
		check(p.has(key), "missing " + key)
	check_near(p["s"], 100.0, "distance", 0.5)
	check(p["linked"] and p["left"].distance_to(p["right"]) > 5.0, "edges")
	check(not s.road_hit(Vector3(-152, 50, 0), Vector3.UP)["hit"], "hit the sky")
	check(s.add_elevation_at(Vector3(-152, 0, 300)) == "", "added off the road")
	var strip: PackedVector2Array = s.long_section(20)
	check(strip.size() == 20 and strip[0] == Vector2.ZERO, "long section")
	check(s.long_section(-1).size() == 2, "negative count")


func test_elevation_edits() -> void:
	var s := _with_elevation()
	var id: String = s.elevation_points()[0]["id"]
	check(s.set_elevation_height(id, "both", 6.0) == "", "height")
	check_near(s.elevation_points()[0]["left_m"], 6.0, "height set")
	check(s.set_elevation_height(id, "top", 1.0) != "", "bad edge accepted")
	check(s.set_elevation_linked(id, false) == "" and not s.elevation_points()[0]["linked"], "split")
	check(s.remove_elevation(id) == "" and s.elevation_points().is_empty(), "remove")
	check(s.remove_elevation(id) != "", "removed twice")


func test_elevation_drags() -> void:
	# Grab the point's left knob from outside the stadium and point 4 m higher.
	var s := _with_elevation()
	var p: Dictionary = s.elevation_points()[0]
	var eye: Vector3 = p["centre"] + Vector3(0, 0, 40)
	var left: Vector3 = p["left"]
	check(s.grab_elevation(p["id"], "left", eye, left - eye) == "", "grab")
	check(s.drag_elevation(eye, left + Vector3(0, 4, 0) - eye), "drag")
	check_near(s.elevation_points()[0]["left_m"], 4.0, "raised", 0.01)
	check(s.end_elevation_drag() and not s.end_elevation_drag(), "end")
	check(not s.drag_elevation(eye, left - eye), "dragged with nothing grabbed")
	check(s.grab_elevation("nope", "left", eye, left - eye) != "", "grabbed a missing point")


func test_elevation_section_queries() -> void:
	# The side view's data: heights from start to end, spans end to end, a start line.
	var s := Helpers.stadium()
	var section: PackedVector4Array = s.elevation_section(20)
	check(section.size() == 20 and is_zero_approx(section[0].x), "section ends")
	check(is_zero_approx(section[10].y) and is_zero_approx(section[10].z) and is_zero_approx(section[10].w), "flat")
	var spans: PackedVector3Array = s.element_spans()
	check(spans.size() == 4 and spans[1].x == 1.0, "spans")
	check_near(spans[0].z, 300.0, "first straight")
	check_near(spans[3].z, section[19].x, "last span ends at the length", 0.01)
	check(s.start_line_s() >= 0.0, "automatic start")
	check(TrackSession.new().start_line_s() < 0.0, "open track has a start")
	check_near(s.lap_distance(section[19].x + 5.0), 5.0, "wraps", 0.01)


func test_elevation_section_edits() -> void:
	# Points added and slid by distance; refusals come back as "" or a reason.
	var s := Helpers.stadium()
	var id: String = s.add_elevation_at_s(120.0)
	check(id != "", "added")
	check_near(s.elevation_points()[0]["s"], 120.0, "where asked", 0.01)
	check(s.slide_elevation_to_s(id, 200.0) == "", "slid")
	check_near(s.elevation_points()[0]["s"], 200.0, "slid there", 0.01)
	check(s.add_elevation_at_s(200.2) == "", "crowded add accepted")
	check(s.slide_elevation_to_s("nope", 50.0) != "", "unknown id accepted")


func test_camera_paths_follow_the_racing_line_and_the_pit_lane() -> void:
	var s := Helpers.stadium()
	check(TrackSession.drive_eye_height() > 0.5, "eyes above the road")
	check(s.camera_path_kinds() == [{"id": "race", "label": "Racing line"}], "only the line without a pit lane")
	var line := CameraPathView.new()
	check(not line.load(s, "pit") and line.length() == 0.0 and not line.pose(1.0, 1.0)["ok"], "no pit path yet")
	check(line.load(s, "race") and line.length() > 100.0 and line.closed(), "the line is a closed path")
	var pose: Dictionary = line.pose(10.0, 1.0)
	check(pose["ok"] and pose["forward"].is_normalized() and pose["up"].is_normalized(), "a unit pose")
	var higher: Dictionary = line.pose(10.0, 2.0)
	check_near(pose["eye"].distance_to(higher["eye"]), 1.0, "eye height")
	check(line.markers()[0]["kind"] == "start" and not line.markers()[0]["pit"], "the start line is marked")
	check(line.next_marker(0.0, true, "box") == -1.0 and line.next_marker(0.0, true, "nope") == -1.0, "no boxes")
	s.set_field(0, "lengthM", 1000.0)
	s.set_field(2, "lengthM", 1000.0)
	check(s.add_pit_lane(0) == "", "pit lane")
	check(s.camera_path_kinds().size() == 3, "the lane and the run are offered")
	var lane := CameraPathView.new()
	check(lane.load(s, "pit") and not lane.closed(), "the lane is an open path")
	var boxes: Array = lane.markers().filter(func(m: Dictionary) -> bool: return m["kind"] == "box")
	check(boxes.size() > 1 and boxes[0]["pit"] and boxes[-1]["label"] == "1", "numbered boxes")
	var first: float = lane.next_marker(0.0, true, "box")
	check_near(first, boxes[0]["s"], "the first box")
	check_near(lane.next_marker(first, true, "box"), boxes[1]["s"], "the next box")
	check(lane.next_marker(first, false, "box") == -1.0, "none before the first")