## Unit tests for ui/shell/floating_inspector.gd.
extends "res://tests/unit_test.gd"

const FloatingInspector := preload("res://ui/shell/floating_inspector.gd")


## An inspector in an 1000x700 canvas with one hidden panel.
func _inspector() -> PanelContainer:
	var canvas: Control = add(Control.new())
	canvas.size = Vector2(1000, 700)
	var inspector: PanelContainer = FloatingInspector.new()
	canvas.add_child(inspector)
	var panel := Label.new()
	panel.text = "Kerb 1"
	panel.visible = false
	inspector.add_panel(panel)
	return inspector


func test_hidden_until_a_panel_has_a_selection() -> void:
	var inspector := _inspector()
	inspector.sync()
	check(not inspector.visible and not inspector.has_selection(), "shown with nothing selected")
	inspector.panels[0].visible = true
	inspector.sync()
	check(inspector.visible and inspector.has_selection(), "not shown")
	check(inspector.pin_button.get_index() < inspector.close_button.get_index(), "pin before close")


func test_follows_the_anchor_and_docks_when_pinned_or_without_one() -> void:
	var inspector := _inspector()
	inspector.panels[0].visible = true
	inspector.keep_right = 60.0
	inspector.anchor = Vector2(200, 300)
	inspector.sync()
	check(inspector.position.x == 200 + FloatingInspector.GAP, "beside %s" % inspector.position)
	inspector.set_pinned(true)
	check(inspector.pinned and inspector.pin_button.button_pressed, "pinned")
	check(inspector.position == FloatingInspector.docked_position(inspector.size, Vector2(1000, 700), 60.0), "docked")
	inspector.set_pinned(false)
	inspector.anchor = Vector2.INF
	inspector.place()
	check(inspector.position.y == FloatingInspector.MARGIN, "no anchor docks")
	var loose: PanelContainer = add(FloatingInspector.new())
	loose.place()
	check(loose.position == Vector2.ZERO, "placed without a canvas")


func test_position_beside_flips_left_and_stays_inside() -> void:
	var card := Vector2(300, 200)
	var canvas := Vector2(1000, 700)
	var right := FloatingInspector.position_beside(Vector2(100, 300), card, canvas, 60.0, 80.0)
	check(right.x == 100 + FloatingInspector.GAP, "right side")
	var flipped := FloatingInspector.position_beside(Vector2(800, 300), card, canvas, 60.0, 80.0)
	check(flipped.x == 800 - FloatingInspector.GAP - card.x, "flipped %s" % flipped)
	var low := FloatingInspector.position_beside(Vector2(100, 690), card, canvas, 60.0, 80.0)
	check(low.y == canvas.y - 80.0 - card.y - FloatingInspector.MARGIN, "kept above the dock")
	var high := FloatingInspector.position_beside(Vector2(100, 0), card, canvas, 60.0, 80.0)
	check(high.y == FloatingInspector.MARGIN, "kept below the top")


func test_docked_position_sits_left_of_the_column() -> void:
	var at := FloatingInspector.docked_position(Vector2(300, 200), Vector2(1000, 700), 60.0)
	check(at == Vector2(1000 - 60 - 300 - FloatingInspector.MARGIN, FloatingInspector.MARGIN), "docked %s" % at)


func test_only_the_most_specific_selection_shows() -> void:
	var inspector := _inspector()
	var kerb := Label.new()
	inspector.add_panel(kerb)
	inspector.panels[0].visible = true
	kerb.visible = true
	inspector.sync()
	check(kerb.visible and not inspector.panels[0].visible, "the element showed under the kerb")
