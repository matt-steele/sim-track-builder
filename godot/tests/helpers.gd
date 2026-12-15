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
