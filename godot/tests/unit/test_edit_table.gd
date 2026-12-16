## Unit tests for ui/edit_table.gd.
extends "res://tests/unit_test.gd"

const EditTable := preload("res://ui/edit_table.gd")


## A table with two columns and the given rows.
func _table(rows: Array) -> VBoxContainer:
	var table: VBoxContainer = add(EditTable.new())
	table.column_titles = PackedStringArray(["A", "B"])
	table.set_range(0.0, 500.0)
	table.show_rows(rows)
	return table


## A row dictionary.
func _row(id: String, a: float, b: float, selected := false) -> Dictionary:
	return {"id": id, "label": id.to_upper(), "values": [a, b], "selected": selected}


func test_a_row_and_two_boxes_are_built_per_row() -> void:
	var table := _table([_row("x", 1.0, 2.0, true), _row("y", 3.0, 4.0)])
	check(table.row_button("x").text == "X" and table.row_button("x").button_pressed, "selected row")
	check(not table.row_button("y").button_pressed, "unselected row")
	check(table.row_spins("y").size() == 2, "boxes")
	check_near(table.row_spins("y")[1].metric_value(), 4.0, "value", 0.01)
	check(table.row_button("zz") == null and table.row_spins("zz").is_empty(), "unknown row")


func test_set_range_changes_the_boxes_limits() -> void:
	var table := _table([_row("x", 1.0, 2.0)])
	table.set_range(0.0, 900.0)
	table.show_rows([_row("x", 1.0, 2.0)])
	check_near(table.row_spins("x")[0].max_value, 900.0, "range", 0.01)


func test_edits_and_presses_are_reported_and_updates_do_not_rebuild() -> void:
	var table := _table([_row("x", 1.0, 2.0)])
	var seen := []
	table.cell_edited.connect(func(id: String, column: int, value: float) -> void: seen.append([id, column, value]))
	table.row_selected.connect(func(id: String) -> void: seen.append(id))
	var spin: SpinBox = table.row_spins("x")[1]
	spin.value = 9.0
	table.row_button("x").pressed.emit()
	check(seen == [["x", 1, 9.0], "x"], "events: " + str(seen))
	table.show_rows([_row("x", 5.0, 6.0)])
	check(table.row_spins("x")[1] == spin and absf(spin.value - 6.0) < 0.01, "row rebuilt or not updated")
	table.show_rows([_row("x", 5.0, 6.0), _row("y", 1.0, 1.0)])
	check(table.row_button("y") != null, "new row missing")
