## Unit tests for ui/shell/blender_downloader.gd (no network: the status handling and guards).
extends "res://tests/unit_test.gd"

const BlenderDownloader := preload("res://ui/shell/blender_downloader.gd")


func test_interpret_names_a_network_failure_and_a_bad_status() -> void:
	var downloader: RefCounted = BlenderDownloader.new()
	check(downloader.interpret(HTTPRequest.RESULT_SUCCESS, 200).is_empty(), "ok")
	check(downloader.interpret(HTTPRequest.RESULT_CANT_CONNECT, 0) == BlenderDownloader.NETWORK_TEXT % HTTPRequest.RESULT_CANT_CONNECT, "offline")
	check(downloader.interpret(HTTPRequest.RESULT_SUCCESS, 404) == BlenderDownloader.STATUS_TEXT % 404, "404")


func test_an_idle_downloader_reports_nothing() -> void:
	var downloader: RefCounted = BlenderDownloader.new()
	check(not downloader.is_running(), "idle")
	check_near(downloader.fraction(), 0.0, "no fraction")
	downloader.cancel()
	check(not downloader.is_running(), "cancel is harmless")


func test_a_download_runs_and_finishes_through_the_signal() -> void:
	var downloader: RefCounted = BlenderDownloader.new()
	var seen := []
	downloader.finished.connect(func(ok: bool, error: String) -> void: seen.append([ok, error]))
	# A second start while one runs is refused without touching the network.
	downloader._active = true
	check(not downloader.start("https://example.test/x", "user://never.part"), "refused")
	check(seen.size() == 1 and not seen[0][0], "failure reported")
	downloader.cancel()
	check(not downloader.is_running(), "idle again")


func test_a_finished_request_sends_its_result_and_frees_the_node() -> void:
	var downloader: RefCounted = BlenderDownloader.new()
	var seen := []
	downloader.finished.connect(func(ok: bool, error: String) -> void: seen.append([ok, error]))
	downloader._on_completed(HTTPRequest.RESULT_SUCCESS, 200, PackedStringArray(), PackedByteArray())
	check(seen == [[true, ""]], "success %s" % [seen])
	downloader._on_completed(HTTPRequest.RESULT_CANT_RESOLVE, 0, PackedStringArray(), PackedByteArray())
	check(not seen[1][0] and not seen[1][1].is_empty(), "failure")
