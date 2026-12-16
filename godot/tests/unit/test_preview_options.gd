## Unit tests for ui/preview3d/preview_options.gd.
extends "res://tests/unit_test.gd"

const PreviewOptions := preload("res://ui/preview3d/preview_options.gd")
const Relief := preload("res://ui/preview3d/relief.gd")


func test_row_lists_every_exaggeration_and_starts_with_relief_on() -> void:
	var row: HBoxContainer = add(PreviewOptions.new())
	check(row.exaggeration_box.item_count == Relief.EXAGGERATIONS.size(), "one item per choice")
	check(row.relief_box.button_pressed == Relief.DEFAULT_RELIEF, "default relief")


func test_choices_are_reported() -> void:
	var row: HBoxContainer = add(PreviewOptions.new())
	var seen := []
	row.relief_changed.connect(func(on: bool) -> void: seen.append(on))
	row.exaggeration_changed.connect(func(f: float) -> void: seen.append(f))
	row.relief_box.toggled.emit(false)
	row.exaggeration_box.item_selected.emit(3)
	check(seen == [false, Relief.EXAGGERATIONS[3]], "reported %s" % [seen])


func test_drive_button_asks_to_drive() -> void:
	var row: HBoxContainer = add(PreviewOptions.new())
	var seen := [0]
	row.drive_requested.connect(func() -> void: seen[0] += 1)
	row.drive_button.pressed.emit()
	check(seen[0] == 1, "requested once")


func test_sky_button_reports_its_state() -> void:
	var row: HBoxContainer = add(PreviewOptions.new())
	var seen := []
	row.sky_toggled.connect(func(on: bool) -> void: seen.append(on))
	row.sky_button.toggled.emit(true)
	row.sky_button.toggled.emit(false)
	check(seen == [true, false], "reported %s" % [seen])
