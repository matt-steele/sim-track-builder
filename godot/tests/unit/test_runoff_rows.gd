## Unit tests for ui/runoff_rows.gd.
extends "res://tests/unit_test.gd"

const Rows := preload("res://ui/runoff_rows.gd")


## An area view with only the fields the rows read.
func _view(id: String, corner: int, along: float) -> Dictionary:
	return {"id": id, "corner": corner, "along_m": along}


func test_by_layer_lists_the_top_of_the_stack_first_with_no_headings() -> void:
	var rows := Rows.rows([_view("a1", 2, 5.0), _view("a2", 1, 9.0)], Rows.Order.BY_LAYER)
	check(rows.size() == 2 and rows[0]["id"] == "a2" and rows[1]["id"] == "a1", "stack order: %s" % [rows])
	check(rows[0]["heading"] == "", "no heading")


func test_by_corner_groups_along_the_lap_with_a_heading_each() -> void:
	var views := [_view("a1", 3, 300.0), _view("a2", 1, 100.0), _view("a3", 3, 250.0), _view("a4", 0, 10.0)]
	var rows := Rows.rows(views, Rows.Order.BY_CORNER)
	var shape := rows.map(func(r: Dictionary) -> String: return r["heading"] if r["id"] == "" else r["id"])
	check(shape == ["Turn 1", "a2", "Turn 3", "a3", "a1", "Along the track", "a4"], "got %s" % [shape])


func test_heading_text_names_the_corner_or_the_track() -> void:
	check(Rows.heading_text(7) == "Turn 7", "numbered")
	check(Rows.heading_text(0) == Rows.NO_CORNER_HEADING, "none")


func test_corner_key_puts_no_corner_last() -> void:
	check(Rows._corner_key(_view("a", 2, 0.0)) == 2, "numbered")
	check(Rows._corner_key(_view("a", 0, 0.0)) > 1000, "none sorts last")
