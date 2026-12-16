## Unit tests for the dragging and remembered places in ui/shell/floating_card.gd
## (tested through the tool card, a plain subclass).
extends "res://tests/unit_test.gd"

const ToolCard := preload("res://ui/shell/tool_card.gd")
const CardLayout := preload("res://ui/shell/card_layout.gd")
const Preferences := preload("res://ui/preferences.gd")


## A card with a short page in a 1000x700 canvas, saving to a temporary file.
func _card() -> PanelContainer:
	var canvas: Control = add(Control.new())
	canvas.size = Vector2(1000, 700)
	var card: PanelContainer = ToolCard.new()
	canvas.add_child(card)
	var panel := Control.new()
	panel.custom_minimum_size.y = 100
	card.add_page("kerbs", panel)
	card.prefs = Preferences.new("user://test-floating-card.cfg")
	card.show_tool({"id": "kerbs", "title": "Kerbs", "icon": ""})
	return card


func test_opens_at_the_default_place() -> void:
	var card := _card()
	check(card.position == Vector2(CardLayout.MARGIN, CardLayout.MARGIN), "default %s" % card.position)


func test_the_scroll_bar_room_is_always_kept() -> void:
	# U-21, L-14: the content keeps its width whether or not the scroll bar shows.
	var card := _card()
	check(card.scroll.vertical_scroll_mode == ScrollContainer.SCROLL_MODE_RESERVE, "scroll bar room not kept")


func test_drag_moves_the_card_and_remembers_it() -> void:
	var card := _card()
	card.begin_drag(card.global_position + Vector2(10, 5))
	check(card.dragging(), "not dragging")
	card.drag_to(Vector2(310, 205))
	check(card.position == Vector2(300, 200), "moved to %s" % card.position)
	card.end_drag()
	check(not card.dragging() and card.user_position == Vector2(300, 200), "not kept")
	var again: PanelContainer = ToolCard.new()
	again.prefs = card.prefs
	card.get_parent().add_child(again)
	again.restore_position()
	check(again.user_position == Vector2(300, 200), "not restored %s" % again.user_position)
	check(again.position == Vector2(300, 200), "not placed %s" % again.position)


func test_drag_without_begin_and_end_without_drag_do_nothing() -> void:
	var card := _card()
	card.drag_to(Vector2(500, 500))
	card.end_drag()
	check(card.user_position == Vector2.INF and card.position == Vector2(12, 12), "moved without a drag")


func test_a_remembered_place_off_the_canvas_is_pulled_back() -> void:
	var card := _card()
	card.user_position = Vector2(9000, 9000)
	card.place()
	check(card.position.x < 1000 and card.position.y < 700, "off canvas %s" % card.position)


func test_double_click_header_resets_the_place() -> void:
	var card := _card()
	card.user_position = Vector2(400, 300)
	card.place()
	var click := InputEventMouseButton.new()
	click.button_index = MOUSE_BUTTON_LEFT
	click.double_click = true
	card._on_header_input(click)
	check(card.user_position == Vector2.INF and card.position == Vector2(12, 12), "not reset")
	check(card.prefs.get_value(Preferences.KEY_CARD_POSITIONS, {}).has(card.card_id) == false, "still stored")


func test_header_input_press_motion_release_drags() -> void:
	var card := _card()
	var press := InputEventMouseButton.new()
	press.button_index = MOUSE_BUTTON_LEFT
	press.pressed = true
	press.global_position = card.global_position + Vector2(4, 4)
	card._on_header_input(press)
	var move := InputEventMouseMotion.new()
	move.global_position = Vector2(104, 54)
	card._on_header_input(move)
	check(card.position == Vector2(100, 50), "motion %s" % card.position)
	var release := InputEventMouseButton.new()
	release.button_index = MOUSE_BUTTON_LEFT
	card._on_header_input(release)
	check(not card.dragging(), "still dragging")
	var other := InputEventMouseButton.new()
	other.button_index = MOUSE_BUTTON_RIGHT
	card._on_header_input(other)
	check(card.position == Vector2(100, 50), "right button moved it")


func test_no_prefs_or_id_remembers_nothing() -> void:
	var card := _card()
	card.prefs = null
	card.begin_drag(card.global_position)
	card.drag_to(Vector2(50, 60))
	card.end_drag()
	card.restore_position()
	check(card.user_position == Vector2.INF, "restored from nothing")
