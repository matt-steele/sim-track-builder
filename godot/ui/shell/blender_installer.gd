## Downloads and installs the pinned Blender the first time the polished export needs it
## (TP-144), so nobody installs Blender by hand. The pinned release, its checksum and its
## address come from `blender_plus/scripts/blender/pins.env`. The archive is downloaded into a
## per-user data folder, its SHA-256 is checked, it is unpacked beside the final folder and
## moved into place in one step, so a cancelled or failed install never leaves a half-made
## Blender that later runs would trust. A finished install is reused by every later export.
extends RefCounted

const BlenderPins := preload("res://ui/shell/blender_pins.gd")
const BlenderDownloader := preload("res://ui/shell/blender_downloader.gd")
const BlenderExtractor := preload("res://ui/shell/blender_extractor.gd")

## Sent as the install moves on: a line for the status card and the share done, 0 to 1.
signal progress(text: String, fraction: float)
## Sent once when the install ends: whether Blender is ready, and why not when it is not.
signal finished(ok: bool, message: String)

## Folders under the per-user data folder: the app, then Blender.
const APP_FOLDER := "SimTrackBuilder"
const BLENDER_FOLDER := "blender"
## Suffixes of the download and the unpacking folder while they are not final.
const PART_SUFFIX := ".part"
const PARTIAL_SUFFIX := ".partial"
## Share of the install taken by the download; checking and unpacking take the rest.
const DOWNLOAD_SHARE := 0.8
## Seconds between looks at the download and the unpacking.
const POLL_S := 0.25
## Status texts. `%d` is a percentage, `%s` the Blender version.
const DOWNLOAD_TEXT := "Downloading Blender %s (first use only): %d%%"
const MIRROR_TEXT := "Trying Blender download mirror %d..."
const CHECKING_TEXT := "Checking the Blender download..."
const UNPACKING_TEXT := "Unpacking Blender (first use only)..."
const READY_TEXT := "Blender %s is ready."
## Failure texts.
const NO_PINS_TEXT := "The Blender version file was not found (set STB_BLENDER_PLUS or STB_BLENDER)."
const CHECKSUM_TEXT := "The Blender download failed its checksum check and was deleted. Try again."
const CANCELLED_TEXT := "The Blender download was cancelled."
const NO_FOLDER_TEXT := "Could not create the Blender folder %s."
const MOVE_FAILED_TEXT := "Blender was unpacked but could not be moved into %s."
const NOT_FOUND_TEXT := "Blender was unpacked but its program was not found at %s."

## The per-user data folder (`func() -> String`); replaced in tests.
var data_dir: Callable = func() -> String: return OS.get_data_dir()
## The operating system and processor names; replaced in tests.
var os_name: Callable = func() -> String: return OS.get_name()
var arch_name: Callable = func() -> String: return Engine.get_architecture_name()
## Moves the download; replaced in tests.
var downloader: RefCounted = BlenderDownloader.new()
## Unpacks the download; replaced in tests.
var extractor: RefCounted = BlenderExtractor.new()
## Moves a folder into place: `func(from: String, to: String) -> int` (an `Error`); replaced in tests.
var move_folder: Callable = func(from: String, to: String) -> int: return DirAccess.rename_absolute(from, to)
## Unpack on a worker thread so the editor stays responsive; tests turn it off.
var use_thread := true

var _asset := {}
var _archive := ""
var _partial := ""
var _final := ""
var _active := false
var _cancelled := false
var _generation := 0
var _thread: Thread
var _unpack_error := ""
var _url_index := 0
var _first_error := ""


func _init() -> void:
	downloader.finished.connect(_on_download_finished)


## Whether an install is running.
func is_running() -> bool:
	return _active


## The pinned asset for this computer read from `plus_folder`, or `{error}`.
func asset(plus_folder: String) -> Dictionary:
	var path := plus_folder.path_join(BlenderPins.PINS_FILE)
	if plus_folder.is_empty() or not FileAccess.file_exists(path):
		return {"error": NO_PINS_TEXT}
	var pins := BlenderPins.parse(FileAccess.get_file_as_string(path))
	return BlenderPins.asset_for(pins, os_name.call(), arch_name.call())


## The folder one Blender version installs into.
func install_folder(version: String) -> String:
	return data_dir.call().path_join(APP_FOLDER).path_join(BLENDER_FOLDER).path_join(version)


## The installed Blender program for `plus_folder`'s pin, or "" when it is not installed.
func installed_binary(plus_folder: String) -> String:
	var found := asset(plus_folder)
	if found.has("error"):
		return ""
	var binary: String = install_folder(found["version"]).path_join(found["binary"])
	return binary if FileAccess.file_exists(binary) else ""


## Why an install cannot be attempted here, or "" when it can.
func unavailable_reason(plus_folder: String) -> String:
	return str(asset(plus_folder).get("error", ""))


## Installs Blender for `plus_folder`'s pin. Returns false, and sends `finished`, when it
## could not start; sends `finished(true)` at once when it is already installed.
func install(plus_folder: String) -> bool:
	# Step 1: read the pin; an installed Blender needs no work.
	_asset = asset(plus_folder)
	if _asset.has("error"):
		finished.emit(false, _asset["error"])
		return false
	_final = install_folder(_asset["version"])
	if not installed_binary(plus_folder).is_empty():
		finished.emit(true, READY_TEXT % _asset["version"])
		return true
	# Step 2: clear leftovers of an earlier try and make the folder.
	_partial = _final + PARTIAL_SUFFIX
	_archive = _final.get_base_dir().path_join(_asset["name"]) + PART_SUFFIX
	if DirAccess.make_dir_recursive_absolute(_final.get_base_dir()) != OK:
		finished.emit(false, NO_FOLDER_TEXT % _final.get_base_dir())
		return false
	_remove_tree(_partial)
	DirAccess.remove_absolute(_archive)
	# Step 3: download.
	_active = true
	_cancelled = false
	_generation += 1
	_url_index = 0
	_first_error = ""
	progress.emit(DOWNLOAD_TEXT % [_asset["version"], 0], 0.0)
	_try_download()
	return _active


## Stops the install now and deletes what it made. Sends `finished` as cancelled.
func cancel() -> void:
	if not _active:
		return
	_cancelled = true
	_generation += 1
	downloader.cancel()
	if _thread == null:
		_end(false, CANCELLED_TEXT)
	# An unpacking thread cannot be interrupted; `_poll_unpack` ends the install when it returns.


## Sends the download's progress; polled on a timer.
func poll_download() -> void:
	if _active and downloader.is_running():
		var share: float = downloader.fraction()
		var text: String = DOWNLOAD_TEXT % [_asset["version"], int(share * 100.0)]
		progress.emit(text, share * DOWNLOAD_SHARE)
		_schedule_poll()


## Starts the download from the current address; a refusal is handled like a failed download.
func _try_download() -> void:
	if downloader.start(_asset["urls"][_url_index], _archive):
		_schedule_poll()


## The download ended: on failure try the next mirror, else check it and unpack it.
func _on_download_finished(ok: bool, error: String) -> void:
	if not _active:
		return
	if not ok:
		if _first_error.is_empty():
			_first_error = error
		DirAccess.remove_absolute(_archive)
		_url_index += 1
		if _url_index < _asset["urls"].size():
			progress.emit(MIRROR_TEXT % _url_index, 0.0)
			_generation += 1
			_try_download()
		else:
			_end(false, _first_error)
		return
	progress.emit(CHECKING_TEXT, DOWNLOAD_SHARE)
	if FileAccess.get_sha256(_archive) != _asset["sha256"]:
		_end(false, CHECKSUM_TEXT)
		return
	progress.emit(UNPACKING_TEXT, DOWNLOAD_SHARE + (1.0 - DOWNLOAD_SHARE) / 2.0)
	_start_unpack()


## Unpacks on a worker thread, or at once when threads are off.
func _start_unpack() -> void:
	if use_thread:
		_thread = Thread.new()
		_thread.start(_unpack)
		_schedule_unpack_poll()
	else:
		_unpack()
		_finish_unpack()


## The unpacking work: runs the extractor into the partial folder.
func _unpack() -> void:
	_unpack_error = extractor.extract(_asset["kind"], _archive, _partial)


## Looks at the unpacking thread once.
func poll_unpack() -> void:
	if _thread != null and not _thread.is_alive():
		_thread.wait_to_finish()
		_thread = null
		_finish_unpack()
	elif _thread != null:
		_schedule_unpack_poll()


## Unpacking returned: move the folder into place, or clean up.
func _finish_unpack() -> void:
	var binary: String = _partial.path_join(_asset["binary"])
	if _cancelled:
		_end(false, CANCELLED_TEXT)
	elif not _unpack_error.is_empty():
		_end(false, _unpack_error)
	elif not FileAccess.file_exists(binary):
		_end(false, NOT_FOUND_TEXT % binary)
	else:
		# A stale folder from an earlier broken install would block the move; clear it first.
		_remove_tree(_final)
		if move_folder.call(_partial, _final) != OK:
			_end(false, MOVE_FAILED_TEXT % _final)
		else:
			_end(true, READY_TEXT % _asset["version"])


## Ends the install: deletes the download and any partial folder, then reports.
func _end(ok: bool, message: String) -> void:
	_active = false
	DirAccess.remove_absolute(_archive)
	_remove_tree(_partial)
	finished.emit(ok, message)


## Deletes `path` and everything in it, if it exists.
func _remove_tree(path: String) -> void:
	if not DirAccess.dir_exists_absolute(path):
		return
	for sub in DirAccess.get_directories_at(path):
		_remove_tree(path.path_join(sub))
	for file in DirAccess.get_files_at(path):
		DirAccess.remove_absolute(path.path_join(file))
	DirAccess.remove_absolute(path)


## Looks at the download again after `POLL_S`; a stale timer does nothing.
func _schedule_poll() -> void:
	_after_poll(poll_download)


## Looks at the unpacking again after `POLL_S`.
func _schedule_unpack_poll() -> void:
	_after_poll(poll_unpack)


## Calls `action` after `POLL_S` on the main loop's timer, unless the run changed meanwhile.
func _after_poll(action: Callable) -> void:
	var tree := Engine.get_main_loop() as SceneTree
	if tree == null:
		return
	var generation := _generation
	tree.create_timer(POLL_S).timeout.connect(func() -> void:
		if generation == _generation or _thread != null:
			action.call())
