## Unit tests for ui/shell/polish_blender_runner.gd, with a stub Blender and launcher.
extends "res://tests/unit_test.gd"

const BlenderRunner := preload("res://ui/shell/polish_blender_runner.gd")
const ProcessLauncher := preload("res://ui/shell/process_launcher.gd")
const PolishTools := preload("res://ui/shell/polish_tools.gd")

## Folder (under the user data folder) the tests write packets into.
const WORK := "user://polish_blender_runner_test"
const TRACK := "my_track"


## Stands in for the program finder.
class StubTools:
	extends RefCounted
	var reason := ""
	var install_needed := false

	func unavailable_reason() -> String:
		return reason

	func needs_install() -> bool:
		return install_needed

	func find_blender() -> String:
		return "/fake/blender"

	func find_plus() -> String:
		return "/fake/blender_plus"


## Stands in for the process launcher: records what it was asked and answers from fields.
class StubLauncher:
	extends RefCounted
	var pid := 7
	var alive := true
	var started: Array = []
	var stopped := 0

	func start(program: String, arguments: PackedStringArray) -> int:
		started = [program, arguments]
		return pid

	func is_running(_pid: int) -> bool:
		return alive

	func stop(_pid: int) -> bool:
		stopped += 1
		return true


## A runner over stubs, with a packet folder holding the two files the build reads.
func _runner(stub_tools: StubTools, stub_launcher: StubLauncher) -> RefCounted:
	var runner: RefCounted = BlenderRunner.new()
	runner.tools = stub_tools
	runner.launcher = stub_launcher
	DirAccess.make_dir_recursive_absolute(WORK)
	for name in [TRACK + BlenderRunner.DOCUMENT_SUFFIX, TRACK + BlenderRunner.ZIP_SUFFIX]:
		FileAccess.open(WORK.path_join(name), FileAccess.WRITE).store_string("x")
	return runner


## Replaces the progress file's text.
func _write_progress(text: String) -> void:
	FileAccess.open(WORK.path_join(BlenderRunner.PROGRESS_NAME), FileAccess.WRITE).store_string(text)


## Records every signal the runner sends.
func _watch(runner: RefCounted) -> Dictionary:
	var seen := {"progress": [], "finished": []}
	runner.progress.connect(func(text: String, fraction: float) -> void: seen["progress"].append([text, fraction]))
	runner.finished.connect(func(ok: bool, message: String) -> void: seen["finished"].append([ok, message]))
	return seen


func test_the_build_arguments_name_the_packet_and_the_outputs() -> void:
	var runner := _runner(StubTools.new(), StubLauncher.new())
	var args: PackedStringArray = runner.build_arguments("/p", TRACK, "/out")
	check(args.has("/fake/blender_plus/" + PolishTools.BUILD_SCRIPT), "script")
	check(args[args.find("--document") + 1] == "/p/my_track.stb-intermediate.json", "document")
	check(args[args.find("--package") + 1] == "/p/my_track_ac.zip", "package")
	check(args[args.find("--output") + 1] == "/out/my_track.blend", "output")
	check(args[args.find("--progress") + 1] == "/p/blender-progress.txt", "progress")
	check(args[args.find("--log") + 1] == "/p/blender-log.txt", "log")
	check(args.find("--python") < args.find("--"), "blender options come first")


func test_the_stbg_handoff_is_asked_for_only_when_wanted() -> void:
	var runner := _runner(StubTools.new(), StubLauncher.new())
	check(not runner.build_arguments("/p", TRACK, "/out").has("--stbg"), "off by default")
	runner.write_stbg = true
	check(runner.build_arguments("/p", TRACK, "/out").has("--stbg"), "asked for")


func test_run_refuses_when_blender_is_missing() -> void:
	var stub_tools := StubTools.new()
	stub_tools.reason = "no blender"
	var runner := _runner(stub_tools, StubLauncher.new())
	var seen := _watch(runner)
	check(not runner.run(WORK, TRACK, "/out"), "refused")
	check(seen["finished"] == [[false, "no blender"]], "reason sent")
	check(runner.unavailable_reason() == "no blender", "reason exposed")


func test_run_refuses_an_incomplete_packet() -> void:
	var runner := _runner(StubTools.new(), StubLauncher.new())
	var seen := _watch(runner)
	check(not runner.run(WORK, "other_track", "/out"), "refused")
	check(seen["finished"][0][1] == BlenderRunner.MISSING_PACKET_TEXT % "other_track.stb-intermediate.json", "names the file")


func test_run_reports_a_program_that_will_not_start() -> void:
	var stub_launcher := StubLauncher.new()
	stub_launcher.pid = ProcessLauncher.NO_PROCESS
	var runner := _runner(StubTools.new(), stub_launcher)
	var seen := _watch(runner)
	check(not runner.run(WORK, TRACK, "/out"), "refused")
	check(seen["finished"][0][1] == BlenderRunner.NOT_STARTED_TEXT % "/fake/blender", "reason")


func test_run_clears_an_old_progress_file_and_starts_blender() -> void:
	_write_progress("DONE old.report.json\n")
	var stub_launcher := StubLauncher.new()
	var runner := _runner(StubTools.new(), stub_launcher)
	var seen := _watch(runner)
	check(runner.run(WORK, TRACK, "/out"), "started")
	check(runner.is_running(), "running")
	check(stub_launcher.started[0] == "/fake/blender", "program")
	check(not FileAccess.file_exists(WORK.path_join(BlenderRunner.PROGRESS_NAME)), "old file gone")
	check(seen["progress"] == [[BlenderRunner.STARTING_TEXT, 0.0]], "starting shown")
	runner.cancel()


func test_poll_reports_each_step_then_the_done_line() -> void:
	var stub_launcher := StubLauncher.new()
	var runner := _runner(StubTools.new(), stub_launcher)
	var seen := _watch(runner)
	runner.run(WORK, TRACK, "/out")
	_write_progress("STEP 1/4 Reading\nSTEP 2/4 Planning\n")
	check(not runner.poll(), "still going")
	_write_progress("STEP 1/4 Reading\nSTEP 2/4 Planning\nSTEP 3/4 Road\nDONE my_track.report.json\n")
	stub_launcher.alive = false
	check(runner.poll(), "ended")
	var texts: Array = seen["progress"].map(func(entry: Array) -> String: return entry[0])
	check(texts == [BlenderRunner.STARTING_TEXT, BlenderRunner.STEP_TEXT % [1, 4, "Reading"], BlenderRunner.STEP_TEXT % [2, 4, "Planning"], BlenderRunner.STEP_TEXT % [3, 4, "Road"]], "steps %s" % [texts])
	check_near(seen["progress"][3][1], 0.5, "fraction before the third step")
	check(seen["finished"] == [[true, BlenderRunner.DONE_TEXT % ["/out/my_track.blend", "/out/my_track"]]], "done %s" % [seen["finished"]])
	check(not runner.is_running(), "stopped")
	check(runner.poll(), "a stale timer does nothing")


func test_poll_reports_a_failed_build_and_stops_blender() -> void:
	var stub_launcher := StubLauncher.new()
	var runner := _runner(StubTools.new(), stub_launcher)
	var seen := _watch(runner)
	runner.run(WORK, TRACK, "/out")
	_write_progress("STEP 1/4 Reading\nFAILED Reading: bad file\n")
	check(runner.poll(), "ended")
	check(seen["finished"] == [[false, BlenderRunner.FAILED_TEXT % "Reading: bad file"]], "reason")
	check(stub_launcher.stopped == 1, "stopped blender")


func test_poll_reports_a_crash_without_an_ending_line() -> void:
	var stub_launcher := StubLauncher.new()
	var runner := _runner(StubTools.new(), stub_launcher)
	var seen := _watch(runner)
	runner.run(WORK, TRACK, "/out")
	stub_launcher.alive = false
	check(runner.poll(), "ended")
	check(seen["finished"][0][1] == BlenderRunner.STOPPED_TEXT % WORK.path_join(BlenderRunner.PROGRESS_NAME), "stopped text")


func test_cancel_stops_blender_and_reports_it_once() -> void:
	var stub_launcher := StubLauncher.new()
	var runner := _runner(StubTools.new(), stub_launcher)
	var seen := _watch(runner)
	runner.cancel()
	check(seen["finished"].is_empty(), "nothing to cancel")
	runner.run(WORK, TRACK, "/out")
	runner.cancel()
	runner.cancel()
	check(seen["finished"] == [[false, BlenderRunner.CANCELLED_TEXT]], "cancelled once")
	check(stub_launcher.stopped == 1, "blender stopped")


func test_poll_streams_the_builds_log_line_by_line() -> void:
	var stub_launcher := StubLauncher.new()
	var runner := _runner(StubTools.new(), stub_launcher)
	var lines: Array = []
	runner.log_line.connect(func(line: String) -> void: lines.append(line))
	runner.run(WORK, TRACK, "/out")
	var path := WORK.path_join(BlenderRunner.LOG_NAME)
	FileAccess.open(path, FileAccess.WRITE).store_string("12:00:00 out one\r\n12:00:01 out tw")
	runner.poll()
	check(lines == ["12:00:00 out one"], "only the complete line: %s" % [lines])
	var file := FileAccess.open(path, FileAccess.READ_WRITE)
	file.seek_end()
	file.store_string("o\n12:00:02 err three")
	file.close()
	runner.poll()
	check(lines == ["12:00:00 out one", "12:00:01 out two"], "continued line joined: %s" % [lines])
	stub_launcher.alive = false
	runner.poll()
	check(lines[2] == "12:00:02 err three", "unfinished last line shown at the end: %s" % [lines])


func test_a_character_split_across_two_looks_is_not_garbled() -> void:
	var runner := _runner(StubTools.new(), StubLauncher.new())
	var lines: Array = []
	runner.log_line.connect(func(line: String) -> void: lines.append(line))
	runner.run(WORK, TRACK, "/out")
	var path := WORK.path_join(BlenderRunner.LOG_NAME)
	var bytes := "caf\u00e9\n".to_utf8_buffer()
	# Cut inside the two-byte "e acute".
	var file := FileAccess.open(path, FileAccess.WRITE)
	file.store_buffer(bytes.slice(0, 4))
	file.close()
	runner.poll()
	check(lines.is_empty(), "nothing until the line is complete")
	file = FileAccess.open(path, FileAccess.READ_WRITE)
	file.seek_end()
	file.store_buffer(bytes.slice(4))
	file.close()
	runner.poll()
	check(lines == ["caf\u00e9"], "joined whole: %s" % [lines])
	runner.cancel()


func test_parse_line_splits_kind_from_text() -> void:
	check(BlenderRunner.parse_line("STEP 1/2 A b") == {"kind": "STEP", "text": "1/2 A b"}, "split")
	check(BlenderRunner.parse_line("junk") == {"kind": "", "text": "junk"}, "no kind")


func test_unreadable_step_lines_are_ignored() -> void:
	var runner := _runner(StubTools.new(), StubLauncher.new())
	var seen := _watch(runner)
	for text in ["nonsense", "x/y Label", "1/0 Label", "1/2"]:
		runner._report_step(text)
	check(seen["progress"].is_empty(), "nothing sent")


func test_needs_install_asks_the_tools() -> void:
	var stub_tools := StubTools.new()
	var runner := _runner(stub_tools, StubLauncher.new())
	check(not runner.needs_install(), "not needed")
	stub_tools.install_needed = true
	check(runner.needs_install(), "needed")
