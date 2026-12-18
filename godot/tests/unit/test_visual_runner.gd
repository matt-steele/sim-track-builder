## Unit tests for visual/visual_runner.gd.
extends "res://tests/unit_test.gd"

const Runner := preload("res://visual/visual_runner.gd")
const Config := preload("res://visual/visual_config.gd")

## Scratch folder for pictures written by these tests.
const SCRATCH := "user://visual_runner_test"


func _options(update := false, allow_changes := false) -> Dictionary:
	return {"base": SCRATCH.path_join("base"), "out": SCRATCH.path_join("out"), "update": update, "allow_changes": allow_changes}


func _solid(colour: Color) -> Image:
	var image := Image.create(8, 8, false, Image.FORMAT_RGBA8)
	image.fill(colour)
	return image


## Removes the scratch folder's files so each test starts clean.
func _clean(dir: String) -> void:
	# Nothing to clean before the first test has made the folder.
	if not DirAccess.dir_exists_absolute(dir):
		return
	for file in DirAccess.get_files_at(dir):
		DirAccess.remove_absolute(dir.path_join(file))
	for sub in DirAccess.get_directories_at(dir):
		_clean(dir.path_join(sub))
		DirAccess.remove_absolute(dir.path_join(sub))


func test_parse_args_reads_every_option() -> void:
	var parsed := Runner.parse_args(PackedStringArray(["--base", "g", "--out", "o", "--update", "--allow-changes", "--ui", "--track", "a", "--track", "b"]))
	check(parsed["error"] == "", "valid arguments: " + parsed["error"])
	check(parsed["base"] == "g" and parsed["out"] == "o", "folders")
	check(parsed["update"] and parsed["allow_changes"] and parsed["ui"], "flags")
	check(parsed["tracks"] == ["a", "b"], "tracks in order")


func test_parse_args_rejects_bad_input() -> void:
	check(Runner.parse_args(PackedStringArray(["--bogus"]))["error"] != "", "unknown argument")
	check(Runner.parse_args(PackedStringArray(["--base"]))["error"] != "", "missing value")
	check(Runner.parse_args(PackedStringArray(["--ui"]))["error"] != "", "missing folders")
	check(Runner.parse_args(PackedStringArray(["--base", "g", "--out", "o"]))["error"] != "", "nothing to check")


func test_picture_path_and_track_helpers() -> void:
	check(Runner.picture_path("d", "x") == "d/x." + Config.PICTURE_EXT, "picture path")
	check(Runner.track_id("exports/oval_right/") == "oval_right", "id ignores a trailing slash")
	check(Runner.kn5_path("exports/oval_right") == "exports/oval_right/oval_right.kn5", "kn5 path")


func test_save_picture_creates_folders() -> void:
	_clean(SCRATCH)
	var path := SCRATCH.path_join("deep/er/p.png")
	check(Runner.save_picture(_solid(Color.RED), path), "saved")
	check(FileAccess.file_exists(path), "file exists")


func test_check_picture_update_draws_into_the_base_folder() -> void:
	_clean(SCRATCH)
	var result := Runner.check_picture("a", _solid(Color.RED), _options(true), 0.0)
	check(result["ok"], "update passes")
	check(FileAccess.file_exists(Runner.picture_path(_options()["base"], "a")), "base picture written")


func test_check_picture_passes_matching_and_fails_changed() -> void:
	_clean(SCRATCH)
	Runner.check_picture("a", _solid(Color.RED), _options(true), 0.0)
	check(Runner.check_picture("a", _solid(Color.RED), _options(), 0.0)["ok"], "same picture passes")
	var result := Runner.check_picture("a", _solid(Color.BLUE), _options(), 0.0)
	check(not result["ok"], "changed picture fails")
	var out: String = _options()["out"]
	check(FileAccess.file_exists(Runner.picture_path(out.path_join(Config.DIFF_DIR), "a")), "diff written")
	check(FileAccess.file_exists(Runner.picture_path(out.path_join(Config.ACTUAL_DIR), "a")), "actual written")


func test_check_picture_allow_changes_reports_a_difference_and_passes() -> void:
	_clean(SCRATCH)
	Runner.check_picture("a", _solid(Color.RED), _options(true), 0.0)
	var result := Runner.check_picture("a", _solid(Color.BLUE), _options(false, true), 0.0)
	check(result["ok"] and result["message"].contains("CHANGED"), "a difference is reported and passes")
	var out: String = _options()["out"]
	check(FileAccess.file_exists(Runner.picture_path(out.path_join(Config.DIFF_DIR), "a")), "diff still written")


func test_check_picture_without_a_base_picture_fails_unless_changes_are_allowed() -> void:
	_clean(SCRATCH)
	var result := Runner.check_picture("missing", _solid(Color.RED), _options(), 0.0)
	check(not result["ok"] and result["message"].contains("--allow-changes"), "tells how to allow a new view")
	var allowed := Runner.check_picture("missing", _solid(Color.RED), _options(false, true), 0.0)
	check(allowed["ok"] and allowed["message"].contains("CHANGED"), "a new view passes when changes are allowed")
