## Unit tests for ui/kerb_profile_editor.gd.
extends "res://tests/unit_test.gd"

const ProfileEditor := preload("res://ui/kerb_profile_editor.gd")


## An editor 208 by 108 pixels (an inner 192 by 92 box) holding the given points.
func _editor(points: Array) -> Control:
	var editor: Control = add(ProfileEditor.new())
	editor.size = Vector2(208.0, 108.0)
	editor.show_points(PackedVector2Array(points))
	return editor


func test_pixels_and_points_convert_both_ways_and_hold_to_the_box() -> void:
	var editor := _editor([])
	var pixel: Vector2 = editor.to_pixel(Vector2(0.5, 0.5))
	check(editor.from_pixel(pixel).is_equal_approx(Vector2(0.5, 0.5)), "round trip")
	check(editor.from_pixel(Vector2(-50.0, -50.0)).y == 1.0, "rise held")
	check_near(editor.from_pixel(Vector2(9999.0, 9999.0)).x, 1.0 - ProfileEditor.MIN_GAP, "across held")


func test_points_are_found_added_moved_and_removed() -> void:
	var editor := _editor([Vector2(0.3, 1.0)])
	var emitted := []
	editor.points_changed.connect(func(p: PackedVector2Array) -> void: emitted.append(p.size()))
	check(editor.point_at(editor.to_pixel(Vector2(0.3, 1.0))) == 0, "point not found")
	check(editor.point_at(Vector2(100.0, 100.0)) == -1, "found nothing")
	var added: int = editor.add_at(editor.to_pixel(Vector2(0.1, 0.4)))
	check(added == 0 and editor.points.size() == 2, "added in order")
	editor.move_to(0, editor.to_pixel(Vector2(0.9, 0.5)))
	check(editor.points[0].x < editor.points[1].x, "moved past its neighbour")
	editor.remove_at(0)
	check(editor.points.size() == 1 and emitted == [2, 2, 1], "emitted %s" % [emitted])
	editor.max_points = 1
	check(editor.add_at(Vector2(50.0, 50.0)) == -1, "added past the most")


func test_mouse_presses_drag_add_and_remove() -> void:
	var editor := _editor([Vector2(0.5, 1.0)])
	var press := InputEventMouseButton.new()
	press.button_index = MOUSE_BUTTON_LEFT
	press.pressed = true
	press.position = editor.to_pixel(Vector2(0.5, 1.0))
	editor._gui_input(press)
	var motion := InputEventMouseMotion.new()
	motion.position = editor.to_pixel(Vector2(0.6, 0.5))
	editor._gui_input(motion)
	check_near(editor.points[0].y, 0.5, "dragged")
	var release := InputEventMouseButton.new()
	release.button_index = MOUSE_BUTTON_LEFT
	release.position = motion.position
	editor._gui_input(release)
	editor._gui_input(motion)
	var right := InputEventMouseButton.new()
	right.button_index = MOUSE_BUTTON_RIGHT
	right.pressed = true
	right.position = editor.to_pixel(editor.points[0])
	editor._gui_input(right)
	check(editor.points.is_empty(), "not removed")
	press.position = editor.to_pixel(Vector2(0.2, 0.5))
	editor._gui_input(press)
	check(editor.points.size() == 1, "click did not add")
	editor.show_points(PackedVector2Array())
	check(editor.points.size() == 1, "redrawn from outside while dragging")
	editor.notification(CanvasItem.NOTIFICATION_DRAW)
