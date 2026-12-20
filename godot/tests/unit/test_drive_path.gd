## Unit tests for addons/stbg_viewer/drive_path.gd.
extends "res://tests/unit_test.gd"

const DrivePath := preload("res://addons/stbg_viewer/drive_path.gd")


## A straight 30 m line along +X sampled every 10 m.
func _samples() -> Array:
	var samples := []
	for i in 4:
		samples.append({"position": [i * 10.0, 0.0, 0.0], "forward": [1.0, 0.0, 0.0]})
	return samples


func test_points_reads_positions() -> void:
	var line := DrivePath.points(_samples())
	check(line.size() == 4 and line[3] == Vector3(30, 0, 0), "positions")


func test_distances_accumulate() -> void:
	var cumulative := DrivePath.distances(DrivePath.points(_samples()))
	check_near(cumulative[0], 0.0, "start")
	check_near(cumulative[3], 30.0, "end")


func test_point_at_interpolates_and_wraps() -> void:
	var line := DrivePath.points(_samples())
	var cumulative := DrivePath.distances(line)
	check(DrivePath.point_at(line, cumulative, 15.0).is_equal_approx(Vector3(15, 0, 0)), "between samples")
	check(DrivePath.point_at(line, cumulative, 35.0).is_equal_approx(Vector3(5, 0, 0)), "wraps a lap")
	check(DrivePath.point_at(PackedVector3Array([Vector3.ONE]), PackedFloat32Array([0.0]), 5.0) == Vector3.ONE, "one point")
	check(DrivePath.point_at(PackedVector3Array(), PackedFloat32Array(), 5.0) == Vector3.ZERO, "no points")


func test_drive_pose_sits_at_eye_height_looking_ahead() -> void:
	# A 100 m line, so the look-ahead point does not wrap round to the start.
	var line := PackedVector3Array([Vector3.ZERO, Vector3(100, 0, 0)])
	var pose := DrivePath.drive_pose(line, DrivePath.distances(line), 0.0)
	check_near(pose["eye"].y, DrivePath.EYE_HEIGHT_M, "eye height")
	check(pose["target"].x > pose["eye"].x, "looks along the line")


func test_bookmarks_name_the_fractions() -> void:
	var marks := DrivePath.bookmarks(_samples())
	check(marks.size() == DrivePath.BOOKMARK_FRACTIONS.size(), "one per fraction")
	check(marks[0]["name"] == "line_00" and marks[1]["name"] == "line_20", "names")
	check_near(marks[0]["target"].x - marks[0]["eye"].x, DrivePath.BOOKMARK_LOOK_M, "look distance")
	check(DrivePath.bookmarks([]).is_empty(), "no samples, no marks")


func test_frame_stats_report_average_and_low() -> void:
	var times := PackedFloat32Array()
	for i in 99:
		times.append(0.005)
	times.append(0.02)
	var stats := DrivePath.frame_stats(times)
	check_near(stats["low1_fps"], 50.0, "1% low is the slowest frame")
	check(stats["avg_fps"] > 190.0 and stats["frames"] == 100, "average")
	check_near(stats["p50_ms"], 5.0, "median")
	check(DrivePath.frame_stats(PackedFloat32Array())["frames"] == 0, "empty")


func test_percentile_uses_nearest_rank() -> void:
	check_near(DrivePath.percentile(PackedFloat32Array([3.0, 1.0, 2.0]), 0.5), 2.0, "median")
	check_near(DrivePath.percentile(PackedFloat32Array(), 0.5), 0.0, "empty")
