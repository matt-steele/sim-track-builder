## Unit tests for addons/stbg_runtime/loader/package_path.gd.
extends "res://tests/unit_test.gd"

const PackagePath := preload("res://addons/stbg_runtime/loader/package_path.gd")


func test_problem_accepts_package_relative_names() -> void:
	for name in ["meshes/a.glb", "textures/x_1-2.png", "a..b/c.bin"]:
		check(PackagePath.problem(name) == "", "refused " + name)


func test_problem_refuses_names_that_leave_the_package() -> void:
	for name in ["", "/etc/passwd", "../x", "a/../../x", "a/..", "a\\b", "C:/x", "res://x"]:
		check(PackagePath.problem(name) != "", "accepted '%s'" % name)


func test_join_builds_the_path_or_reports() -> void:
	var errors: Array[String] = []
	check(PackagePath.join("user://p", "meshes/a.glb", errors) == "user://p/meshes/a.glb" and errors.is_empty(), "good")
	check(PackagePath.join("user://p", "../x", errors) == "" and errors.size() == 1, "bad")
