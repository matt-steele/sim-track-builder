## Unit tests for main.gd.
extends "res://tests/unit_test.gd"

const MainScene := preload("res://main.tscn")


func _main() -> Control:
	return add(MainScene.instantiate())


func test_ready_shows_the_starting_oval() -> void:
	var main := _main()
	check(main.boxes.size() == 3, "expected 3 setting boxes")
	check(main.lap.text.begins_with("Lap length"), "lap not shown: " + main.lap.text)


func test_add_number_builds_a_box_from_a_setting() -> void:
	var main := _main()
	var parent := VBoxContainer.new()
	main.add_child(parent)
	var box: SpinBox = main._add_number(parent, {"label": "Thing", "value": 5.0, "min": 1.0, "max": 10.0})
	check(box.get_parent() == parent, "box not added")
	check(box.min_value == 1.0 and box.max_value == 10.0 and box.value == 5.0, "range or value wrong")
	check((parent.get_child(0) as Label).text == "Thing", "label wrong")


func test_build_ui_uses_the_core_settings() -> void:
	var main := _main()
	var settings: Array = main.session.settings()
	for i in settings.size():
		check(main.boxes[i].value == settings[i]["value"], "box %d value" % i)
		check(main.boxes[i].max_value == settings[i]["max"], "box %d max" % i)
	check(main.turn.selected == (0 if main.session.turns_left() else 1), "turn direction")
	check(main.view.is_inside_tree(), "preview missing")


func test_add_export_controls_fills_defaults() -> void:
	var main := _main()
	check(main.track_id.text == main.DEFAULT_ID, "id default")
	check(main.out_dir.text != "", "folder default")
	check(main.dialog.is_inside_tree(), "folder dialog missing")


func test_default_folder_is_never_empty() -> void:
	var main := _main()
	check(main._default_folder() != "", "empty folder")


func test_refresh_updates_the_lap_and_reports_errors() -> void:
	var main := _main()
	main.boxes[0].value = 1000.0
	var expected: float = main.session.lap_length()
	check(main.lap.text == "Lap length: %.0f m" % expected, "lap text: " + main.lap.text)
	check_near(expected, 2.0 * 1000.0 + TAU * main.boxes[1].value, "lap length")
	# A value the core refuses keeps the last good track and says so.
	main.boxes[1].min_value = -10.0
	main.boxes[1].value = -1.0
	check(main.status.text.contains("last valid"), "error not shown: " + main.status.text)
	check_near(main.session.lap_length(), expected, "track changed after a bad value")


func test_export_track_reports_success_and_failure() -> void:
	var main := _main()
	main.out_dir.text = ""
	check(not main.export_track(), "export without a folder succeeded")
	check(main.status.text.begins_with("Export failed"), "failure not shown")
	main.out_dir.text = ProjectSettings.globalize_path("user://unit-export")
	main.track_id.text = "unit_track"
	check(main.export_track(), "export failed: " + main.status.text)
	check(main.status.text.begins_with("Exported to"), "success not shown")
