## The common first stage of a polished export (TP-142): writes the Blender packet (contract
## JSON, AC zip, aerial photo, save, checksums) into the folder chosen in the polished export
## dialog. It reuses the session's background Blender export, so the editor stays responsive.
## Later stages (headless Blender, kn5 package, .stbg tool; TP-143 to TP-145) read
## `packet_folder` and extend `run`; until they exist the export ends with the packet.
extends "res://ui/shell/polish_runner.gd"

## Sent when the packet stage ends: whether it worked, and the folder written or the reason it failed.
signal finished(ok: bool, message: String)

## Seconds between checks of the background export.
const POLL_S := 0.05
## Status text when the packet was written. `%s` is the folder.
const PACKET_DONE_TEXT := "Wrote the Blender packet to %s"
## Reason given when another export took over the session's single export slot.
const REPLACED_TEXT := "The polished export was replaced by another export."
## Reason given when an export is already running.
const BUSY_TEXT := "Another export is still running. Wait for it to finish."
## Reason given when the packet stage has no session to export from.
const NO_SESSION_TEXT := "There is no track to export."

## The editor's track session (the Rust `TrackSession`).
var session: RefCounted
## Returns the track id to name the packet after (the export panel's current id).
var track_id_source: Callable
## The folder the last packet was written to, or "" before one succeeded; later stages read it.
var packet_folder := ""


## Why the stage cannot run now, or "" when it can.
func unavailable_reason() -> String:
	if session == null or not track_id_source.is_valid():
		return NO_SESSION_TEXT
	return ""


## Starts writing the packet for `request` (a polish_request.gd) into its folder. Returns false,
## and sends `finished` with the reason, when the export could not start.
func run(request: RefCounted) -> bool:
	# Step 1: refuse to start without a session or a valid request.
	var reason := unavailable_reason()
	if reason.is_empty():
		reason = request.problem()
	# Step 2: queue the packet export (the session has one export slot, so never
	# replace a running export); an empty reply means it was queued.
	if reason.is_empty() and session.export_busy():
		reason = BUSY_TEXT
	if reason.is_empty():
		reason = session.start_blender_export(request.folder, track_id_source.call())
	if not reason.is_empty():
		finished.emit(false, reason)
		return false
	# Step 3: check on it until the result arrives.
	packet_folder = ""
	_schedule_poll()
	return true


## Checks the running export once. Returns true when it ended (and `finished` was sent).
func poll() -> bool:
	# Step 1: not ready yet means check again shortly; with nothing running, another
	# export took our slot (and its result), so say so rather than stay silent.
	var result: Dictionary = session.poll_export()
	if not result["ready"]:
		if session.export_busy():
			_schedule_poll()
			return false
		finished.emit(false, REPLACED_TEXT)
		return true
	# Step 2: remember the packet folder on success, then report either way.
	var ok: bool = result["ok"]
	var message: String = result["message"]
	if ok:
		packet_folder = message
		message = PACKET_DONE_TEXT % message
	finished.emit(ok, message)
	return true


## Checks again after `POLL_S`, on the main loop's timer so no node is needed.
func _schedule_poll() -> void:
	var tree := Engine.get_main_loop() as SceneTree
	if tree != null:
		tree.create_timer(POLL_S).timeout.connect(poll)
