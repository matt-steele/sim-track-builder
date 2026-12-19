## Unit tests for ui/shell/blender_extractor.gd, with a recording command runner.
extends "res://tests/unit_test.gd"

const BlenderExtractor := preload("res://ui/shell/blender_extractor.gd")
const WORK := "user://blender_extractor_test"


func test_an_archive_is_one_tar_step() -> void:
	var steps := BlenderExtractor.commands_for("archive", "/a.zip", "/d", "/m")
	check(steps.size() == 1 and steps[0][0] == "tar", "tar")
	check(steps[0][1] == PackedStringArray(["-xf", "/a.zip", "-C", "/d"]), "arguments")
	check(BlenderExtractor.cleanup_for("archive", "/m").is_empty(), "nothing to release")


func test_a_disk_image_is_mounted_then_copied_then_released() -> void:
	var steps := BlenderExtractor.commands_for("dmg", "/b.dmg", "/d", "/m")
	check(steps[0][0] == "hdiutil" and steps[0][1].has("/m") and steps[0][1].has("/b.dmg"), "attach")
	check(steps[1][0] == "ditto" and steps[1][1][1] == "/d/Blender.app", "copy")
	check(BlenderExtractor.cleanup_for("dmg", "/m")[0][1][0] == "detach", "detach")


func test_extract_runs_the_steps_and_reports_success() -> void:
	var extractor: RefCounted = BlenderExtractor.new()
	var ran: Array = []
	extractor.run_command = func(program: String, _args: PackedStringArray) -> int:
		ran.append(program)
		return 0
	var dest := ProjectSettings.globalize_path(WORK).path_join("out")
	check(extractor.extract("dmg", "/b.dmg", dest).is_empty(), "ok")
	check(ran == ["hdiutil", "ditto", "hdiutil"], "ran %s" % [ran])
	check(DirAccess.dir_exists_absolute(dest), "destination made")
	DirAccess.remove_absolute(dest)
	DirAccess.remove_absolute(dest.get_base_dir())


func test_extract_stops_at_a_failing_step_but_still_releases() -> void:
	var extractor: RefCounted = BlenderExtractor.new()
	var ran: Array = []
	extractor.run_command = func(program: String, _args: PackedStringArray) -> int:
		ran.append(program)
		return 1 if program == "hdiutil" and ran.size() == 1 else 0
	var dest := ProjectSettings.globalize_path(WORK).path_join("out")
	var error: String = extractor.extract("dmg", "/b.dmg", dest)
	check(error == BlenderExtractor.FAILED_TEXT % ["hdiutil", 1], "error %s" % error)
	check(ran == ["hdiutil", "hdiutil"], "no copy, but detach: %s" % [ran])
	DirAccess.remove_absolute(dest)
	DirAccess.remove_absolute(dest.get_base_dir())
