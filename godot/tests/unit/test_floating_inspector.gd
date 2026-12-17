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


func test_docks_top_right_and_ignores_selection_changes() -> void:
	var inspector := _inspector()
	inspector.panels[0].visible = true
	inspector.keep_right = 60.0
	inspector.sync()
	var docked := FloatingInspector.CardLayout.docked_right(inspector.size, Vector2(1000, 700), 60.0)
	check(inspector.position == docked, "docked %s" % inspector.position)
	inspector.panels[0].text = "A much longer label than before, to change the card's size"
	inspector.sync()
	check(inspector.position.y == FloatingInspector.CardLayout.MARGIN, "moved down %s" % inspector.position)


func test_user_place_wins_over_the_dock() -> void:
	var inspector := _inspector()
	inspector.panels[0].visible = true
	inspector.user_position = Vector2(50, 60)
	inspector.sync()
	check(inspector.position == Vector2(50, 60), "user place %s" % inspector.position)
	check(inspector.card_id == FloatingInspector.CARD_ID, "card id")
	var loose: PanelContainer = add(FloatingInspector.new())
	loose.place()
	check(loose.position == Vector2.ZERO, "placed without a canvas")


func test_only_the_most_specific_selection_shows() -> void:
	var inspector := _inspector()
	var kerb := Label.new()
	inspector.add_panel(kerb)
	inspector.panels[0].visible = true
	kerb.visible = true
	inspector.sync()
	check(kerb.visible and not inspector.panels[0].visible, "the element showed under the kerb")


func test_suppressed_card_hides_but_keeps_the_selection() -> void:
	var inspector := _inspector()
	inspector.panels[0].visible = true
	inspector.sync()
	inspector.set_suppressed(true)
	check(not inspector.visible and inspector.has_selection(), "shown while suppressed, or selection lost")
	inspector.set_suppressed(false)
	check(inspector.visible, "not back after the hold ends")
