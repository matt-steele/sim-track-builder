## Unit tests for track_view.gd.
extends "res://tests/unit_test.gd"

const TrackViewScript := preload("res://track_view.gd")

## A 100 m by 50 m rectangle of points, as an edge outline.
const BOX := [Vector2(0, 0), Vector2(100, 0), Vector2(100, 50), Vector2(0, 50)]


func _view() -> Control:
	var view: Control = TrackViewScript.new()
	view.size = Vector2(300, 200)
	return view


func test_set_outline_stores_the_edges() -> void:
	var view := _view()
	var edge := PackedVector2Array(BOX)
	view.set_outline(edge, edge, edge)
	check(view._left == edge and view._right == edge and view._centre == edge, "outline not stored")
	view.free()


func test_fit_centres_the_track_with_a_margin() -> void:
	var view := _view()
	view.set_outline(PackedVector2Array(BOX), PackedVector2Array(BOX), PackedVector2Array())
	var fit: Dictionary = view._fit()
	# The box fills the room left inside the margin, limited by whichever side is tighter.
	var room: Vector2 = view.size - Vector2.ONE * 2.0 * view.MARGIN_PX
	var scale_px: float = fit["scale"]
	check_near(scale_px, minf(room.x / 100.0, room.y / 50.0), "scale")
	var centre: Vector2 = Vector2(50, 25) * scale_px + fit["offset"]
	check_near(centre.x, 150.0, "centre x")
	check_near(centre.y, 100.0, "centre y")
	view.free()


func test_to_view_scales_and_offsets() -> void:
	var view := _view()
	var out: PackedVector2Array = view._to_view(PackedVector2Array([Vector2(1, 2)]), {"scale": 2.0, "offset": Vector2(10, 20)})
	check(out == PackedVector2Array([Vector2(12, 24)]), "got %s" % out)
	view.free()


func test_draw_runs_for_empty_and_full_tracks() -> void:
	var view: Control = add(_view())
	var draws := [0]
	view.draw.connect(func() -> void: draws[0] += 1)
	view.queue_redraw()
	await tree.process_frame
	view.set_outline(PackedVector2Array(BOX), PackedVector2Array(BOX), PackedVector2Array(BOX))
	await tree.process_frame
	check(draws[0] >= 2, "drew %d times" % draws[0])
