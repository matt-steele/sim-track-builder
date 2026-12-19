## Unit tests for tools/stbg_tool.gd's argument handling, with a recording packer.
extends "res://tests/unit_test.gd"

const StbgTool := preload("res://tools/stbg_tool.gd")


## Records what `pack` was asked and returns a fixed exit code.
class FakePacker:
	extends RefCounted
	var asked: Array = []
	var code := 0

	func pack(handoff: String, out: String, progress: String, loader: Callable) -> int:
		asked = [handoff, out, progress, loader]
		return code


func test_two_arguments_pack_with_no_progress_file() -> void:
	var packer := FakePacker.new()
	packer.code = 1
	check(StbgTool.run(PackedStringArray(["in", "out.stbg"]), packer) == 1, "code passed on")
	check(packer.asked.slice(0, 3) == ["in", "out.stbg", ""], "arguments %s" % [packer.asked])
	check(packer.asked[3].is_valid(), "loader is the asset check")


func test_a_third_argument_is_the_progress_file() -> void:
	var packer := FakePacker.new()
	StbgTool.run(PackedStringArray(["in", "out.stbg", "p.txt"]), packer)
	check(packer.asked[2] == "p.txt", "progress")


func test_a_wrong_argument_count_is_a_usage_error_and_packs_nothing() -> void:
	var packer := FakePacker.new()
	for args in [PackedStringArray(), PackedStringArray(["a"]), PackedStringArray(["a", "b", "c", "d"])]:
		check(StbgTool.run(args, packer) == StbgTool.EXIT_USAGE, "usage for %s" % [args])
	check(packer.asked.is_empty(), "nothing packed")


func test_the_real_packer_exits_2_when_the_handoff_is_missing() -> void:
	var packer: Object = ClassDB.instantiate("StbgPacker")
	check(packer != null, "bridge class exists")
	var missing := ProjectSettings.globalize_path("user://stbg_missing_handoff")
	var out := ProjectSettings.globalize_path("user://stbg_missing_out.stbg")
	check(packer.pack(missing, out, "", Callable()) == packer.EXIT_ERROR, "unreadable handoff is exit 2")
