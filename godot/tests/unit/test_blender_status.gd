## Unit tests for ui/shell/blender_status.gd.
extends "res://tests/unit_test.gd"

const BlenderStatus := preload("res://ui/shell/blender_status.gd")


## A status in `state` with a pinned 5.2.6, found version `version` and downloadable or not.
func _status(state: int, version := "", downloadable := true) -> RefCounted:
	var status: RefCounted = BlenderStatus.new()
	status.state = state
	status.version = version
	status.series = "5.2"
	status.pinned_version = "5.2.6"
	status.downloadable = downloadable
	return status


func test_series_is_the_first_two_numbers() -> void:
	check(BlenderStatus.series_of("5.2.6") == "5.2", "three numbers")
	check(BlenderStatus.series_of(" 5.0 ") == "5.0", "two numbers")
	check(BlenderStatus.series_of("5") == "" and BlenderStatus.series_of("") == "", "too short")


func test_the_version_is_read_from_blender_output() -> void:
	check(BlenderStatus.parse_version("Blender 5.2.6\n\tbuild date: x") == "5.2.6", "full")
	check(BlenderStatus.parse_version("Blender 4.5") == "4.5", "short")
	check(BlenderStatus.parse_version("not blender") == "", "none")


func test_only_a_ready_status_can_run() -> void:
	check(_status(BlenderStatus.State.READY).is_ready(), "ready")
	check(not _status(BlenderStatus.State.NOT_INSTALLED).is_ready(), "missing")


func test_the_download_is_offered_only_where_it_can_fix_the_state() -> void:
	check(_status(BlenderStatus.State.NOT_INSTALLED).offers_download(), "missing")
	check(_status(BlenderStatus.State.WRONG_SERIES, "5.0.1").offers_download(), "wrong series")
	check(not _status(BlenderStatus.State.WRONG_SERIES, "5.0.1", false).offers_download(), "env kept")
	check(not _status(BlenderStatus.State.READY).offers_download(), "ready")
	check(not _status(BlenderStatus.State.NOT_INSTALLED, "", false).offers_download(), "no pin")


func test_headlines_name_the_state() -> void:
	check(_status(BlenderStatus.State.READY, "5.2.6").headline() == "Blender 5.2.6 ready", "ready")
	check(_status(BlenderStatus.State.READY).headline() == BlenderStatus.READY_UNKNOWN_TEXT, "unknown version")
	check(_status(BlenderStatus.State.NOT_INSTALLED).headline() == BlenderStatus.MISSING_TEXT, "missing")
	check(_status(BlenderStatus.State.WRONG_SERIES, "5.0.1").headline() == "Found Blender 5.0.1", "wrong")
	check(_status(BlenderStatus.State.DOWNLOADING).headline() == BlenderStatus.DOWNLOADING_TEXT, "downloading")
	check(_status(BlenderStatus.State.UNAVAILABLE).headline() == BlenderStatus.UNAVAILABLE_TEXT, "unavailable")


func test_details_explain_the_state() -> void:
	var ready := _status(BlenderStatus.State.READY, "5.2.6")
	ready.source = BlenderStatus.SOURCE_OWN
	check(ready.detail() == BlenderStatus.SOURCE_OWN, "source")
	check(_status(BlenderStatus.State.NOT_INSTALLED).detail() == "Polished export needs Blender 5.2.x.", "needs")
	var failed := _status(BlenderStatus.State.NOT_INSTALLED)
	failed.message = "offline"
	check(failed.detail() == "offline", "last failure wins")
	var wrong := _status(BlenderStatus.State.WRONG_SERIES, "5.0.1")
	wrong.source = BlenderStatus.SOURCE_SYSTEM
	check(wrong.detail().contains("5.2.x") and wrong.detail().contains("found on this computer"), wrong.detail())
	check(_status(BlenderStatus.State.WRONG_SERIES, "5.0.1", false).detail().contains("STB_BLENDER"), "env advice")
	var busy := _status(BlenderStatus.State.DOWNLOADING)
	busy.message = "Downloading Blender 5.2.6: 10%"
	check(busy.detail() == busy.message, "progress line")


func test_the_button_text_matches_the_fix() -> void:
	check(_status(BlenderStatus.State.NOT_INSTALLED).action_text() == "Download Blender 5.2.6 (about 350 MB)", "download")
	check(_status(BlenderStatus.State.WRONG_SERIES, "5.0.1").action_text() == "Install Blender 5.2 beside it", "beside")
	check(_status(BlenderStatus.State.DOWNLOADING).action_text() == BlenderStatus.CANCEL_TEXT, "cancel")
	check(_status(BlenderStatus.State.READY).action_text() == "", "none")
