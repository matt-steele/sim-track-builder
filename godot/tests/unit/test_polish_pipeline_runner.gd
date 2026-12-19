## Unit tests for ui/shell/polish_pipeline_runner.gd, with stub stages.
extends "res://tests/unit_test.gd"

const PipelineRunner := preload("res://ui/shell/polish_pipeline_runner.gd")
const PolishRequest := preload("res://ui/shell/polish_request.gd")


## Stands in for the packet stage.
class StubPacket:
	extends RefCounted
	signal finished(ok: bool, message: String)
	var session: RefCounted
	var track_id_source := Callable()
	var packet_folder := "/out/my_track_blender"
	var reason := ""
	var runs := 0

	func unavailable_reason() -> String:
		return reason

	func run(_request: RefCounted) -> bool:
		runs += 1
		return true


## Stands in for the Blender downloader.
class StubInstaller:
	extends RefCounted
	signal progress(text: String, fraction: float)
	signal finished(ok: bool, message: String)
	var running := false
	var asked := ""
	var cancelled := 0

	func is_running() -> bool:
		return running

	func install(plus: String) -> bool:
		asked = plus
		running = true
		return true

	func cancel() -> void:
		cancelled += 1
		running = false
		finished.emit(false, "cancelled")


## Stands in for the tool finder of the Blender stage.
class StubTools:
	extends RefCounted

	func find_plus() -> String:
		return "/plus"


## Stands in for the Blender stage.
class StubBlender:
	extends RefCounted
	signal progress(text: String, fraction: float)
	signal log_line(line: String)
	signal finished(ok: bool, message: String)
	var reason := ""
	var running := false
	var asked: Array = []
	var cancelled := 0
	var install_needed := false
	var tools := StubTools.new()
	var write_stbg := false

	func unavailable_reason() -> String:
		return reason

	func needs_install() -> bool:
		return install_needed

	func is_running() -> bool:
		return running

	func run(folder: String, id: String, out: String) -> bool:
		asked = [folder, id, out]
		running = true
		return true

	func cancel() -> void:
		cancelled += 1
		running = false
		finished.emit(false, "cancelled")


## Stands in for the .stbg stage.
class StubStbg:
	extends RefCounted
	signal progress(text: String, fraction: float)
	signal finished(ok: bool, message: String)
	var running := false
	var asked: Array = []
	var cancelled := 0

	func is_running() -> bool:
		return running

	func run(out: String, id: String) -> bool:
		asked = [out, id]
		running = true
		return true

	func cancel() -> void:
		cancelled += 1
		running = false
		finished.emit(false, "cancelled")


## A pipeline over stubs, with a track id source.
func _pipeline(packet: StubPacket, blender: StubBlender) -> RefCounted:
	var runner: RefCounted = PipelineRunner.new()
	runner.packet_runner = packet
	runner.blender_runner = blender
	runner.installer = StubInstaller.new()
	runner.stbg_runner = StubStbg.new()
	runner.stbg_runner.progress.connect(runner._on_stbg_progress)
	runner.stbg_runner.finished.connect(runner._on_stbg_finished)
	runner.installer.progress.connect(runner._on_install_progress)
	runner.installer.finished.connect(runner._on_install_finished)
	packet.finished.connect(runner._on_packet_finished)
	blender.progress.connect(runner._on_blender_progress)
	blender.finished.connect(runner._on_blender_finished)
	blender.log_line.connect(runner._on_blender_log_line)
	packet.track_id_source = func() -> String: return "my_track"
	return runner


func _request(stbg := false, kn5 := true) -> RefCounted:
	var request: RefCounted = PolishRequest.new()
	request.set_format(PolishRequest.FORMAT_KN5, kn5)
	request.set_format(PolishRequest.FORMAT_STBG, stbg)
	request.folder = "/out"
	return request


## Records the signals of `runner`.
func _watch(runner: RefCounted) -> Dictionary:
	var seen := {"progress": [], "finished": []}
	runner.progress.connect(func(text: String, fraction: float) -> void: seen["progress"].append([text, fraction]))
	runner.finished.connect(func(ok: bool, message: String) -> void: seen["finished"].append([ok, message]))
	return seen


func test_the_real_stages_are_wired_by_default() -> void:
	var runner: RefCounted = PipelineRunner.new()
	runner.set_session(null, func() -> String: return "id")
	check(runner.packet_runner.track_id_source.call() == "id", "session handed on")
	check(not runner.is_running(), "idle")


func test_unavailable_reason_comes_from_the_first_stage_that_cannot_run() -> void:
	var packet := StubPacket.new()
	var blender := StubBlender.new()
	var runner := _pipeline(packet, blender)
	check(runner.unavailable_reason().is_empty(), "ready")
	blender.reason = "no blender"
	check(runner.unavailable_reason() == "no blender", "blender")
	packet.reason = "no track"
	check(runner.unavailable_reason() == "no track", "packet first")


func test_the_packet_comes_first_then_blender_with_the_chosen_folder() -> void:
	var packet := StubPacket.new()
	var blender := StubBlender.new()
	var runner := _pipeline(packet, blender)
	var seen := _watch(runner)
	check(runner.run(_request()), "started")
	check(runner.is_running(), "running")
	check(packet.runs == 1 and blender.asked.is_empty(), "packet only")
	packet.finished.emit(true, "wrote")
	check(blender.asked == ["/out/my_track_blender", "my_track", "/out"], "blender asked %s" % [blender.asked])
	blender.progress.emit("step", 0.5)
	check_near(seen["progress"][1][1], PipelineRunner.PACKET_SHARE + 0.5 * (1.0 - PipelineRunner.PACKET_SHARE), "mapped share")
	blender.finished.emit(true, "all done")
	check(seen["finished"] == [[true, "all done"]], "ended ok")
	check(not runner.is_running(), "idle again")


func test_a_failed_packet_ends_the_export_without_blender() -> void:
	var blender := StubBlender.new()
	var runner := _pipeline(StubPacket.new(), blender)
	var seen := _watch(runner)
	runner.run(_request())
	runner._on_packet_finished(false, "no layout")
	check(seen["finished"] == [[false, "no layout"]], "failure passed on")
	check(blender.asked.is_empty(), "blender not started")


func test_requests_are_refused_for_a_bad_request_and_a_busy_runner() -> void:
	var runner := _pipeline(StubPacket.new(), StubBlender.new())
	var seen := _watch(runner)
	check(not runner.run(PolishRequest.new()), "empty request")
	runner.run(_request())
	check(not runner.run(_request()), "second run")
	check(seen["finished"][1][1] == PipelineRunner.RUNNING_TEXT, "busy text")


func test_a_refused_request_is_logged_as_well_as_reported() -> void:
	var runner := _pipeline(StubPacket.new(), StubBlender.new())
	var logged: Array = []
	runner.log.connect(func(text: String, _raw: bool) -> void: logged.append(text))
	runner.run(PolishRequest.new())
	check(logged == [PolishRequest.NO_FORMAT_TEXT], "logged %s" % [logged])


func test_asking_for_stbg_packs_it_after_blender_and_reports_both() -> void:
	var packet := StubPacket.new()
	var blender := StubBlender.new()
	var runner := _pipeline(packet, blender)
	var seen := _watch(runner)
	runner.run(_request(true))
	check(blender.write_stbg, "blender asked for the handoff")
	packet.finished.emit(true, "wrote")
	blender.progress.emit("step", 1.0)
	check_near(seen["progress"][1][1], 1.0 - PipelineRunner.STBG_SHARE, "blender stops short of the .stbg share")
	blender.finished.emit(true, "all done")
	check(runner.stbg_runner.asked == ["/out", "my_track"] and runner.is_running(), "packing started")
	runner.stbg_runner.progress.emit("pack", 0.5)
	check_near(seen["progress"][2][1], 1.0 - PipelineRunner.STBG_SHARE / 2.0, "stbg share")
	runner.stbg_runner.finished.emit(true, "packed")
	check(seen["finished"] == [[true, "all done. packed"]], "both results %s" % [seen["finished"]])
	check(not runner.is_running(), "idle again")


func test_stbg_only_runs_the_same_build_and_the_packer() -> void:
	var packet := StubPacket.new()
	var blender := StubBlender.new()
	var runner := _pipeline(packet, blender)
	var seen := _watch(runner)
	check(runner.run(_request(true, false)), "stbg only is accepted")
	packet.finished.emit(true, "wrote")
	blender.finished.emit(true, "built")
	runner.stbg_runner.finished.emit(false, "pack failed")
	check(seen["finished"] == [[false, "pack failed"]], "failure shown alone")


func test_a_failed_blender_build_skips_the_packer_and_cancel_stops_it() -> void:
	var packet := StubPacket.new()
	var blender := StubBlender.new()
	var runner := _pipeline(packet, blender)
	var seen := _watch(runner)
	runner.run(_request(true))
	packet.finished.emit(true, "wrote")
	blender.finished.emit(false, "boom")
	check(runner.stbg_runner.asked.is_empty() and seen["finished"] == [[false, "boom"]], "no packing")
	runner.run(_request(true))
	packet.finished.emit(true, "wrote")
	blender.finished.emit(true, "built")
	blender.running = false
	runner.cancel()
	check(runner.stbg_runner.cancelled == 1 and seen["finished"][1] == [false, "cancelled"], "packer cancelled")
	runner.stbg_runner.finished.emit(true, "late")
	check(seen["finished"].size() == 2, "late result ignored")


func test_cancel_stops_blender_or_prevents_it_starting() -> void:
	var packet := StubPacket.new()
	var blender := StubBlender.new()
	var runner := _pipeline(packet, blender)
	var seen := _watch(runner)
	runner.cancel()
	check(seen["finished"].is_empty(), "nothing running")
	runner.run(_request())
	runner.cancel()
	packet.finished.emit(true, "wrote")
	check(blender.asked.is_empty(), "blender never started")
	check(seen["finished"][0][1] == PipelineRunner.PolishBlenderRunner.CANCELLED_TEXT, "cancelled while writing")
	runner.run(_request())
	packet.finished.emit(true, "wrote")
	runner.cancel()
	check(blender.cancelled == 1, "blender cancelled")
	check(seen["finished"][1] == [false, "cancelled"], "ended once")
	packet.finished.emit(true, "late")
	check(seen["finished"].size() == 2, "late packet result ignored")


func test_the_log_carries_the_editors_steps_and_the_builds_lines() -> void:
	var packet := StubPacket.new()
	var blender := StubBlender.new()
	var runner := _pipeline(packet, blender)
	var seen: Array = []
	runner.log.connect(func(text: String, raw: bool) -> void: seen.append([text, raw]))
	runner.run(_request())
	packet.finished.emit(true, "wrote")
	blender.log_line.emit("12:00:00 out hi")
	blender.progress.emit("step", 0.5)
	blender.finished.emit(false, "boom")
	check(seen == [[PipelineRunner.PACKET_TEXT, false], ["12:00:00 out hi", true], ["step", false], ["boom", false]], "log %s" % [seen])


func test_a_missing_blender_that_can_be_downloaded_is_not_a_blocker() -> void:
	var blender := StubBlender.new()
	blender.reason = "no blender"
	blender.install_needed = true
	var runner := _pipeline(StubPacket.new(), blender)
	check(runner.unavailable_reason().is_empty(), "download allowed")


func test_blender_is_downloaded_before_the_build_and_progress_is_split() -> void:
	var packet := StubPacket.new()
	var blender := StubBlender.new()
	blender.install_needed = true
	var runner := _pipeline(packet, blender)
	var seen := _watch(runner)
	runner.run(_request())
	packet.finished.emit(true, "wrote")
	check(runner.installer.asked == "/plus" and blender.asked.is_empty(), "download first")
	runner.installer.progress.emit("Downloading", 0.5)
	check_near(seen["progress"][1][1], PipelineRunner.PACKET_SHARE + 0.5 * PipelineRunner.INSTALL_SHARE, "install share")
	runner.installer.finished.emit(true, "ready")
	check(blender.asked == ["/out/my_track_blender", "my_track", "/out"], "build started")
	blender.progress.emit("step", 0.0)
	check_near(seen["progress"][2][1], PipelineRunner.PACKET_SHARE + PipelineRunner.INSTALL_SHARE, "build after download")


func test_a_download_outside_an_export_does_not_move_the_progress() -> void:
	var runner := _pipeline(StubPacket.new(), StubBlender.new())
	var seen := _watch(runner)
	runner.installer.progress.emit("Downloading", 0.5)
	check(seen["progress"].is_empty(), "idle runner stays quiet")


func test_a_failed_download_ends_the_export() -> void:
	var packet := StubPacket.new()
	var blender := StubBlender.new()
	blender.install_needed = true
	var runner := _pipeline(packet, blender)
	var seen := _watch(runner)
	runner.run(_request())
	packet.finished.emit(true, "wrote")
	runner.installer.finished.emit(false, "offline")
	check(seen["finished"] == [[false, "offline"]], "failure passed on")
	check(blender.asked.is_empty() and not runner.is_running(), "no build")
	runner._on_install_finished(true, "late")
	check(blender.asked.is_empty(), "ignored when idle")


func test_cancel_stops_a_running_download() -> void:
	var packet := StubPacket.new()
	var blender := StubBlender.new()
	blender.install_needed = true
	var runner := _pipeline(packet, blender)
	var seen := _watch(runner)
	runner.run(_request())
	packet.finished.emit(true, "wrote")
	runner.cancel()
	check(runner.installer.cancelled == 1 and blender.cancelled == 0, "download cancelled")
	check(seen["finished"] == [[false, "cancelled"]], "ended cancelled")
