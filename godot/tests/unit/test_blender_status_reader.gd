## Unit tests for ui/shell/blender_status_reader.gd, on a faked computer.
extends "res://tests/unit_test.gd"

const BlenderStatus := preload("res://ui/shell/blender_status.gd")
const BlenderStatusReader := preload("res://ui/shell/blender_status_reader.gd")
const PolishTools := preload("res://ui/shell/polish_tools.gd")


## Stands in for the installer: a pin, an installed program and a download that may run.
class StubInstaller:
	extends RefCounted
	signal progress(text: String, fraction: float)
	signal finished(ok: bool, message: String)
	var pin := {"version": "5.2.6"}
	var binary := ""
	var running := false
	var installs: Array = []
	var cancels := 0

	func asset(_plus: String) -> Dictionary:
		return pin

	func installed_binary(_plus: String) -> String:
		return binary

	func unavailable_reason(_plus: String) -> String:
		return str(pin.get("error", ""))

	func is_running() -> bool:
		return running

	func install(plus: String) -> bool:
		installs.append(plus)
		return true

	func cancel() -> void:
		cancels += 1


const SCRIPT := "/app/blender_plus/scripts/blender/build_blend.py"


## A reader over a computer with `env`, `files` and a Blender that says `version_output`.
func _reader(env := {}, files := [SCRIPT], version_output := "Blender 5.2.6") -> RefCounted:
	var reader: RefCounted = BlenderStatusReader.new()
	reader.tools.env = func(name: String) -> String: return env.get(name, "")
	reader.tools.file_exists = func(path: String) -> bool: return path in files
	reader.tools.list_dirs = func(_path: String) -> PackedStringArray: return PackedStringArray()
	var parents: Array[String] = ["/app"]
	reader.tools.plus_parents = parents
	reader.tools.installer = StubInstaller.new()
	reader.version_probe = func(_path: String) -> String: return version_output
	return reader


func test_no_blender_but_a_pin_offers_the_download() -> void:
	var status: RefCounted = _reader().read()
	check(status.state == BlenderStatus.State.NOT_INSTALLED and status.offers_download(), "download offered")
	check(status.pinned_version == "5.2.6" and status.series == "5.2", "pin read")


func test_no_blender_and_no_pin_cannot_be_fixed() -> void:
	var reader := _reader()
	reader.tools.installer.pin = {"error": "no build for this computer"}
	var status: RefCounted = reader.read()
	check(status.state == BlenderStatus.State.UNAVAILABLE and status.message == "no build for this computer", "no pin")
	check(not status.offers_download(), "nothing to press")


func test_missing_scripts_end_it_before_blender_is_looked_for() -> void:
	var status: RefCounted = _reader({}, []).read()
	check(status.state == BlenderStatus.State.UNAVAILABLE and status.message.contains("blender_plus"), "no scripts")


func test_our_own_install_is_ready_at_its_pinned_version() -> void:
	var reader := _reader()
	reader.tools.installer.binary = "/data/blender"
	reader.version_probe = func(_path: String) -> String: return "unreadable"
	var status: RefCounted = reader.read()
	check(status.state == BlenderStatus.State.READY and status.version == "5.2.6", "ready")
	check(status.source == BlenderStatus.SOURCE_OWN, "source")


func test_a_system_blender_of_the_right_series_is_ready() -> void:
	var status: RefCounted = _reader({}, [SCRIPT, "/usr/bin/blender"], "Blender 5.2.1").read()
	check(status.state == BlenderStatus.State.READY and status.version == "5.2.1", "ready")
	check(status.source == BlenderStatus.SOURCE_SYSTEM and status.path == "/usr/bin/blender", "system")


func test_a_system_blender_of_another_series_can_be_fixed_by_installing_beside() -> void:
	var status: RefCounted = _reader({}, [SCRIPT, "/usr/bin/blender"], "Blender 5.0.1").read()
	check(status.state == BlenderStatus.State.WRONG_SERIES and status.offers_download(), "wrong series")


func test_a_wrong_series_set_by_the_environment_is_kept_and_not_fixable() -> void:
	var status: RefCounted = _reader({PolishTools.ENV_BLENDER: "/mine/blender"}, [SCRIPT], "Blender 5.0.1").read()
	check(status.state == BlenderStatus.State.WRONG_SERIES and not status.offers_download(), "kept")
	check(status.source == BlenderStatus.SOURCE_ENV, "source")


func test_an_unreadable_version_is_trusted_to_the_build_script() -> void:
	var status: RefCounted = _reader({PolishTools.ENV_BLENDER: "/launcher"}, [SCRIPT], "").read()
	check(status.state == BlenderStatus.State.READY and status.version == "", "ready, unknown version")


func test_the_version_is_asked_once_per_program() -> void:
	var asked := []
	var reader := _reader({}, [SCRIPT, "/usr/bin/blender"])
	reader.version_probe = func(path: String) -> String:
		asked.append(path)
		return "Blender 5.2.6"
	reader.read()
	reader.read()
	check(asked == ["/usr/bin/blender"], "asked %s" % [asked])


func test_a_running_download_shows_its_progress() -> void:
	var reader := _reader()
	reader.use_installer(reader.tools.installer)
	reader.tools.installer.running = true
	reader.tools.installer.progress.emit("Downloading Blender 5.2.6: 40%", 0.4)
	var status: RefCounted = reader.read()
	check(status.state == BlenderStatus.State.DOWNLOADING and status.message.contains("40%"), "progress line")
	check_near(status.fraction, 0.4, "fraction")


func test_a_failed_download_keeps_its_reason_until_the_next_try() -> void:
	var reader := _reader()
	reader.use_installer(reader.tools.installer)
	reader.tools.installer.finished.emit(false, "offline")
	check(reader.read().detail() == "offline", "reason shown")
	reader.tools.installer.progress.emit("again", 0.0)
	reader.tools.installer.finished.emit(true, "ready")
	check(reader.read().message.is_empty(), "cleared")


func test_changes_are_announced() -> void:
	var reader := _reader()
	reader.use_installer(reader.tools.installer)
	var count := [0]
	reader.changed.connect(func() -> void: count[0] += 1)
	reader.tools.installer.progress.emit("x", 0.1)
	reader.tools.installer.finished.emit(true, "ok")
	check(count[0] == 2, "two changes")


func test_using_an_installer_twice_connects_it_once() -> void:
	var reader := _reader()
	reader.use_installer(reader.tools.installer)
	reader.use_installer(reader.tools.installer)
	var count := [0]
	reader.changed.connect(func() -> void: count[0] += 1)
	reader.tools.installer.progress.emit("x", 0.1)
	check(count[0] == 1, "one connection")


func test_install_and_cancel_go_to_the_installer() -> void:
	var reader := _reader()
	check(reader.install(), "started")
	reader.cancel()
	check(reader.tools.installer.installs == ["/app/blender_plus"] and reader.tools.installer.cancels == 1, "forwarded")


func test_the_real_probe_is_quiet_about_a_missing_program() -> void:
	check(BlenderStatusReader._real_probe("/no/such/blender") == "", "empty")
