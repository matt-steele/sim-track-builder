## Unit tests for ui/shell/map_layers_chip.gd.
extends "res://tests/unit_test.gd"

const MapLayersChip := preload("res://ui/shell/map_layers_chip.gd")
const MapLayers := preload("res://ui/map_layers.gd")


func test_label_names_the_hidden_count() -> void:
	check(MapLayersChip.label_for(0) == MapLayersChip.TEXT, "plain when nothing is hidden")
	check(MapLayersChip.label_for(3) == "Layers (3 hidden)", "count shown")


func test_the_button_reports_itself_when_pressed() -> void:
	var chip: PanelContainer = add(MapLayersChip.new())
	chip.setup(MapLayers.new())
	var seen := []
	chip.pressed.connect(func(button: Button) -> void: seen.append(button))
	chip.button.pressed.emit()
	check(seen == [chip.button] and chip.button.icon != null, "not reported")


func test_the_label_follows_the_layers() -> void:
	var layers := MapLayers.new()
	var chip: PanelContainer = add(MapLayersChip.new())
	chip.setup(layers)
	layers.set_on(MapLayers.KERBS, false)
	check(chip.button.text == "Layers (1 hidden)", "hidden shown: %s" % chip.button.text)
	layers.show_all()
	check(chip.button.text == MapLayersChip.TEXT, "back to plain")
