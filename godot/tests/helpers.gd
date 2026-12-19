## Shared fixtures for the GDScript unit tests.
extends RefCounted


## A closed stadium: two 300 m straights joined by two left 180° corners.
static func stadium() -> TrackSession:
	var s := TrackSession.new()
	s.set_field(0, "lengthM", 300.0)
	s.set_field(1, "direction", "left")
	s.set_field(1, "turnDeg", 180.0)
	s.set_field(2, "lengthM", 300.0)
	s.append("corner")
	s.set_field(3, "direction", "left")
	s.set_field(3, "turnDeg", 180.0)
	s.set_closed(true)
	return s


## A fresh folder under the app's data folder for files a test writes; remove it with `remove_folder`.
static func temp_folder(name: String) -> String:
	var path := ProjectSettings.globalize_path("user://test-" + name)
	remove_folder(path)
	DirAccess.make_dir_recursive_absolute(path)
	return path


## Deletes a folder and everything in it.
static func remove_folder(path: String) -> void:
	if not DirAccess.dir_exists_absolute(path):
		return
	for dir in DirAccess.get_directories_at(path):
		remove_folder(path.path_join(dir))
	for file in DirAccess.get_files_at(path):
		DirAccess.remove_absolute(path.path_join(file))
	DirAccess.remove_absolute(path)


## The map point `out_m` metres outside the left edge of `session`'s layout, at the edge
## sample `along_m` metres' worth into the edge's point list. The list need not start at
## the lap's start, so this names a repeatable place, not a lap distance.
static func beside_left(session: TrackSession, along_m: float, out_m: float) -> Vector2:
	var left: PackedVector2Array = session.edge(TrackSession.EDGE_LEFT)
	var right: PackedVector2Array = session.edge(TrackSession.EDGE_RIGHT)
	var i := clampi(roundi(along_m / session.length_m() * (left.size() - 1)), 0, left.size() - 1)
	return left[i] + (left[i] - right[i]).normalized() * out_m


## `session` with a gravel trap placed 20 m outside the left edge of its first straight; returns its id.
static func add_area(session: TrackSession) -> String:
	return session.add_runoff_area_at("gravel", beside_left(session, 150.0, 20.0))["id"]


## `session` with a tree band (T-043) on the right of the road between the edge samples
## `from_m` and `to_m` metres' worth in (see `beside_left`); returns its id. The clicks
## land 1 m right of the centre line, so the band takes the default gap.
static func add_tree_band(session: TrackSession, from_m := 100.0, to_m := 300.0) -> String:
	var width := session.edge(TrackSession.EDGE_LEFT)[0].distance_to(session.edge(TrackSession.EDGE_RIGHT)[0])
	var inward := -(width / 2.0 + 1.0)
	return session.add_tree_band_between(beside_left(session, from_m, inward), beside_left(session, to_m, inward), false)["id"]


## The synthetic GeoTIFF round 45 N, 7 E shared with the core's tests (T-058).
static func hills_tiff() -> String:
	return ProjectSettings.globalize_path("res://").path_join("../crates/stb-core/tests/fixtures/hills-45n-7e.tif").simplify_path()


## The small FBX model shared with the core's tests (T-275): 2 m wide, 1 m high, 3 m deep.
static func crate_model() -> String:
	return ProjectSettings.globalize_path("res://").path_join("../crates/stb-core/tests/fixtures/crate.fbx").simplify_path()


## The stadium placed at 45 N, 7 E (the Sky card's place), ready to import `hills_tiff()`.
static func placed_stadium() -> TrackSession:
	var s := stadium()
	var sky: Dictionary = JSON.parse_string(s.sky_json())["settings"]
	sky["location"] = {"latitudeDeg": 45.0, "longitudeDeg": 7.0}
	# JSON numbers come back as floats; the date's parts must go back as whole numbers.
	for part: String in ["year", "month", "day"]:
		sky["date"][part] = int(sky["date"][part])
	var error := s.set_sky_json(JSON.stringify(sky))
	assert(error == "", error)
	return s


## Presses or releases a toggle button the way a click would and returns whether it could. A
## disabled button is left alone and false is returned, because a user could not press it either
## (Godot 4.8 also stopped emitting `toggled` for a disabled button); callers `check` the result.
static func press(button: Button, on: bool) -> bool:
	if button.disabled:
		return false
	button.button_pressed = on
	return true
