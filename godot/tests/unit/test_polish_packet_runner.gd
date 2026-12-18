## Unit tests for ui/shell/polish_packet_runner.gd, with a stub session.
extends "res://tests/unit_test.gd"

const PacketRunner := preload("res://ui/shell/polish_packet_runner.gd")
const PolishRequest := preload("res://ui/shell/polish_request.gd")

## Folder the stub reports writing.
const STUB_FOLDER := "/out/track_blender"


## A session stub: records the export it was asked for and replays canned poll results.
class StubSession:
	extends RefCounted
	var refuse := ""
	var asked: Array = []
	var result := {"ready": true, "ok": true, "message": STUB_FOLDER, "note": ""}
	var busy := false

	func start_blender_export(dir: String, id: String) -> String:
		asked = [dir, id]
		return refuse

	func poll_export() -> Dictionary:
		return result

	func export_busy() -> bool:
		return busy


func _runner(stub: StubSession) -> RefCounted:
	var runner: RefCounted = PacketRunner.new()
	runner.session = stub
	runner.track_id_source = func() -> String: return "my_track"
	return runner


func _request() -> RefCounted:
	var request: RefCounted = PolishRequest.new()
	request.set_format(PolishRequest.FORMAT_KN5, true)
	request.folder = "/out"
	return request


func test_without_a_session_it_says_so() -> void:
	var runner: RefCounted = PacketRunner.new()
	check(runner.unavailable_reason() == PacketRunner.NO_SESSION_TEXT, "no session")
	check(_runner(StubSession.new()).unavailable_reason().is_empty(), "ready with a session")


func test_run_queues_the_packet_with_the_chosen_folder_and_track_id() -> void:
	var stub := StubSession.new()
	var runner := _runner(stub)
	check(runner.run(_request()), "started")
	check(stub.asked == ["/out", "my_track"], "asked %s" % [stub.asked])


func test_run_reports_a_refusal_and_a_bad_request() -> void:
	var stub := StubSession.new()
	stub.refuse = "no layout"
	var runner := _runner(stub)
	var seen: Array = []
	runner.finished.connect(func(ok: bool, message: String) -> void: seen.append([ok, message]))
	check(not runner.run(_request()), "refused")
	check(seen == [[false, "no layout"]], "reason %s" % [seen])
	seen.clear()
	check(not runner.run(PolishRequest.new()), "empty request")
	check(seen == [[false, PolishRequest.NO_FORMAT_TEXT]], "request problem %s" % [seen])


func test_poll_reports_the_packet_folder_when_done() -> void:
	var stub := StubSession.new()
	var runner := _runner(stub)
	var seen: Array = []
	runner.finished.connect(func(ok: bool, message: String) -> void: seen.append([ok, message]))
	check(runner.poll(), "ended")
	check(runner.packet_folder == STUB_FOLDER, "folder kept")
	check(seen == [[true, PacketRunner.PACKET_DONE_TEXT % STUB_FOLDER]], "message %s" % [seen])


func test_poll_reports_a_failure_without_a_folder() -> void:
	var stub := StubSession.new()
	stub.result = {"ready": true, "ok": false, "message": "disk full", "note": ""}
	var runner := _runner(stub)
	var seen: Array = []
	runner.finished.connect(func(ok: bool, message: String) -> void: seen.append([ok, message]))
	check(runner.poll() and runner.packet_folder.is_empty(), "failed")
	check(seen == [[false, "disk full"]], "reason %s" % [seen])


func test_poll_waits_while_the_export_runs() -> void:
	var stub := StubSession.new()
	stub.result = {"ready": false, "ok": false, "message": "", "note": ""}
	stub.busy = true
	var runner := _runner(stub)
	check(not runner.poll(), "still running")


func test_poll_says_so_when_another_export_replaced_it() -> void:
	var stub := StubSession.new()
	stub.result = {"ready": false, "ok": false, "message": "", "note": ""}
	var runner := _runner(stub)
	var seen: Array = []
	runner.finished.connect(func(ok: bool, message: String) -> void: seen.append([ok, message]))
	check(runner.poll(), "ended")
	check(seen == [[false, PacketRunner.REPLACED_TEXT]], "replaced %s" % [seen])


func test_run_refuses_while_another_export_runs() -> void:
	var stub := StubSession.new()
	stub.busy = true
	var runner := _runner(stub)
	var seen: Array = []
	runner.finished.connect(func(ok: bool, message: String) -> void: seen.append([ok, message]))
	check(not runner.run(_request()) and stub.asked.is_empty(), "not started")
	check(seen == [[false, PacketRunner.BUSY_TEXT]], "busy %s" % [seen])
