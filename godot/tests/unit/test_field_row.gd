## Unit tests for ui/field_row.gd.
extends "res://tests/unit_test.gd"

const FieldRow := preload("res://ui/field_row.gd")

const CHOICE := {"name": "direction", "label": "Direction", "type": "choice", "value": "right",
	"options": [{"value": "left", "label": "Left"}, {"value": "right", "label": "Right"}]}
const SLIDER := {"name": "turnDeg", "label": "Degrees", "type": "slider", "value": 90.0,
	"min": 0.0, "max": 270.0, "step": 1.0, "unit": "°", "start_label": "", "end_label": "", "open_ended": false}
const SPECTRUM := {"name": "tightness", "label": "Radius", "type": "slider", "value": 0.5,
	"min": 0.0, "max": 1.0, "step": 0.01, "unit": "", "start_label": "Fast", "end_label": "Hairpin", "open_ended": false}


## A configured row in the tree, and a list that records its `changed` signals.
func _row(field: Dictionary, seen: Array) -> VBoxContainer:
	var row: VBoxContainer = add(FieldRow.new())
	row.configure(field)
	row.changed.connect(func(n: String, v: Variant) -> void: seen.append([n, v]))
	return row


func test_configure_builds_a_choice() -> void:
	var row := _row(CHOICE, [])
	check(row.field_name == "direction" and row.label.text == "Direction", "name or label")
	check(row.options != null and row.slider == null, "controls")
	check(row.options.item_count == 2 and row.options.selected == 1, "items or value")


func test_build_choice_reports_the_save_value() -> void:
	var seen := []
	var row := _row(CHOICE, seen)
	row.options.item_selected.emit(0)
	check(seen == [["direction", "left"]], "got %s" % [seen])


func test_build_slider_sets_limits_and_unit() -> void:
	var row := _row(SLIDER, [])
	check(row.slider.max_value == 270.0 and row.number.suffix == "°", "limits or unit")
	check(row.slider.value == 90.0 and row.number.value == 90.0, "value")
	check(row.get_child_count() == 2, "no end labels expected")
	check(row.number.get_line_edit().expand_to_text_length, "box does not grow with its text")


func test_end_labels_show_for_spectrum_sliders() -> void:
	var row := _row(SPECTRUM, [])
	check(row.get_child_count() == 3, "end labels missing")
	var ends: HBoxContainer = row._end_labels("A", "B")
	check((ends.get_child(0) as Label).text == "A" and (ends.get_child(1) as Label).text == "B", "texts")
	ends.free()


func test_a_slider_with_a_unit_shows_its_range_under_the_end_words() -> void:
	var radius := {"name": "radiusM", "label": "Radius", "type": "slider", "value": 25.0,
		"min": 5.0, "max": 50.0, "step": 0.5, "unit": "m", "start_label": "Hairpin", "end_label": "Fast", "open_ended": false}
	var row := _row(radius, [])
	check(row._end_nodes[0].text == "Hairpin · 5 m" and row._end_nodes[1].text == "Fast · 50 m", row._end_nodes[0].text)
	# A new range (another width) changes the words; a unitless slider keeps them plain.
	radius["max"] = 80.0
	row.update(radius)
	check(row._end_nodes[1].text == "Fast · 80 m", "range change not shown")
	check(_row(SPECTRUM, [])._end_nodes[1].text == "Hairpin", "plain words")
	check(row._end_text("", 3.0) == "", "no words")


func test_log_scale_fields_move_their_slider_by_ratio() -> void:
	var length := SLIDER.duplicate()
	length["log_scale"] = true
	check(_row(length, []).slider.exp_edit, "not exponential")
	check(not _row(SLIDER, []).slider.exp_edit, "plain slider exponential")


func test_on_number_keeps_slider_and_box_together() -> void:
	var seen := []
	var row := _row(SLIDER, seen)
	row.number.value = 45.0
	check(row.slider.value == 45.0, "slider not synced")
	row.slider.value = 30.0
	check(row.number.value == 30.0, "box not synced")
	check(seen == [["turnDeg", 45.0], ["turnDeg", 30.0]], "got %s" % [seen])


func test_update_changes_values_without_signals() -> void:
	var seen := []
	var row := _row(SLIDER, seen)
	var moved := SLIDER.duplicate()
	moved["value"] = 10.0
	moved["max"] = 100.0
	row.update(moved)
	check(row.slider.value == 10.0 and row.number.max_value == 100.0, "not updated")
	var choice := _row(CHOICE, seen)
	var left := CHOICE.duplicate()
	left["value"] = "left"
	choice.update(left)
	check(choice.options.selected == 0, "choice not updated")
	check(seen.is_empty(), "update emitted %s" % [seen])


func test_open_ended_fields_take_typed_values_past_the_slider() -> void:
	var length := SLIDER.duplicate()
	length["open_ended"] = true
	var seen := []
	var row := _row(length, seen)
	row.number.value = 500.0
	check(row.number.value == 500.0 and row.slider.value == 270.0, "typed value clamped")
	check(seen == [["turnDeg", 500.0]], "got %s" % [seen])
	check(not _row(SLIDER, []).number.allow_greater, "closed slider allows more")


func test_lengths_show_in_feet_in_imperial_and_report_metres() -> void:
	var units: GDScript = FieldRow.Units
	units.current = units.System.IMPERIAL
	var length := {"name": "lengthM", "label": "Length", "type": "slider", "value": 10.0,
		"min": 0.0, "max": 100.0, "step": 0.5, "unit": "m", "start_label": "", "end_label": "", "open_ended": true}
	var seen := []
	var row := _row(length, seen)
	check(row.number.suffix == "ft", "suffix")
	check_near(row.number.value, 32.8, "feet shown", 0.5)
	check_near(row.slider.max_value, 328.08, "range in feet", 0.01)
	row.number.value = 50.0
	check_near(seen[0][1], 15.24, "metres reported", 1e-3)
	units.current = units.System.METRIC


func test_a_units_switch_reports_no_change() -> void:
	var units: GDScript = FieldRow.Units
	var length := {"name": "lengthM", "label": "Length", "type": "slider", "value": 90.0,
		"min": 0.0, "max": 100.0, "step": 0.5, "unit": "m", "start_label": "", "end_label": "", "open_ended": false}
	var seen := []
	units.current = units.System.IMPERIAL
	var row := _row(length, seen)
	units.current = units.System.METRIC
	row.update(length)
	check(seen.is_empty(), "reported %s" % [seen])
	check_near(row.number.value, 90.0, "metric value")
