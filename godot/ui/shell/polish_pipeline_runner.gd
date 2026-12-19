## The polished export as the person sees it: the common stage writes the Blender packet
## (TP-142), then headless Blender builds the ground-truth `.blend` and the kn5 package
## (TP-143, TP-144), in the order Matt fixed on 18 Dec. The .stbg path (TP-145) is not built;
## asking for it is reported rather than silently dropped. Progress, cancel and failure
## reasons come from this one object, so the editor wires a single runner.
extends "res://ui/shell/polish_runner.gd"

const PolishPacketRunner := preload("res://ui/shell/polish_packet_runner.gd")
const PolishBlenderRunner := preload("res://ui/shell/polish_blender_runner.gd")
const PolishRequest := preload("res://ui/shell/polish_request.gd")
const BlenderInstaller := preload("res://ui/shell/blender_installer.gd")

## Sent as the export moves on: a line for the status card and the share done, 0 to 1.
signal progress(text: String, fraction: float)
## Sent for each line of the export's log: what the editor did (`raw` false, no time yet) or a
## line Blender's build printed (`raw` true, already timed).
signal log(text: String, raw: bool)
## Sent once when the export ends: whether it worked, and what was written or why it failed.
signal finished(ok: bool, message: String)

## Share of the whole export the packet stage takes (the Blender build is the rest).
const PACKET_SHARE := 0.1
## Share of the export taken by the one-time Blender download, when it is needed; the Blender
## build then takes the rest.
const INSTALL_SHARE := 0.5
## Status text while the packet is written.
const PACKET_TEXT := "Writing the Blender packet..."
## Shown when only .stbg was asked for.
const STBG_ONLY_TEXT := "The .stbg export is not built yet. Tick .kn5."
## Added to the success text when .stbg was ticked too.
const STBG_SKIPPED_TEXT := " (.stbg is not built yet and was skipped.)"
## Shown when a second export is started while one runs.
const RUNNING_TEXT := "A polished export is already running."

## Writes the Blender packet.
var packet_runner: RefCounted = PolishPacketRunner.new()
## Runs headless Blender on the packet.
var blender_runner: RefCounted = PolishBlenderRunner.new()

## Downloads Blender on first use (TP-144).
var installer: RefCounted = BlenderInstaller.new()

var _request: RefCounted
var _blender_base := PACKET_SHARE
var _running := false
var _cancelled := false


func _init() -> void:
	packet_runner.finished.connect(_on_packet_finished)
	blender_runner.progress.connect(_on_blender_progress)
	blender_runner.finished.connect(_on_blender_finished)
	blender_runner.log_line.connect(_on_blender_log_line)
	installer.progress.connect(_on_install_progress)
	installer.finished.connect(_on_install_finished)


## The editor's track session, handed to the packet stage.
func set_session(session: RefCounted, track_id_source: Callable) -> void:
	packet_runner.session = session
	packet_runner.track_id_source = track_id_source


## Whether an export is running.
func is_running() -> bool:
	return _running


## Why the export cannot run now, or "" when it can.
func unavailable_reason() -> String:
	var reason: String = packet_runner.unavailable_reason()
	if reason.is_empty() and not blender_runner.needs_install():
		reason = blender_runner.unavailable_reason()
	return reason


## Starts the export for `request`. Returns false, and sends `finished` with the reason,
## when it could not start.
func run(request: RefCounted) -> bool:
	# Step 1: refuse a second run, an unrunnable setup, a bad request, or a .stbg-only request.
	var reason := RUNNING_TEXT if _running else unavailable_reason()
	if reason.is_empty():
		reason = request.problem()
	if reason.is_empty() and not request.wants(PolishRequest.FORMAT_KN5):
		reason = STBG_ONLY_TEXT
	if not reason.is_empty():
		log.emit(reason, false)
		finished.emit(false, reason)
		return false
	# Step 2: the packet stage goes first; its result starts Blender.
	_request = request
	_running = true
	_cancelled = false
	_blender_base = PACKET_SHARE
	progress.emit(PACKET_TEXT, 0.0)
	log.emit(PACKET_TEXT, false)
	return packet_runner.run(request)


## Cancels the export. A running Blender build stops at once; a packet being written is
## left to finish (it is small) and Blender is then not started.
func cancel() -> void:
	if not _running:
		return
	_cancelled = true
	if installer.is_running():
		installer.cancel()
	elif blender_runner.is_running():
		blender_runner.cancel()


## The packet stage ended: start Blender on it, or end the export with the failure.
func _on_packet_finished(ok: bool, message: String) -> void:
	if not _running:
		return
	if _cancelled:
		_end(false, PolishBlenderRunner.CANCELLED_TEXT)
	elif not ok:
		_end(false, message)
	elif blender_runner.needs_install():
		# Blender is downloaded once; its result starts the build.
		_blender_base = PACKET_SHARE + INSTALL_SHARE
		installer.install(blender_runner.tools.find_plus())
	else:
		_start_blender()


## Starts the Blender build. A refused start sends `finished` through the Blender runner,
## which ends the export.
func _start_blender() -> void:
	blender_runner.run(packet_runner.packet_folder, packet_runner.track_id_source.call(), _request.folder)


## The download moved on: map it onto the share after the packet.
func _on_install_progress(text: String, fraction: float) -> void:
	# A download started from the Export dialog's strip is not part of an export.
	if not _running:
		return
	progress.emit(text, PACKET_SHARE + fraction * INSTALL_SHARE)


## The download ended: build with the new Blender, or end the export with the failure.
func _on_install_finished(ok: bool, message: String) -> void:
	if not _running:
		return
	if ok:
		_start_blender()
	else:
		_end(false, message)


## Blender printed a line: passes it on to the log as it is.
func _on_blender_log_line(line: String) -> void:
	log.emit(line, true)


## Blender moved on one step: map it onto the share after the packet.
func _on_blender_progress(text: String, fraction: float) -> void:
	progress.emit(text, _blender_base + fraction * (1.0 - _blender_base))
	log.emit(text, false)


## The Blender stage ended: that is the end of the export.
func _on_blender_finished(ok: bool, message: String) -> void:
	if ok and _request.wants(PolishRequest.FORMAT_STBG):
		message += STBG_SKIPPED_TEXT
	_end(ok, message)


## Ends the export with `message`.
func _end(ok: bool, message: String) -> void:
	_running = false
	log.emit(message, false)
	finished.emit(ok, message)
