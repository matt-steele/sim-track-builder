## Unit tests for ui/shell/polish_tools.gd, on a faked computer.
extends "res://tests/unit_test.gd"

const PolishTools := preload("res://ui/shell/polish_tools.gd")


## A tools object over a fake environment and file system.
func _tools(env: Dictionary, files: Array, dirs := {}) -> RefCounted:
	var tools: RefCounted = PolishTools.new()
	tools.env = func(name: String) -> String: return env.get(name, "")
	tools.file_exists = func(path: String) -> bool: return path in files
	tools.list_dirs = func(path: String) -> PackedStringArray: return PackedStringArray(dirs.get(path, []))
	var parents: Array[String] = ["/repo", "/app"]
	tools.plus_parents = parents
	return tools


func test_the_environment_names_blender() -> void:
	var tools := _tools({PolishTools.ENV_BLENDER: "/my/blender"}, [])
	check(tools.find_blender() == "/my/blender", "env wins")


func test_a_fixed_install_place_is_found() -> void:
	var tools := _tools({}, [PolishTools.FIXED_BLENDERS[1]])
	check(tools.find_blender() == PolishTools.FIXED_BLENDERS[1], "fixed place")


func test_the_newest_versioned_install_is_found() -> void:
	var root: String = PolishTools.VERSIONED_ROOTS[0]
	var old_bin := root.path_join("Blender 5.1").path_join(PolishTools.VERSIONED_BINARY)
	var new_bin := root.path_join("Blender 5.2").path_join(PolishTools.VERSIONED_BINARY)
	var tools := _tools({}, [old_bin, new_bin], {root: ["Blender 5.1", "Blender 5.2", "Other"]})
	check(tools.find_blender() == new_bin, "newest %s" % tools.find_blender())


func test_no_blender_is_empty_and_explained() -> void:
	var tools := _tools({}, [])
	check(tools.find_blender().is_empty(), "none")
	check(tools.unavailable_reason() == PolishTools.NO_BLENDER_TEXT % PolishTools.ENV_BLENDER, "reason")


func test_the_plus_folder_is_the_first_with_the_build_script() -> void:
	var script: String = "/app/" + PolishTools.PLUS_FOLDER + "/" + PolishTools.BUILD_SCRIPT
	var tools := _tools({}, [script])
	check(tools.find_plus() == "/app/" + PolishTools.PLUS_FOLDER, "app folder")
	var via_env := _tools({PolishTools.ENV_PLUS: "/x"}, ["/x/" + PolishTools.BUILD_SCRIPT, script])
	check(via_env.find_plus() == "/x", "env first")
	check(_tools({}, []).find_plus().is_empty(), "none")


func test_unavailable_reason_names_what_is_missing() -> void:
	var blender_only := _tools({PolishTools.ENV_BLENDER: "/b"}, [])
	check(blender_only.unavailable_reason() == PolishTools.NO_PLUS_TEXT % PolishTools.ENV_PLUS, "no plus")
	var both := _tools({PolishTools.ENV_BLENDER: "/b"}, ["/repo/blender_plus/" + PolishTools.BUILD_SCRIPT])
	check(both.unavailable_reason().is_empty(), "ready")


func test_default_parents_are_the_repository_and_the_program_folder() -> void:
	var parents: Array[String] = PolishTools.default_parents("/repo/godot/", "/apps/stb/stb.exe")
	check(parents == ["/repo", "/apps/stb"], "parents %s" % [parents])
	var fresh: RefCounted = PolishTools.new()
	check(not fresh.plus_parents.is_empty(), "set at construction")


func test_the_real_folder_lister_is_quiet_about_a_missing_folder_and_lists_a_real_one() -> void:
	check(PolishTools._real_list_dirs("/no/such/folder/stb").is_empty(), "missing folder is empty")
	check(PolishTools._real_list_dirs(ProjectSettings.globalize_path("res://")).has("ui"), "real folder listed")
	var fresh: RefCounted = PolishTools.new()
	check(fresh.list_dirs.call("/no/such/folder/stb").is_empty(), "default callable uses it")


## Stands in for the installer: knows one installed program and whether a pin exists.
class StubInstaller:
	extends RefCounted
	var binary := ""
	var reason := ""

	func installed_binary(_plus: String) -> String:
		return binary

	func unavailable_reason(_plus: String) -> String:
		return reason


func test_the_downloaded_blender_is_found_when_nothing_else_is() -> void:
	var tools := _tools({}, [])
	tools.installer = StubInstaller.new()
	tools.installer.binary = "/data/blender"
	check(tools.find_blender() == "/data/blender", "downloaded")
	var env_tools := _tools({PolishTools.ENV_BLENDER: "/mine"}, [])
	env_tools.installer = tools.installer
	check(env_tools.find_blender() == "/mine", "env still wins")


func test_the_downloaded_blender_beats_a_system_install() -> void:
	var tools := _tools({}, ["/usr/bin/blender"], {})
	tools.installer = StubInstaller.new()
	tools.installer.binary = "/data/blender"
	check(tools.find_blender() == "/data/blender", "own install first")


func test_a_download_is_needed_only_when_blender_is_missing_and_can_be_fetched() -> void:
	var script: String = "/app/" + PolishTools.PLUS_FOLDER + "/" + PolishTools.BUILD_SCRIPT
	var tools := _tools({}, [script])
	tools.installer = StubInstaller.new()
	check(tools.needs_install(), "missing and fetchable")
	tools.installer.reason = "no build for this computer"
	check(not tools.needs_install(), "no pin")
	tools.installer.reason = ""
	tools.installer.binary = "/data/blender"
	check(not tools.needs_install(), "already installed")
	var no_plus := _tools({}, [])
	no_plus.installer = StubInstaller.new()
	check(not no_plus.needs_install(), "no scripts")


func test_godot_is_the_editor_itself_unless_the_environment_names_one() -> void:
	var tools := _tools({}, [])
	tools.executable = func() -> String: return "/app/godot"
	check(tools.find_godot() == "/app/godot", "the running program")
	tools = _tools({PolishTools.ENV_GODOT: "/my/godot"}, [])
	check(tools.find_godot() == "/my/godot", "the environment wins")


func test_the_godot_project_comes_from_the_project_folder() -> void:
	var tools := _tools({}, [])
	tools.project_dir = func() -> String: return "/repo/godot"
	check(tools.godot_project() == "/repo/godot", "project folder")
