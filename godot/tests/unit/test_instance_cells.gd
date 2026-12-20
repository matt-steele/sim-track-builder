## Unit tests for addons/stbg_runtime/loader/instance_cells.gd.
extends "res://tests/unit_test.gd"

const Cells := preload("res://addons/stbg_runtime/loader/instance_cells.gd")


## A transform with origin (x, 0, z).
func _at(x: float, z: float) -> PackedFloat32Array:
	return PackedFloat32Array([1, 0, 0, x, 0, 1, 0, 0, 0, 0, 1, z])


func test_cell_of_floors_to_the_cell_grid() -> void:
	check(Cells.cell_of(10.0, 70.0, 64.0) == Vector2i(0, 1), "positive")
	check(Cells.cell_of(-1.0, -64.0, 64.0) == Vector2i(-1, -1), "negative floors down")


func test_split_groups_instances_by_cell_in_a_repeatable_order() -> void:
	var all := _at(100.0, 5.0)
	all.append_array(_at(3.0, 4.0))
	all.append_array(_at(5.0, 6.0))
	var cells := Cells.split(all, 3, 64.0)
	check(cells.size() == 2, "two cells")
	check(cells[0]["cell"] == Vector2i(0, 0) and cells[0]["count"] == 2, "first cell holds two")
	check(cells[1]["cell"] == Vector2i(1, 0) and cells[1]["count"] == 1, "second cell holds one")
	check(cells[0]["transforms"].size() == 24, "floats kept")


func test_a_zero_cell_size_keeps_one_cell() -> void:
	var all := _at(100.0, 5.0)
	all.append_array(_at(-300.0, 9.0))
	var cells := Cells.split(all, 2, 0.0)
	check(cells.size() == 1 and cells[0]["count"] == 2, "one cell")
