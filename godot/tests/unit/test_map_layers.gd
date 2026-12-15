## Unit tests for ui/map_layers.gd.
extends "res://tests/unit_test.gd"

const MapLayers := preload("res://ui/map_layers.gd")
const Preferences := preload("res://ui/preferences.gd")

## A scratch preferences file path, removed by `_cleanup`.
const SCRATCH := "user://test_map_layers.cfg"


func _cleanup() -> void:
	DirAccess.remove_absolute(SCRATCH)


func test_every_layer_has_a_label_and_starts_on() -> void:
	var layers := MapLayers.new()
	check(MapLayers.IDS.size() == MapLayers.LABELS.size(), "label per id")
	for id: String in MapLayers.IDS:
		check(layers.is_on(id), id + " off at start")
		check(MapLayers.label_of(id) != id, id + " has no label")
	check(MapLayers.label_of("nothing") == "nothing", "unknown id")
	check(layers.hidden_count() == 0, "hidden at start")


func test_set_on_switches_and_reports_only_real_changes() -> void:
	var layers := MapLayers.new()
	var seen := []
	layers.changed.connect(func() -> void: seen.append(1))
	layers.set_on(MapLayers.KERBS, false)
	check(not layers.is_on(MapLayers.KERBS) and layers.hidden_count() == 1 and seen.size() == 1, "switched off")
	layers.set_on(MapLayers.KERBS, false)
	layers.set_on("nothing", false)
	check(seen.size() == 1, "reported a no-op")
	layers.set_on(MapLayers.KERBS, true)
	check(layers.is_on(MapLayers.KERBS) and seen.size() == 2, "switched on")


func test_a_layer_is_drawn_while_its_tool_is_open() -> void:
	var layers := MapLayers.new()
	layers.set_on(MapLayers.WALLS, false)
	check(not layers.is_drawn(MapLayers.WALLS), "drawn while off")
	check(layers.is_drawn(MapLayers.WALLS, true), "hidden while editing")
	check(layers.is_drawn(MapLayers.KERBS), "other layer")


func test_show_all_switches_everything_on() -> void:
	var layers := MapLayers.new()
	for id: String in MapLayers.IDS:
		layers.set_on(id, false)
	check(layers.hidden_count() == MapLayers.IDS.size(), "all off")
	var seen := []
	layers.changed.connect(func() -> void: seen.append(1))
	layers.show_all()
	check(layers.hidden_count() == 0 and seen.size() == 1, "not all on")


func test_choices_are_remembered_in_the_preferences() -> void:
	_cleanup()
	var prefs := Preferences.new(SCRATCH)
	var layers := MapLayers.new(prefs)
	layers.set_on(MapLayers.TERRAIN, false)
	var reread := Preferences.new(SCRATCH)
	check(reread.load_file(), "file not written")
	var again := MapLayers.new(reread)
	check(not again.is_on(MapLayers.TERRAIN) and again.is_on(MapLayers.KERBS), "not restored")
	_cleanup()


func test_junk_in_the_preferences_is_ignored() -> void:
	var prefs := Preferences.new(SCRATCH)
	prefs.put_value(Preferences.KEY_MAP_LAYERS, "junk")
	var layers := MapLayers.new(prefs)
	check(layers.hidden_count() == 0, "junk taken")
	prefs.put_value(Preferences.KEY_MAP_LAYERS, {"kerbs": false, "nothing": false})
	layers = MapLayers.new(prefs)
	check(not layers.is_on(MapLayers.KERBS) and layers.hidden_count() == 1, "partial store")
