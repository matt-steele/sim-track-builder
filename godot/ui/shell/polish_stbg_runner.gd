## The .stbg stage of a polished export (TP-145). It runs the headless Godot tool
## (`res://tools/stbg_tool.gd`, STBG-22) on the handoff folder Blender wrote, which packs it into
## `<folder>/<id>.stbg`, checks it and loads every mesh and image with the engine's own loaders.
## The tool is the editor program itself, started without a window, so no second install is needed.
##
## Like the Blender stage, it follows the progress file the tool appends to; a program that stops
## without an ending line is reported as having stopped unexpectedly.
extends RefCounted

const PolishTools := preload("res://ui/shell/polish_tools.gd")
const ProcessLauncher := preload("res://ui/shell/process_launcher.gd")
const BlenderRunner := preload("res://ui/shell/polish_blender_runner.gd")

## Sent as the stage moves on: a line for the status card and the share of steps done, 0 to 1.
signal progress(text: String, fraction: float)
## Sent once when the stage ends: whether it worked, and what was written or why it failed.
signal finished(ok: bool, message: String)

## Seconds between looks at the progress file.
const POLL_S := 0.25
## Name of the handoff folder Blender writes, after the track id (`stb_plus.stbg.export`).
const HANDOFF_SUFFIX := ".stbg-handoff"
## Extension of the package folder this stage writes.
const PACKAGE_SUFFIX := ".stbg"
## Name of the progress file, written inside the handoff's parent folder.
const PROGRESS_NAME := "stbg-progress.txt"
## The engine's options that run the tool without a window; the project folder follows `--path`.
const GODOT_OPTIONS: Array[String] = ["--headless", "--path"]
## The engine's options that name the script, then the tool's own separator.
const SCRIPT_OPTIONS: Array[String] = ["--script", "res://tools/stbg_tool.gd", "--"]
## Status text while a step runs. `%d` is the step, then the total, `%s` its label.
const STEP_TEXT := ".stbg, step %d of %d: %s"
## Status text before the first step arrives.
const STARTING_TEXT := "Packing the .stbg..."
## Success text. `%s` is the package folder.
const DONE_TEXT := "Formula Libre package (.stbg): %s"
## Failure texts.
const MISSING_HANDOFF_TEXT := "The .stbg handoff folder is missing (%s)."
const NOT_STARTED_TEXT := "The .stbg tool could not be started (%s)."
const FAILED_TEXT := "The .stbg export failed: %s"
const STOPPED_TEXT := "The .stbg tool stopped without finishing. Open %s for its last step."
const CANCELLED_TEXT := "The polished export was cancelled."

## Finds the program and project that run the tool.
var tools: RefCounted = PolishTools.new()
## Starts and stops the tool's process.
var launcher: RefCounted = ProcessLauncher.new()

var _pid := ProcessLauncher.NO_PROCESS
var _active := false
var _progress_path := ""
var _package_path := ""
var _lines_seen := 0
## Counts runs, so a timer from an earlier one can tell it is stale.
var _generation := 0


## Whether the tool is running.
func is_running() -> bool:
	return _active


## The handoff folder Blender writes for `track_id` into `out_dir`.
static func handoff_folder(out_dir: String, track_id: String) -> String:
	return out_dir.path_join(track_id + HANDOFF_SUFFIX)


## The command line arguments that pack the handoff of `track_id` in `out_dir`; also remembers
## where the package and progress file will be.
func build_arguments(out_dir: String, track_id: String) -> PackedStringArray:
	_package_path = out_dir.path_join(track_id + PACKAGE_SUFFIX)
	_progress_path = out_dir.path_join(PROGRESS_NAME)
	var args := PackedStringArray(GODOT_OPTIONS)
	args.append(tools.godot_project())
	args.append_array(SCRIPT_OPTIONS)
	args.append_array([handoff_folder(out_dir, track_id), _package_path, _progress_path])
	return args


## Starts the tool. Returns false, and sends `finished` with the reason, when it could not start.
func run(out_dir: String, track_id: String) -> bool:
	# Step 1: refuse when Blender wrote no handoff.
	var args := build_arguments(out_dir, track_id)
	var handoff := handoff_folder(out_dir, track_id)
	var reason := "" if DirAccess.dir_exists_absolute(handoff) else MISSING_HANDOFF_TEXT % handoff
	# Step 2: the tool never merges into a package, so an earlier export of this track goes first;
	# a progress file left by an earlier run is cleared so its ending is not mistaken for this one's.
	if reason.is_empty():
		_remove_folder(_package_path)
		DirAccess.remove_absolute(_progress_path)
		_pid = launcher.start(tools.find_godot(), args)
		if _pid == ProcessLauncher.NO_PROCESS:
			reason = NOT_STARTED_TEXT % tools.find_godot()
	if not reason.is_empty():
		finished.emit(false, reason)
		return false
	# Step 3: follow the progress file until the tool ends.
	_active = true
	_generation += 1
	_lines_seen = 0
	progress.emit(STARTING_TEXT, 0.0)
	_schedule_poll()
	return true


## Stops the tool now. Sends `finished` as cancelled; does nothing when none is running.
func cancel() -> void:
	if not _active:
		return
	_active = false
	_generation += 1
	launcher.stop(_pid)
	finished.emit(false, CANCELLED_TEXT)


## Looks at the progress file once. Returns true when the stage ended (and `finished` was sent).
func poll() -> bool:
	if not _active:
		return true
	# Step 1: note whether the tool is alive before reading, so a last line written just before
	# it exited is still seen.
	var alive: bool = launcher.is_running(_pid)
	var ending := _read_new_lines()
	# Step 2: an ending line decides the result; a dead program without one has crashed.
	if not ending.is_empty():
		var ok: bool = ending[0] == BlenderRunner.KIND_DONE
		_finish(ok, DONE_TEXT % _package_path if ok else FAILED_TEXT % ending[1])
		return true
	if not alive:
		_finish(false, STOPPED_TEXT % _progress_path)
		return true
	_schedule_poll()
	return false


## Sends progress for the lines added since the last look. Returns `[kind, text]` of the
## ending line, or an empty array while the tool goes on.
func _read_new_lines() -> Array:
	if not FileAccess.file_exists(_progress_path):
		return []
	var lines := FileAccess.get_file_as_string(_progress_path).split("\n", false)
	var ending := []
	while _lines_seen < lines.size():
		var parsed := BlenderRunner.parse_line(lines[_lines_seen])
		_lines_seen += 1
		match parsed["kind"]:
			BlenderRunner.KIND_STEP:
				_report_step(parsed["text"])
			BlenderRunner.KIND_DONE, BlenderRunner.KIND_FAILED:
				ending = [parsed["kind"], parsed["text"]]
	return ending


## Sends a progress signal for a `<n>/<total> <label>` step line.
func _report_step(text: String) -> void:
	var space := text.find(" ")
	var counts := text.substr(0, space).split("/")
	if space < 0 or counts.size() != 2 or not counts[1].is_valid_int() or int(counts[1]) <= 0:
		return
	var number := int(counts[0])
	var total := int(counts[1])
	progress.emit(STEP_TEXT % [number, total, text.substr(space + 1)], float(number - 1) / total)


## Ends the stage with `message`, stopping the tool if it is somehow still running.
func _finish(ok: bool, message: String) -> void:
	_active = false
	launcher.stop(_pid)
	finished.emit(ok, message)


## Deletes `path` and everything in it; a path that is not a folder is left alone.
static func _remove_folder(path: String) -> void:
	if not DirAccess.dir_exists_absolute(path):
		return
	for file in DirAccess.get_files_at(path):
		DirAccess.remove_absolute(path.path_join(file))
	for folder in DirAccess.get_directories_at(path):
		_remove_folder(path.path_join(folder))
	DirAccess.remove_absolute(path)


## Checks again after `POLL_S`, on the main loop's timer so no node is needed.
func _schedule_poll() -> void:
	var tree := Engine.get_main_loop() as SceneTree
	if tree == null:
		return
	var generation := _generation
	tree.create_timer(POLL_S).timeout.connect(func() -> void:
		if generation == _generation:
			poll())
