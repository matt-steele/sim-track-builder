## Unit tests for ui/preview3d/structure_tool.gd.
extends "res://tests/unit_test.gd"

const StructureTool := preload("res://ui/preview3d/structure_tool.gd")

## What the tool reported: picked ids, moves as [id, at], and tapped positions.
var _picked: Array = []
var _moved: Array = []
var _tapped: Array = []


## A tool with editing on, recording what it reports.
func _tool() -> RefCounted:
	_picked.clear()
	_moved.clear()
	_tapped.clear()
	var tool: RefCounted = StructureTool.new()
	tool.editing = true
	tool.picked.connect(func(id: String) -> void: _picked.append(id))
	tool.moved.connect(func(id: String, at: Vector2) -> void: _moved.append([id, at]))
	tool.tapped.connect(func(at: Vector2) -> void: _tapped.append(at))
	return tool


## One 10 m structure centred at (20, 0), 6 m tall, on flat ground at height 0.
func _structures() -> Array:
	var corners := PackedVector2Array([Vector2(15, -5), Vector2(25, -5), Vector2(25, 5), Vector2(15, 5)])
	return [{"id": "s1", "at": Vector2(20, 0), "heightM": 6.0, "corners": corners}]


## The flat test ground's height.
func _height(_x: float, _z: float) -> float:
	return 0.0


## A ground hit at map position `at`, or a miss.
func _ground(at: Vector2, hit := true) -> Dictionary:
	return {"hit": hit, "at": Vector3(at.x, 0, at.y)}


func test_press_grabs_the_structure_under_the_ray_and_reports_it() -> void:
	var tool := _tool()
	var grabbed: bool = tool.press(_structures(), _height, _ground(Vector2(22, 3)), Vector3(22, 30, 3), Vector3.DOWN)
	check(grabbed and tool.dragging() and _picked == ["s1"], "not grabbed")


func test_press_on_bare_ground_or_with_editing_off_grabs_nothing() -> void:
	var tool := _tool()
	check(not tool.press(_structures(), _height, _ground(Vector2(60, 0)), Vector3(60, 30, 0), Vector3.DOWN), "grabbed bare ground")
	check(not tool.dragging() and _picked.is_empty(), "state changed")
	tool.editing = false
	check(not tool.press(_structures(), _height, _ground(Vector2(22, 3)), Vector3(22, 30, 3), Vector3.DOWN), "grabbed with editing off")


func test_drag_keeps_the_grab_offset_and_release_ends_it() -> void:
	var tool := _tool()
	tool.press(_structures(), _height, _ground(Vector2(22, 3)), Vector3(22, 30, 3), Vector3.DOWN)
	check(tool.drag(_ground(Vector2(52, 3))), "drag not used")
	check(_moved == [["s1", Vector2(50, 0)]], "moved to the wrong place")
	tool.release()
	check(not tool.dragging() and not tool.drag(_ground(Vector2(0, 0))), "drag outlived the release")


func test_drag_over_the_sky_does_nothing() -> void:
	var tool := _tool()
	tool.press(_structures(), _height, _ground(Vector2(22, 3)), Vector3(22, 30, 3), Vector3.DOWN)
	check(not tool.drag(_ground(Vector2.ZERO, false)) and _moved.is_empty(), "moved over the sky")


func test_press_with_no_ground_hit_grabs_without_an_offset() -> void:
	var tool := _tool()
	tool.press(_structures(), _height, _ground(Vector2.ZERO, false), Vector3(22, 30, 3), Vector3.DOWN)
	tool.drag(_ground(Vector2(52, 3)))
	check(_moved == [["s1", Vector2(52, 3)]], "offset applied without a hit")


func test_click_adds_only_while_adding_on_the_ground() -> void:
	var tool := _tool()
	check(not tool.click(_ground(Vector2(5, 6))) and _tapped.is_empty(), "added without adding")
	tool.adding = true
	check(not tool.click(_ground(Vector2.ZERO, false)), "added in the sky")
	check(tool.click(_ground(Vector2(5, 6))) and _tapped == [Vector2(5, 6)], "not added")
	tool.editing = false
	check(not tool.click(_ground(Vector2(5, 6))), "added with editing off")
