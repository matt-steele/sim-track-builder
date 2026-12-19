## Unit tests for ui/user_presets_row.gd.
extends "res://tests/unit_test.gd"

const UserPresetsRow := preload("res://ui/user_presets_row.gd")
const Helpers := preload("res://tests/helpers.gd")


## A row over an in-memory list of names; `log` records what it was asked to do.
func _row(log: Array) -> VBoxContainer:
	# A dictionary, so the callables all share one list.
	var saved := {"names": PackedStringArray(["Banked", "Crown"])}
	var row: VBoxContainer = add(UserPresetsRow.new())
	row.names_fn = func() -> PackedStringArray: return saved["names"]
	row.save_fn = func(n: String) -> String:
		log.append("save " + n)
		if n == "":
			return "give the preset a name"
		saved["names"].append(n)
		return ""
	row.apply_fn = func(n: String) -> String:
		log.append("apply " + n)
		return ""
	row.delete_fn = func(n: String) -> String:
		log.append("delete " + n)
		saved["names"].remove_at(saved["names"].find(n))
		return ""
	row.build()
	return row


func test_lists_the_saved_names_after_a_placeholder() -> void:
	var row := _row([])
	check(row.menu.item_count == 3, "items: %d" % row.menu.item_count)
	check(row.menu.get_item_text(0) == UserPresetsRow.PLACEHOLDER_TEXT, "placeholder first")
	check(row.menu.get_item_text(2) == "Crown", "names follow")
	check(row.delete_button.disabled, "delete enabled with nothing chosen")
	check(row.name_edit.max_length == TrackSession.preset_name_limit(), "name limit from the core")


func test_choosing_applies_and_enables_delete() -> void:
	var log := []
	var row := _row(log)
	var results := []
	row.finished.connect(func(e: String) -> void: results.append(e))
	row.menu.item_selected.emit(2)
	check(log == ["apply Crown"] and results == [""], "apply: %s %s" % [log, results])
	check(row.chosen == "Crown" and not row.delete_button.disabled, "chosen")
	row.menu.item_selected.emit(0)
	check(row.chosen == "" and row.delete_button.disabled, "placeholder clears the choice")
	check(log.size() == 1, "placeholder applied something")


func test_refresh_keeps_the_chosen_preset_while_it_exists() -> void:
	var row := _row([])
	row.menu.item_selected.emit(1)
	row.refresh()
	check(row.menu.selected == 1 and row.chosen == "Banked", "choice lost on refresh")
	row.chosen = "Gone"
	row.refresh()
	check(row.chosen == "" and row.menu.selected == 0, "vanished choice kept")


func test_save_uses_the_trimmed_name_and_clears_the_box() -> void:
	var log := []
	var row := _row(log)
	var results := []
	row.finished.connect(func(e: String) -> void: results.append(e))
	row.name_edit.text = "  Wet kerb "
	row.save_button.pressed.emit()
	check(log == ["save Wet kerb"] and results == [""], "save: %s %s" % [log, results])
	check(row.name_edit.text == "" and row.chosen == "Wet kerb", "box or choice")
	row.refresh()
	check(row.menu.get_item_text(row.menu.selected) == "Wet kerb", "saved name not shown")


func test_a_refused_save_keeps_the_text_and_reports() -> void:
	var row := _row([])
	var results := []
	row.finished.connect(func(e: String) -> void: results.append(e))
	row.name_edit.text = "   "
	row.name_edit.text_submitted.emit("   ")
	check(results == ["give the preset a name"], "reason: %s" % [results])
	check(row.name_edit.text == "   ", "text cleared on failure")


func test_delete_removes_the_chosen_preset_only() -> void:
	var log := []
	var row := _row(log)
	row.delete_chosen()
	check(log.is_empty(), "deleted with nothing chosen")
	row.menu.item_selected.emit(1)
	row.delete_button.pressed.emit()
	check(log == ["apply Banked", "delete Banked"], "log: %s" % [log])
	check(row.chosen == "" and row.menu.item_count == 2, "menu not rebuilt")


func test_the_session_keeps_presets_in_the_file_it_is_given() -> void:
	var folder := Helpers.temp_folder("user-presets")
	var path := folder.path_join("presets.json")
	var s := Helpers.stadium()
	check(s.open_preset_file(path) == "", "fresh file refused")
	var slice := s.add_profile_slice_at(s.edge(TrackSession.EDGE_CENTRE)[20], 1.0)
	check(s.save_user_profile_preset(slice, "Kept") == "", "save refused")
	var again := Helpers.stadium()
	check(again.open_preset_file(path) == "", "reopen refused")
	check(again.user_profile_presets() == PackedStringArray(["Kept"]), "not kept")
	check(TrackSession.preset_name_limit() > 0 and TrackSession.preset_count_limit() > 0, "limits")
	Helpers.remove_folder(folder)
