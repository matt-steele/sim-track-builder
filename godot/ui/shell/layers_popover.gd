## The Layers popover (U-14): a check box per map layer (ui/map_layers.gd) and a
## "Show all" button, opened from the view column. It only edits the layers object;
## the map redraws when that reports a change. Switches done elsewhere (the View menu,
## the palette) show here the next time it opens, and while it is open.
extends PopupPanel

const EditorTheme := preload("res://ui/editor_theme.gd")
const MapLayers := preload("res://ui/map_layers.gd")

## Title above the check boxes, and the button that switches everything on.
const TITLE_TEXT := "Map layers"
const SHOW_ALL_TEXT := "Show all"
## Padding inside the popover and the gap between its rows, pixels.
const PADDING := 10
const GAP := 6

## The layers shown, set by `setup`.
var layers: RefCounted
## Check boxes by layer id.
var boxes := {}
## The Show all button.
var show_all_button := Button.new()


## Builds the popover's rows for `map_layers` and follows its changes.
func setup(map_layers: RefCounted) -> void:
	layers = map_layers
	var margin := MarginContainer.new()
	for side in ["left", "right", "top", "bottom"]:
		margin.add_theme_constant_override("margin_" + side, PADDING)
	var rows := VBoxContainer.new()
	rows.add_theme_constant_override("separation", GAP)
	var title := Label.new()
	title.text = TITLE_TEXT
	rows.add_child(title)
	for i in MapLayers.IDS.size():
		var id: String = MapLayers.IDS[i]
		var box := CheckBox.new()
		box.text = MapLayers.LABELS[i]
		box.toggled.connect(func(on: bool) -> void: layers.set_on(id, on))
		rows.add_child(box)
		boxes[id] = box
	show_all_button.text = SHOW_ALL_TEXT
	show_all_button.pressed.connect(layers.show_all)
	rows.add_child(show_all_button)
	margin.add_child(rows)
	add_child(margin)
	layers.changed.connect(refresh)
	refresh()


## Brings the check boxes and the Show all button in line with the layers.
func refresh() -> void:
	for id: String in boxes:
		(boxes[id] as CheckBox).set_pressed_no_signal(layers.is_on(id))
	show_all_button.disabled = layers.hidden_count() == 0


## Opens the popover just above `button`'s rectangle `anchor` (window pixels), its left
## edges lined up, so it opens upward from a button in the bottom-left corner.
func open_above(anchor: Rect2i) -> void:
	refresh()
	var height := int(get_contents_minimum_size().y)
	popup(Rect2i(Vector2i(anchor.position.x, anchor.position.y - height - GAP), Vector2i.ZERO))
