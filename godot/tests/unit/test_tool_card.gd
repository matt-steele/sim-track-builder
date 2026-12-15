## Unit tests for ui/shell/tool_card.gd and its base, ui/shell/floating_card.gd.
extends "res://tests/unit_test.gd"

const ToolCard := preload("res://ui/shell/tool_card.gd")
const Tools := preload("res://ui/shell/tools.gd")
const TrackCard := preload("res://ui/track_card.gd")


## A tool card inside a canvas of the given height, with two pages.
func _card(canvas_height := 600.0) -> PanelContainer:
	var canvas: Control = add(Control.new())
	canvas.size = Vector2(800, canvas_height)
	var card: PanelContainer = ToolCard.new()
	canvas.add_child(card)
	for id in ["kerbs", "walls"]:
		var panel := Control.new()
		panel.custom_minimum_size.y = 100
		card.add_page(id, panel)
	return card


func test_starts_closed_with_hidden_pages() -> void:
	var card := _card()
	check(not card.visible and card.open_id == "", "open at start")
	check(card.pages.size() == 2 and not card.pages["kerbs"].visible, "pages")


func test_show_tool_shows_one_page_and_the_header() -> void:
	var card := _card()
	card.show_tool(Tools.find("walls"))
	check(card.visible and card.open_id == "walls", "not open")
	check(card.pages["walls"].visible and not card.pages["kerbs"].visible, "pages")
	check(card.title.text == "WALLS" and card.header_icon.texture != null, "header")
	card.close()
	check(not card.visible and card.open_id == "", "not closed")


func test_close_button_reports() -> void:
	var card := _card()
	var closed := []
	card.close_pressed.connect(func() -> void: closed.append(true))
	card.close_button.pressed.emit()
	check(closed.size() == 1, "close not reported")


func test_set_header_without_an_icon_hides_it() -> void:
	var card := _card()
	card.set_header("Kerb 2")
	check(card.title.text == "KERB 2" and not card.header_icon.visible, "header")


func test_fit_height_follows_content_up_to_the_canvas() -> void:
	var card := _card()
	card.show_tool(Tools.find("kerbs"))
	check(card.scroll.custom_minimum_size.y >= 100.0, "content height %s" % card.scroll.custom_minimum_size.y)
	var short := _card(200.0)
	short.pages["kerbs"].get_child(0).custom_minimum_size.y = 1000
	short.show_tool(Tools.find("kerbs"))
	check(short.scroll.custom_minimum_size.y <= short.max_content_height(), "taller than the canvas")
	var loose: PanelContainer = add(ToolCard.new())
	check(loose.max_content_height() > 0.0, "no parent")


func test_add_page_hides_the_panels_own_heading() -> void:
	var card := _card()
	var panel := VBoxContainer.new()
	var heading := Label.new()
	heading.theme_type_variation = card.EditorTheme.HEADING_VARIATION
	panel.add_child(heading)
	card.add_page("grid", panel)
	card.show_tool(Tools.find("grid"))
	check(not heading.visible, "heading shown twice")
	var bare := Control.new()
	ToolCard.hide_own_heading(bare)
	bare.free()


func test_show_tool_asks_a_multi_panel_page_to_hide_its_headings() -> void:
	var canvas: Control = add(Control.new())
	var card: PanelContainer = ToolCard.new()
	canvas.add_child(card)
	var panel := TrackCard.new()
	panel.compose(Control.new(), Control.new())
	card.add_page("track", panel)
	card.show_tool(Tools.find("track"))
	check(card.pages["track"].visible and card.open_id == "track", "track page not shown")
