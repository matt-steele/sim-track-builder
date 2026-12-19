## The headless Blender stage of a polished export (TP-143, TP-144). It starts the pinned
## build script on the Blender packet the common stage wrote, follows the build through the
## progress file the script appends to, and reports the ground-truth `.blend` and the kn5
## package the same build writes beside it. The build can be cancelled at any time.
##
## Blender runs as a separate program, so the editor stays responsive. The program's own output
## is not read (that would block); the progress file says how the build ended, and a program
## that stops without an ending line is reported as having stopped unexpectedly.
extends RefCounted

const PolishTools := preload("res://ui/shell/polish_tools.gd")
const ProcessLauncher := preload("res://ui/shell/process_launcher.gd")

## Sent as the build moves on: a line for the status card and the share of steps done, 0 to 1.
signal progress(text: String, fraction: float)
## Sent for each line Blender's build printed, as it prints (timestamped by the build).
signal log_line(text: String)
## Sent once when the stage ends: whether it worked, and what was written or why it failed.
signal finished(ok: bool, message: String)

## Seconds between looks at the progress file.
const POLL_S := 0.25
## Packet file name parts (the editor's Blender packet, `blender_packet/mod.rs`).
const DOCUMENT_SUFFIX := ".stb-intermediate.json"
const ZIP_SUFFIX := "_ac.zip"
## Name of the progress file, written inside the packet folder.
const PROGRESS_NAME := "blender-progress.txt"
## Name of the log file, written inside the packet folder: everything the build prints.
const LOG_NAME := "blender-log.txt"
## The byte that ends a log line.
const NEWLINE_BYTE := 10
## Extension of the ground-truth file the build writes.
const BLEND_SUFFIX := ".blend"
## Progress line kinds (the build script's `progress_file.py`).
const KIND_STEP := "STEP"
const KIND_DONE := "DONE"
const KIND_FAILED := "FAILED"
## Blender's own options, then the build script's separator.
const BLENDER_OPTIONS: Array[String] = ["-b", "--factory-startup", "--python-exit-code", "2", "--python"]
const SCRIPT_SEPARATOR := "--"
## Status text while a step runs. `%d` is the step, then the total, `%s` its label.
const STEP_TEXT := "Blender, step %d of %d: %s"
## Status text before the first step arrives.
const STARTING_TEXT := "Starting Blender..."
## Success text. `%s` is the .blend, then the kn5 package folder.
const DONE_TEXT := "Polished export done. Blender package: %s. AC package (kn5): %s"
## Failure texts.
const MISSING_PACKET_TEXT := "The Blender packet is incomplete (missing %s)."
const NOT_STARTED_TEXT := "Blender could not be started (%s)."
const FAILED_TEXT := "The Blender build failed: %s"
const STOPPED_TEXT := "Blender stopped without finishing. Open %s for its last step."
const CANCELLED_TEXT := "The polished export was cancelled."

## Finds Blender and the build script.
var tools: RefCounted = PolishTools.new()
## Starts and stops the Blender process.
var launcher: RefCounted = ProcessLauncher.new()

## Whether the build also writes the .stbg handoff folder (TP-145).
var write_stbg := false

var _pid := ProcessLauncher.NO_PROCESS
var _active := false
var _progress_path := ""
var _log_path := ""
## How many bytes of the log were read, and the unfinished last line.
var _log_offset := 0
var _log_partial := PackedByteArray()
var _lines_seen := 0
var _blend_path := ""
var _package_folder := ""
## Counts runs, so a timer from an earlier one can tell it is stale.
var _generation := 0


## Whether a build is running.
func is_running() -> bool:
	return _active


## Why the stage cannot run now (Blender or its scripts missing), or "" when it can.
func unavailable_reason() -> String:
	return tools.unavailable_reason()


## Whether Blender is missing but can be downloaded first (TP-144).
func needs_install() -> bool:
	return tools.needs_install()


## The command line arguments for the build of the packet in `packet_folder` named `track_id`,
## writing into `out_dir`; also remembers where the results will be.
func build_arguments(packet_folder: String, track_id: String, out_dir: String) -> PackedStringArray:
	_blend_path = out_dir.path_join(track_id + BLEND_SUFFIX)
	_package_folder = out_dir.path_join(track_id)
	_progress_path = packet_folder.path_join(PROGRESS_NAME)
	_log_path = packet_folder.path_join(LOG_NAME)
	var args := PackedStringArray(BLENDER_OPTIONS)
	args.append(tools.find_plus().path_join(PolishTools.BUILD_SCRIPT))
	args.append(SCRIPT_SEPARATOR)
	args.append_array(["--document", packet_folder.path_join(track_id + DOCUMENT_SUFFIX)])
	args.append_array(["--package", packet_folder.path_join(track_id + ZIP_SUFFIX)])
	args.append_array(["--output", _blend_path, "--progress", _progress_path])
	args.append_array(["--log", _log_path])
	if write_stbg:
		args.append("--stbg")
	return args


## Starts the build. Returns false, and sends `finished` with the reason, when it could not start.
func run(packet_folder: String, track_id: String, out_dir: String) -> bool:
	# Step 1: refuse when Blender is missing or the packet lacks a file the build reads.
	var reason: String = tools.unavailable_reason()
	var args := build_arguments(packet_folder, track_id, out_dir)
	for name in [track_id + DOCUMENT_SUFFIX, track_id + ZIP_SUFFIX]:
		if reason.is_empty() and not FileAccess.file_exists(packet_folder.path_join(name)):
			reason = MISSING_PACKET_TEXT % name
	# Step 2: clear an old progress file so its ending is not mistaken for this run's, then start.
	if reason.is_empty():
		DirAccess.remove_absolute(_progress_path)
		DirAccess.remove_absolute(_log_path)
		_log_offset = 0
		_log_partial = PackedByteArray()
		_pid = launcher.start(tools.find_blender(), args)
		if _pid == ProcessLauncher.NO_PROCESS:
			reason = NOT_STARTED_TEXT % tools.find_blender()
	if not reason.is_empty():
		finished.emit(false, reason)
		return false
	# Step 3: follow the progress file until the build ends.
	_active = true
	_generation += 1
	_lines_seen = 0
	progress.emit(STARTING_TEXT, 0.0)
	_schedule_poll()
	return true


## Stops the build now. Sends `finished` as cancelled; does nothing when none is running.
func cancel() -> void:
	if not _active:
		return
	_active = false
	_generation += 1
	launcher.stop(_pid)
	finished.emit(false, CANCELLED_TEXT)


## Looks at the progress file once. Returns true when the stage ended (and `finished` was sent).
func poll() -> bool:
	# Timers of a cancelled or finished run may still fire; ignore them.
	if not _active:
		return true
	# Step 1: note whether Blender is alive before reading, so a last line written just before
	# it exited is still seen.
	var alive: bool = launcher.is_running(_pid)
	var ending := _read_new_lines()
	_read_log()
	# Step 2: an ending line decides the result; a dead program without one has crashed.
	if not ending.is_empty():
		if ending[0] == KIND_DONE:
			_finish(true, DONE_TEXT % [_blend_path, _package_folder])
		else:
			_finish(false, FAILED_TEXT % ending[1])
		return true
	if not alive:
		_finish(false, STOPPED_TEXT % _progress_path)
		return true
	_schedule_poll()
	return false


## Parses one progress line into `{kind, text}`; an unreadable line gives an empty kind.
static func parse_line(line: String) -> Dictionary:
	var space := line.find(" ")
	if space < 0:
		return {"kind": "", "text": line}
	return {"kind": line.substr(0, space), "text": line.substr(space + 1)}


## Sends `log_line` for each complete line the build has added to its log since the last look.
## Bytes are cut at a newline before decoding, so a multi-byte character split across two
## looks is never garbled.
func _read_log() -> void:
	if not FileAccess.file_exists(_log_path):
		return
	var file := FileAccess.open(_log_path, FileAccess.READ)
	if file == null:
		return
	file.seek(_log_offset)
	var bytes := file.get_buffer(file.get_length() - _log_offset)
	_log_offset += bytes.size()
	_log_partial.append_array(bytes)
	var last_newline := _log_partial.size() - 1
	while last_newline >= 0 and _log_partial[last_newline] != NEWLINE_BYTE:
		last_newline -= 1
	if last_newline < 0:
		return
	var complete := _log_partial.slice(0, last_newline).get_string_from_utf8()
	_log_partial = _log_partial.slice(last_newline + 1)
	for line in complete.split("\n"):
		log_line.emit(line.trim_suffix("\r"))


## Sends progress for the lines added since the last look. Returns `[kind, text]` of the
## ending line, or an empty array while the build goes on.
func _read_new_lines() -> Array:
	if not FileAccess.file_exists(_progress_path):
		return []
	var lines := FileAccess.get_file_as_string(_progress_path).split("\n", false)
	var ending := []
	while _lines_seen < lines.size():
		var parsed := parse_line(lines[_lines_seen])
		_lines_seen += 1
		match parsed["kind"]:
			KIND_STEP:
				_report_step(parsed["text"])
			KIND_DONE, KIND_FAILED:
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


## Ends the stage with `message`, stopping Blender if it is somehow still running.
func _finish(ok: bool, message: String) -> void:
	_active = false
	# A last line written without a newline (a crash) is still shown.
	if not _log_partial.is_empty():
		log_line.emit(_log_partial.get_string_from_utf8())
		_log_partial = PackedByteArray()
	launcher.stop(_pid)
	finished.emit(ok, message)


## Checks again after `POLL_S`, on the main loop's timer so no node is needed. A timer left
## over from an earlier run carries an old generation and does nothing.
func _schedule_poll() -> void:
	var tree := Engine.get_main_loop() as SceneTree
	if tree == null:
		return
	var generation := _generation
	tree.create_timer(POLL_S).timeout.connect(func() -> void:
		if generation == _generation:
			poll())
