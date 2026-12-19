## Unit tests for ui/shell/blender_installer.gd, with a fake computer, downloader and unpacker.
extends "res://tests/unit_test.gd"

const BlenderInstaller := preload("res://ui/shell/blender_installer.gd")
const BlenderPins := preload("res://ui/shell/blender_pins.gd")
const WORK := "user://blender_installer_test"
## What the stub downloader writes as the archive.
const ARCHIVE_BYTES := "archive-bytes"


## Stands in for the downloader: writes `content` as the archive when started.
class StubDownloader:
	extends RefCounted
	signal finished(ok: bool, error: String)
	var started: Array = []
	var running := false
	var share := 0.5
	var cancelled := 0
	var accept := true
	var content := ARCHIVE_BYTES
	var tried: Array = []

	func start(url: String, path: String) -> bool:
		started = [url, path]
		tried.append(url)
		if not accept:
			finished.emit(false, "refused")
			return false
		var file := FileAccess.open(path, FileAccess.WRITE)
		file.store_string(content)
		file.close()
		running = accept
		return accept

	func is_running() -> bool:
		return running

	func fraction() -> float:
		return share

	func cancel() -> void:
		cancelled += 1
		running = false


## Stands in for the unpacker: makes the program file unless told to fail.
class StubExtractor:
	extends RefCounted
	var error := ""
	var make_binary := true
	var binary := ""

	func extract(_kind: String, _archive: String, dest: String) -> String:
		if make_binary:
			DirAccess.make_dir_recursive_absolute(dest.path_join(binary).get_base_dir())
			FileAccess.open(dest.path_join(binary), FileAccess.WRITE).store_string("x")
		return error


var _root := ""


## An installer over stubs in a fresh folder, with a pins file for Linux.
func _installer() -> RefCounted:
	_root = ProjectSettings.globalize_path(WORK)
	_remove(_root)
	var plus := _root.path_join("plus")
	DirAccess.make_dir_recursive_absolute(plus.path_join("scripts/blender"))
	var pins := FileAccess.open(plus.path_join(BlenderPins.PINS_FILE), FileAccess.WRITE)
	pins.store_string("BLENDER_SERIES=5.2\nBLENDER_VERSION=5.2.6\nBLENDER_BASE_URL=https://example.test\n")
	pins.store_string("BLENDER_MIRROR_URLS=\"https://mirror-a.test/r https://mirror-b.test/r\"\n")
	pins.store_string("BLENDER_LINUX_SHA256=%s\n" % ARCHIVE_BYTES.sha256_text())
	pins.close()
	var installer: RefCounted = BlenderInstaller.new()
	installer.data_dir = func() -> String: return _root.path_join("data")
	installer.os_name = func() -> String: return "Linux"
	installer.arch_name = func() -> String: return "x86_64"
	installer.downloader = StubDownloader.new()
	installer.downloader.finished.connect(installer._on_download_finished)
	installer.extractor = StubExtractor.new()
	installer.extractor.binary = "blender-5.2.6-linux-x64/blender"
	installer.use_thread = false
	return installer


func _remove(path: String) -> void:
	if DirAccess.dir_exists_absolute(path):
		for sub in DirAccess.get_directories_at(path):
			_remove(path.path_join(sub))
		for file in DirAccess.get_files_at(path):
			DirAccess.remove_absolute(path.path_join(file))
		DirAccess.remove_absolute(path)


func _plus() -> String:
	return _root.path_join("plus")


func _watch(installer: RefCounted) -> Dictionary:
	var seen := {"progress": [], "finished": []}
	installer.progress.connect(func(text: String, fraction: float) -> void: seen["progress"].append([text, fraction]))
	installer.finished.connect(func(ok: bool, message: String) -> void: seen["finished"].append([ok, message]))
	return seen


func test_the_asset_comes_from_the_pins_file() -> void:
	var installer := _installer()
	check(installer.asset(_plus())["version"] == "5.2.6", "version")
	check(installer.asset("").has("error"), "no folder")
	check(installer.unavailable_reason(_plus()).is_empty(), "installable")
	installer.os_name = func() -> String: return "Plan9"
	check(not installer.unavailable_reason(_plus()).is_empty(), "unsupported")
	_remove(_root)


func test_the_install_folder_is_per_user_and_per_version() -> void:
	var installer := _installer()
	var folder: String = installer.install_folder("5.2.6")
	check(folder == _root.path_join("data/SimTrackBuilder/blender/5.2.6"), folder)
	check(installer.installed_binary(_plus()).is_empty(), "nothing installed yet")
	_remove(_root)


func test_a_good_download_is_checked_unpacked_and_moved_into_place() -> void:
	var installer := _installer()
	var seen := _watch(installer)
	check(installer.install(_plus()), "started")
	check(installer.downloader.started[0] == "https://example.test/Blender5.2/blender-5.2.6-linux-x64.tar.xz", "url")
	installer.downloader.finished.emit(true, "")
	check(seen["finished"] == [[true, BlenderInstaller.READY_TEXT % "5.2.6"]], "finished %s" % [seen["finished"]])
	check(not installer.installed_binary(_plus()).is_empty(), "installed")
	check(not FileAccess.file_exists(installer._archive), "archive deleted")
	check(not DirAccess.dir_exists_absolute(installer._partial), "partial folder gone")
	check(not installer.is_running(), "idle")
	_remove(_root)


func test_an_installed_blender_is_reused_without_a_download() -> void:
	var installer := _installer()
	installer.install(_plus())
	installer.downloader.finished.emit(true, "")
	installer.downloader.started = []
	var seen := _watch(installer)
	check(installer.install(_plus()), "ok")
	check(installer.downloader.started.is_empty(), "no second download")
	check(seen["finished"][0][0], "reported ready")
	_remove(_root)


func test_a_wrong_checksum_is_refused_and_the_download_deleted() -> void:
	var installer := _installer()
	var seen := _watch(installer)
	installer.install(_plus())
	# The stub wrote the good bytes at start, so tamper with the file itself.
	var file := FileAccess.open(installer._archive, FileAccess.WRITE)
	file.store_string("tampered")
	file.close()
	installer._on_download_finished(true, "")
	check(seen["finished"].back() == [false, BlenderInstaller.CHECKSUM_TEXT], "checksum failure")
	check(not FileAccess.file_exists(installer._archive), "deleted")
	check(installer.installed_binary(_plus()).is_empty(), "not installed")
	_remove(_root)


func test_an_offline_download_reports_its_reason() -> void:
	var installer := _installer()
	var seen := _watch(installer)
	installer.install(_plus())
	for _i in 3:
		installer.downloader.finished.emit(false, "offline")
	check(seen["finished"] == [[false, "offline"]], "reason passed on")
	_remove(_root)


func test_a_failed_unpack_leaves_nothing_behind() -> void:
	var installer := _installer()
	installer.extractor.error = "tar failed"
	var seen := _watch(installer)
	installer.install(_plus())
	installer.downloader.finished.emit(true, "")
	check(seen["finished"] == [[false, "tar failed"]], "error")
	check(not DirAccess.dir_exists_absolute(installer._partial), "no partial folder")
	_remove(_root)


func test_an_unpack_without_the_program_is_an_error() -> void:
	var installer := _installer()
	installer.extractor.make_binary = false
	var seen := _watch(installer)
	installer.install(_plus())
	installer.downloader.finished.emit(true, "")
	check(not seen["finished"][0][0], "failed")
	_remove(_root)


func test_cancel_stops_the_download_and_deletes_it() -> void:
	var installer := _installer()
	var seen := _watch(installer)
	installer.cancel()
	check(seen["finished"].is_empty(), "idle cancel does nothing")
	installer.install(_plus())
	installer.cancel()
	check(installer.downloader.cancelled == 1, "download stopped")
	check(seen["finished"] == [[false, BlenderInstaller.CANCELLED_TEXT]], "cancelled")
	check(not FileAccess.file_exists(installer._archive), "archive deleted")
	_remove(_root)


func test_download_progress_is_scaled_to_its_share() -> void:
	var installer := _installer()
	var seen := _watch(installer)
	installer.install(_plus())
	installer.poll_download()
	check_near(seen["progress"].back()[1], 0.5 * BlenderInstaller.DOWNLOAD_SHARE, "scaled")
	check(seen["progress"].back()[0] == BlenderInstaller.DOWNLOAD_TEXT % ["5.2.6", 50], "text")
	installer.cancel()
	_remove(_root)


func test_a_refused_start_or_missing_pins_ends_at_once() -> void:
	var installer := _installer()
	var seen := _watch(installer)
	check(not installer.install(_root.path_join("nowhere")), "no pins")
	check(seen["finished"][0][1] == BlenderInstaller.NO_PINS_TEXT, "message")
	installer.downloader.accept = false
	check(not installer.install(_plus()), "downloader refused")
	_remove(_root)


func test_a_threaded_unpack_finishes_when_the_thread_does() -> void:
	var installer := _installer()
	installer.use_thread = true
	var seen := _watch(installer)
	installer.install(_plus())
	installer.downloader.finished.emit(true, "")
	var waits := 0
	while seen["finished"].is_empty() and waits < 200:
		OS.delay_msec(10)
		installer.poll_unpack()
		waits += 1
	check(seen["finished"].size() == 1 and seen["finished"][0][0], "finished %s" % [seen["finished"]])
	_remove(_root)


func test_cancel_during_a_threaded_unpack_waits_for_the_thread() -> void:
	var installer := _installer()
	installer.use_thread = true
	var seen := _watch(installer)
	installer.install(_plus())
	installer.downloader.finished.emit(true, "")
	installer.cancel()
	var waits := 0
	while seen["finished"].is_empty() and waits < 200:
		OS.delay_msec(10)
		installer.poll_unpack()
		waits += 1
	check(seen["finished"] == [[false, BlenderInstaller.CANCELLED_TEXT]], "cancelled %s" % [seen["finished"]])
	check(installer.installed_binary(_plus()).is_empty(), "not installed")
	_remove(_root)


func test_a_stale_install_folder_without_the_program_is_replaced() -> void:
	var installer := _installer()
	var stale: String = installer.install_folder("5.2.6")
	DirAccess.make_dir_recursive_absolute(stale.path_join("junk"))
	var seen := _watch(installer)
	installer.install(_plus())
	installer.downloader.finished.emit(true, "")
	check(seen["finished"] == [[true, BlenderInstaller.READY_TEXT % "5.2.6"]], "finished %s" % [seen["finished"]])
	check(not installer.installed_binary(_plus()).is_empty(), "installed over the stale folder")
	_remove(_root)


func test_a_failed_move_is_an_error_not_ready() -> void:
	var installer := _installer()
	var seen := _watch(installer)
	installer.install(_plus())
	installer.move_folder = func(_from: String, _to: String) -> int: return ERR_FILE_CANT_WRITE
	installer.downloader.finished.emit(true, "")
	check(not seen["finished"][0][0], "failed %s" % [seen["finished"]])
	_remove(_root)


func test_a_refused_download_falls_back_to_the_next_mirror() -> void:
	var installer := _installer()
	var seen := _watch(installer)
	installer.install(_plus())
	installer.downloader.finished.emit(false, "HTTP 403")
	check(installer.downloader.tried.size() == 2, "second address tried %s" % [installer.downloader.tried])
	check(installer.downloader.tried[1] == "https://mirror-a.test/r/Blender5.2/blender-5.2.6-linux-x64.tar.xz", "mirror url")
	installer.downloader.finished.emit(true, "")
	check(seen["finished"] == [[true, BlenderInstaller.READY_TEXT % "5.2.6"]], "mirror result used")
	_remove(_root)


func test_when_every_address_fails_the_first_error_is_reported() -> void:
	var installer := _installer()
	var seen := _watch(installer)
	installer.install(_plus())
	installer.downloader.finished.emit(false, "HTTP 403")
	installer.downloader.finished.emit(false, "HTTP 500")
	installer.downloader.finished.emit(false, "HTTP 502")
	check(installer.downloader.tried.size() == 3, "all three tried")
	check(seen["finished"] == [[false, "HTTP 403"]], "first error %s" % [seen["finished"]])
	_remove(_root)
