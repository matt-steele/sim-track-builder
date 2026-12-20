## Unit tests for addons/stbg_viewer/drive_bench.gd (its pure helpers; the run itself needs a window).
extends "res://tests/unit_test.gd"

const DriveBench := preload("res://addons/stbg_viewer/drive_bench.gd")


func test_parse_args_fills_defaults() -> void:
	var full := DriveBench.parse_args(PackedStringArray(["a.stbg", "out", "12"]))
	check(full["package"] == "a.stbg" and full["out"] == "out" and is_equal_approx(full["seconds"], 12.0), "all given")
	var bare := DriveBench.parse_args(PackedStringArray())
	check(bare["package"] == "" and is_equal_approx(bare["seconds"], DriveBench.DEFAULT_SECONDS), "defaults")


func test_write_result_writes_json() -> void:
	var path := OS.get_user_data_dir().path_join("drive_bench_test.json")
	check(DriveBench.write_result(path, {"avg_fps": 200.0}), "written")
	var back: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(path))
	check_near(back["avg_fps"], 200.0, "read back")
	DirAccess.remove_absolute(path)
	check(not DriveBench.write_result("/no/such/folder/x.json", {}), "bad folder fails")
