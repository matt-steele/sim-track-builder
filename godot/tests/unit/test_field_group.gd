## Unit tests for ui/field_group.gd.
extends "res://tests/unit_test.gd"

const FieldGroup := preload("res://ui/field_group.gd")


## A slider field named `name` showing `value`.
static func _slider(name: String, value: float) -> Dictionary:
	return {
		"name": name, "label": name, "type": "slider", "value": value, "min": 0.0, "max": 100.0,
		"step": 1.0, "unit": " m", "start_label": "", "end_label": "", "open_ended": false,
	}


func test_show_fields_builds_then_updates_in_place() -> void:
	var group: VBoxContainer = add(FieldGroup.new())
	group.show_fields([_slider("a", 1.0), _slider("b", 2.0)], "x")
	check(group.get_child_count() == 2 and group.rows.has("a") and group.rows.has("b"), "rows")
	var row_a: Node = group.rows["a"]
	group.show_fields([_slider("a", 5.0), _slider("b", 2.0)], "x")
	check(group.rows["a"] == row_a and group.rows["a"].number.value == 5.0, "rebuilt or not updated")
	group.show_fields([_slider("a", 5.0), _slider("b", 2.0)], "y")
	check(group.rows["a"] != row_a and group.get_child_count() == 2, "same names on a new key kept the rows")


func test_clear_removes_rows_at_once() -> void:
	var group: VBoxContainer = add(FieldGroup.new())
	group.show_fields([_slider("a", 1.0)])
	group.clear()
	check(group.get_child_count() == 0 and group.rows.is_empty(), "rows left")
	group.show_fields([_slider("a", 1.0)])
	check(group.get_child_count() == 1, "not rebuilt after clear")


func test_row_changes_are_passed_on() -> void:
	var group: VBoxContainer = add(FieldGroup.new())
	group.show_fields([_slider("a", 1.0)])
	var changes: Array = []
	group.changed.connect(func(n: String, v: Variant) -> void: changes.append([n, v]))
	group.rows["a"].number.value = 7.0
	check(changes == [["a", 7.0]], "change not passed on: %s" % [changes])
