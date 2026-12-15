## Unit tests for ui/shell/card_layout.gd.
extends "res://tests/unit_test.gd"

const CardLayout := preload("res://ui/shell/card_layout.gd")


func test_clamp_keeps_a_card_inside_the_canvas() -> void:
	var card := Vector2(300, 200)
	var canvas := Vector2(1000, 700)
	check(CardLayout.clamp_to_canvas(Vector2(100, 100), card, canvas) == Vector2(100, 100), "inside moved")
	check(CardLayout.clamp_to_canvas(Vector2(-50, -50), card, canvas) == Vector2(CardLayout.MARGIN, CardLayout.MARGIN), "top-left")
	var far := CardLayout.clamp_to_canvas(Vector2(5000, 5000), card, canvas)
	check(far == Vector2(1000 - 300 - CardLayout.MARGIN, 700 - 200 - CardLayout.MARGIN), "bottom-right %s" % far)


func test_clamp_a_card_bigger_than_the_canvas_sits_top_left() -> void:
	var at := CardLayout.clamp_to_canvas(Vector2(40, 40), Vector2(2000, 2000), Vector2(500, 500))
	check(at == Vector2(CardLayout.MARGIN, CardLayout.MARGIN), "oversize %s" % at)


func test_docked_right_leaves_the_view_column_free() -> void:
	var at := CardLayout.docked_right(Vector2(300, 200), Vector2(1000, 700), 60.0)
	check(at == Vector2(1000 - 60 - 300 - CardLayout.MARGIN, CardLayout.MARGIN), "docked %s" % at)
	check(CardLayout.docked_right(Vector2(900, 100), Vector2(500, 700), 60.0).x == CardLayout.MARGIN, "narrow canvas")


func test_encode_decode_round_trip_and_bad_data() -> void:
	var at := Vector2(12.5, 99.0)
	check(CardLayout.decode(CardLayout.encode(at)) == at, "round trip")
	check(CardLayout.decode(null) == Vector2.INF, "null")
	check(CardLayout.decode({CardLayout.KEY_X: 1.0}) == Vector2.INF, "missing y")
	check(CardLayout.decode({CardLayout.KEY_X: "a", CardLayout.KEY_Y: 2.0}) == Vector2.INF, "wrong type")
