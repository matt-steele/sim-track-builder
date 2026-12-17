## Unit tests for ui/shell/layers_popover.gd.
extends "res://tests/unit_test.gd"

const LayersPopover := preload("res://ui/shell/layers_popover.gd")
const MapLayers := preload("res://ui/map_layers.gd")


func _popover(layers: RefCounted) -> PopupPanel:
	var popover: PopupPanel = add(LayersPopover.new())
	popover.setup(layers)
	return popover


func test_has_a_box_per_layer_all_checked_with_show_all_disabled() -> void:
	var popover := _popover(MapLayers.new())
	check(popover.boxes.size() == MapLayers.IDS.size(), "boxes")
	for id: String in MapLayers.IDS:
		check(popover.boxes[id].button_pressed and popover.boxes[id].text == MapLayers.label_of(id), id)
	check(popover.show_all_button.disabled, "show all enabled with nothing hidden")


func test_toggling_a_box_switches_the_layer() -> void:
	var layers := MapLayers.new()
	var popover := _popover(layers)
	popover.boxes[MapLayers.KERBS].button_pressed = false
	check(not layers.is_on(MapLayers.KERBS) and not popover.show_all_button.disabled, "not switched off")


func test_show_all_and_outside_changes_update_the_boxes() -> void:
	var layers := MapLayers.new()
	var popover := _popover(layers)
	layers.set_on(MapLayers.WALLS, false)
	check(not popover.boxes[MapLayers.WALLS].button_pressed, "outside change not shown")
	popover.show_all_button.pressed.emit()
	check(popover.boxes[MapLayers.WALLS].button_pressed and popover.show_all_button.disabled, "show all")


func test_open_above_shows_the_popover_over_the_anchor() -> void:
	var layers := MapLayers.new()
	var popover := _popover(layers)
	layers.set_on(MapLayers.PIT_LANE, false)
	popover.open_above(Rect2i(Vector2i(20, 600), Vector2i(90, 36)))
	check(popover.visible and not popover.boxes[MapLayers.PIT_LANE].button_pressed, "not open")
	check(popover.position.y < 600, "opens upward")
	popover.hide()
