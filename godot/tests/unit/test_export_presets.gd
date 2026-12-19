## Unit tests for ui/shell/export_presets.gd.
extends "res://tests/unit_test.gd"

const ExportPresets := preload("res://ui/shell/export_presets.gd")
const PolishRequest := preload("res://ui/shell/polish_request.gd")


func test_find_returns_a_preset_by_id_and_nothing_for_an_unknown_one() -> void:
	check(ExportPresets.find(ExportPresets.AC_POLISHED)["formats"] == [PolishRequest.FORMAT_KN5], "ac polished")
	check(ExportPresets.find("nonsense").is_empty(), "unknown")


func test_label_of_names_presets_and_custom() -> void:
	check(ExportPresets.label_of(ExportPresets.QUICK_AC) == "Quick AC", "quick")
	check(ExportPresets.label_of(ExportPresets.CUSTOM) == ExportPresets.CUSTOM_LABEL, "custom")


func test_quick_presets_run_a_module_and_need_no_blender() -> void:
	check(ExportPresets.is_quick(ExportPresets.QUICK_AC) and not ExportPresets.needs_blender(ExportPresets.QUICK_AC), "quick ac")
	check(ExportPresets.is_quick(ExportPresets.BLENDER_PACKET), "packet")
	check(not ExportPresets.is_quick(ExportPresets.EVERYTHING) and ExportPresets.needs_blender(ExportPresets.EVERYTHING), "everything")
	check(not ExportPresets.is_quick(ExportPresets.CUSTOM), "custom")


func test_every_preset_with_formats_is_found_again_from_them() -> void:
	for preset: Dictionary in ExportPresets.PRESETS:
		if not preset["formats"].is_empty():
			check(ExportPresets.id_for_formats(preset["formats"]) == preset["id"], "round trip " + preset["id"])
	check(ExportPresets.id_for_formats([]) == ExportPresets.CUSTOM, "nothing ticked")
	check(ExportPresets.id_for_formats([PolishRequest.FORMAT_STBG, PolishRequest.FORMAT_KN5]) == ExportPresets.EVERYTHING, "order")


func test_id_from_index_follows_the_table_and_ends_in_custom() -> void:
	check(ExportPresets.id_from_index(0) == ExportPresets.QUICK_AC, "first")
	check(ExportPresets.id_from_index(ExportPresets.PRESETS.size()) == ExportPresets.CUSTOM, "past the end")
	check(ExportPresets.id_from_index(-1) == ExportPresets.CUSTOM, "negative")


func test_formats_survive_the_preferences_text() -> void:
	var text := ExportPresets.formats_to_text(["kn5", "stbg"])
	check(ExportPresets.formats_from_text(text) == ["kn5", "stbg"], text)
	check(ExportPresets.formats_from_text("kn5,bogus,,") == ["kn5"], "unknown dropped")
	check(ExportPresets.formats_from_text("").is_empty(), "empty")
