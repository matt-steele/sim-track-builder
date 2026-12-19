## Unit tests for ui/shell/polish_request.gd and polish_runner.gd.
extends "res://tests/unit_test.gd"

const PolishRequest := preload("res://ui/shell/polish_request.gd")
const PolishRunner := preload("res://ui/shell/polish_runner.gd")


func test_a_new_request_has_nothing_ticked_and_says_so() -> void:
	var request: RefCounted = PolishRequest.new()
	check(request.problem() == PolishRequest.NO_FORMAT_TEXT, "no format")
	check(not request.wants(PolishRequest.FORMAT_KN5) and not request.preview_exe, "defaults")


func test_formats_toggle_in_display_order_without_repeats() -> void:
	var request: RefCounted = PolishRequest.new()
	request.set_format(PolishRequest.FORMAT_STBG, true)
	request.set_format(PolishRequest.FORMAT_KN5, true)
	request.set_format(PolishRequest.FORMAT_KN5, true)
	check(request.formats == [PolishRequest.FORMAT_KN5, PolishRequest.FORMAT_STBG], "order %s" % [request.formats])
	request.set_format(PolishRequest.FORMAT_KN5, false)
	request.set_format("bogus", true)
	check(request.formats == [PolishRequest.FORMAT_STBG], "after untick")
	check(request.wants(PolishRequest.FORMAT_STBG), "wants")


func test_a_folder_is_needed_before_the_request_is_ready() -> void:
	var request: RefCounted = PolishRequest.new()
	request.set_format(PolishRequest.FORMAT_KN5, true)
	check(request.problem() == PolishRequest.NO_FOLDER_TEXT, "no folder")
	request.folder = "  "
	check(request.problem() == PolishRequest.NO_FOLDER_TEXT, "blank folder")
	request.folder = "/tmp/out"
	check(request.problem().is_empty(), "ready")


func test_the_stand_in_runner_is_unavailable_and_runs_nothing() -> void:
	var runner: RefCounted = PolishRunner.new()
	check(runner.unavailable_reason() == PolishRunner.NOT_BUILT_TEXT, "reason")
	check(not runner.run(PolishRequest.new()), "ran")


func test_a_quick_request_needs_no_format() -> void:
	var request: RefCounted = PolishRequest.new()
	request.folder = "/tmp/out"
	check(request.problem() == PolishRequest.NO_FORMAT_TEXT, "polished with nothing ticked")
	request.quick = true
	check(request.problem() == "", "quick refused")
	request.folder = ""
	check(request.problem() == PolishRequest.NO_FOLDER_TEXT, "quick with no folder")
