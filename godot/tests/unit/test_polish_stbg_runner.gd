## Unit tests for ui/shell/polish_stbg_runner.gd, with a stub program finder and launcher.
extends "res://tests/unit_test.gd"

const StbgRunner := preload("res://ui/shell/polish_stbg_runner.gd")
const ProcessLauncher := preload("res://ui/shell/process_launcher.gd")

## Folder (under the user data folder) the tests write into.
const WORK := "user://polish_stbg_runner_test"
const TRACK := "my_track"


## Stands in for the program finder.
class StubTools:
	extends RefCounted

	func find_godot() -> String:
		return "/fake/godot"

	func godot_project() -> String:
		return "/fake/project"


## Stands in for the process launcher.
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


## A runner over stubs, with a handoff folder in WORK (and an old package to be replaced).
func _runner(stub_launcher: StubLauncher, with_handoff := true) -> RefCounted:
	var runner: RefCounted = StbgRunner.new()
	runner.tools = StubTools.new()
	runner.launcher = stub_launcher
	DirAccess.make_dir_recursive_absolute(WORK)
	DirAccess.remove_absolute(WORK.path_join(StbgRunner.PROGRESS_NAME))
	if with_handoff:
		DirAccess.make_dir_recursive_absolute(StbgRunner.handoff_folder(WORK, TRACK))
	return runner


## Replaces the progress file's text.
func _write_progress(text: String) -> void:
	FileAccess.open(WORK.path_join(StbgRunner.PROGRESS_NAME), FileAccess.WRITE).store_string(text)


## Records every signal the runner sends.
func _watch(runner: RefCounted) -> Dictionary:
	var seen := {"progress": [], "finished": []}
	runner.progress.connect(func(text: String, fraction: float) -> void: seen["progress"].append([text, fraction]))
	runner.finished.connect(func(ok: bool, message: String) -> void: seen["finished"].append([ok, message]))
	return seen


func test_the_arguments_run_the_tool_headless_on_the_handoff() -> void:
	var runner := _runner(StubLauncher.new())
	var args: PackedStringArray = runner.build_arguments("/out", TRACK)
	check(args[0] == "--headless" and args[args.find("--path") + 1] == "/fake/project", "project")
	check(args[args.find("--script") + 1] == "res://tools/stbg_tool.gd", "script")
	var tail := args.slice(args.find("--") + 1)
	check(tail == PackedStringArray(["/out/my_track.stbg-handoff", "/out/my_track.stbg", "/out/stbg-progress.txt"]), "tool arguments %s" % [tail])


func test_run_refuses_a_missing_handoff() -> void:
	var runner := _runner(StubLauncher.new(), false)
	DirAccess.remove_absolute(StbgRunner.handoff_folder(WORK, TRACK))
	var seen := _watch(runner)
	check(not runner.run(WORK, TRACK), "refused")
	check(seen["finished"] == [[false, StbgRunner.MISSING_HANDOFF_TEXT % StbgRunner.handoff_folder(WORK, TRACK)]], "reason")


func test_run_reports_a_program_that_will_not_start() -> void:
	var stub_launcher := StubLauncher.new()
	stub_launcher.pid = ProcessLauncher.NO_PROCESS
	var runner := _runner(stub_launcher)
	var seen := _watch(runner)
	check(not runner.run(WORK, TRACK), "refused")
	check(seen["finished"][0][1] == StbgRunner.NOT_STARTED_TEXT % "/fake/godot", "reason")


func test_run_replaces_an_earlier_package_and_progress_file() -> void:
	var package := WORK.path_join(TRACK + StbgRunner.PACKAGE_SUFFIX)
	DirAccess.make_dir_recursive_absolute(package.path_join("sub"))
	FileAccess.open(package.path_join("sub/old.bin"), FileAccess.WRITE).store_string("x")
	var stub_launcher := StubLauncher.new()
	var runner := _runner(stub_launcher)
	_write_progress("DONE old\n")
	var seen := _watch(runner)
	check(runner.run(WORK, TRACK), "started")
	check(runner.is_running() and stub_launcher.started[0] == "/fake/godot", "running")
	check(not DirAccess.dir_exists_absolute(package), "old package gone")
	check(not FileAccess.file_exists(WORK.path_join(StbgRunner.PROGRESS_NAME)), "old progress gone")
	check(seen["progress"] == [[StbgRunner.STARTING_TEXT, 0.0]], "starting shown")
	runner.cancel()


func test_poll_reports_steps_then_the_package() -> void:
	var stub_launcher := StubLauncher.new()
	var runner := _runner(stub_launcher)
	var seen := _watch(runner)
	runner.run(WORK, TRACK)
	_write_progress("STEP 1/3 Pack\nbad line\nSTEP 2/3 Check\n")
	check(not runner.poll(), "still going")
	_write_progress("STEP 1/3 Pack\nSTEP 2/3 Check\nSTEP 3/3 Load\nDONE x.report.json\n")
	check(runner.poll(), "ended")
	check(seen["progress"][1] == [StbgRunner.STEP_TEXT % [1, 3, "Pack"], 0.0], "first step")
	check(seen["finished"] == [[true, StbgRunner.DONE_TEXT % WORK.path_join("my_track.stbg")]], "done %s" % [seen["finished"]])
	check(runner.poll(), "a stale timer does nothing")


func test_poll_reports_a_failure_and_a_crash() -> void:
	var stub_launcher := StubLauncher.new()
	var runner := _runner(stub_launcher)
	var seen := _watch(runner)
	runner.run(WORK, TRACK)
	_write_progress("FAILED 2 errors\n")
	check(runner.poll(), "ended")
	check(seen["finished"] == [[false, StbgRunner.FAILED_TEXT % "2 errors"]], "failure")
	runner.run(WORK, TRACK)
	stub_launcher.alive = false
	check(runner.poll(), "crash ends it")
	check(seen["finished"][1][1] == StbgRunner.STOPPED_TEXT % WORK.path_join(StbgRunner.PROGRESS_NAME), "crash text %s" % [seen["finished"]])


func test_cancel_stops_the_tool_and_reports_once() -> void:
	var stub_launcher := StubLauncher.new()
	var runner := _runner(stub_launcher)
	var seen := _watch(runner)
	runner.cancel()
	check(seen["finished"].is_empty(), "nothing to cancel")
	runner.run(WORK, TRACK)
	runner.cancel()
	runner.cancel()
	check(seen["finished"] == [[false, StbgRunner.CANCELLED_TEXT]] and stub_launcher.stopped == 1, "cancelled once")


func test_unreadable_step_lines_are_ignored() -> void:
	var runner := _runner(StubLauncher.new())
	var seen := _watch(runner)
	runner.run(WORK, TRACK)
	_write_progress("STEP nonsense\nSTEP x/y L\nSTEP 1/0 L\nSTEP 1/2\n")
	runner.poll()
	check(seen["progress"].size() == 1, "only the starting line")
	runner.cancel()
