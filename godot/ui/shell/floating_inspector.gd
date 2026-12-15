## The inspector (C+ design): shown only while something is selected, as a card
## floating beside the selected object on the map; it follows a new selection.
## Pin docks it at the top-right of the canvas (left of the view column). Each
## inspector panel is added once and shows itself only while it has a selection.
extends "res://ui/shell/floating_card.gd"

## Header text.
const TITLE := "Selection"
## Gap between the selection and the card, and from the canvas edges, pixels.
const GAP := 24
const MARGIN := 12
## Size of the pin icon, pixels.
const PIN_ICON_SIZE := 16

var pin_button := Button.new()
## Docked at the top-right instead of following the selection.
var pinned := false
## The selection's place in canvas pixels, or Vector2.INF when it has none (picked
## from a list, or shown in a view without a map); the card then docks.
var anchor := Vector2.INF
## Room kept free at the canvas's right (view column) and bottom (dock), pixels.
var keep_right := 0.0
var keep_bottom := 0.0
## The inspector panels, in the order added.
var panels: Array[Control] = []


func _init() -> void:
	super()
	visible = false
	set_header(TITLE)
	pin_button.icon = Icons.texture("pin", PIN_ICON_SIZE)
	pin_button.tooltip_text = "Pin to the side"
	pin_button.toggle_mode = true
	pin_button.theme_type_variation = EditorTheme.ICON_VARIATION
	pin_button.toggled.connect(set_pinned)
	header.add_child(pin_button)
	header.move_child(pin_button, close_button.get_index())


## Adds an inspector panel; it shows while it has a selection.
func add_panel(panel: Control) -> void:
	content.add_child(panel)
	panels.append(panel)


## Whether any panel has a selection to show.
func has_selection() -> bool:
	return panels.any(func(panel: Control) -> bool: return panel.visible)


## Docks the card (true) or lets it follow the selection (false).
func set_pinned(on: bool) -> void:
	pinned = on
	pin_button.set_pressed_no_signal(on)
	place()


## Shows the card while something is selected, sized to it, and places it. Only the
## most specific selection shows: panels added later (a kerb, a wall) win over
## earlier ones (the element under them), so the card holds one thing at a time.
func sync() -> void:
	var shown := false
	for k in range(panels.size() - 1, -1, -1):
		if panels[k].visible and shown:
			panels[k].visible = false
		shown = shown or panels[k].visible
	visible = shown
	if visible:
		fit_height()
		place()


## Moves the card beside the anchor, or to the dock when pinned or with no anchor.
func place() -> void:
	var parent := get_parent() as Control
	if parent == null:
		return
	var docked := pinned or anchor == Vector2.INF
	position = docked_position(size, parent.size, keep_right) if docked \
		else position_beside(anchor, size, parent.size, keep_right, keep_bottom)


## Where a docked card of `card` size goes in a `canvas`: top-right, left of `right` pixels.
static func docked_position(card: Vector2, canvas: Vector2, right: float) -> Vector2:
	return Vector2(maxf(MARGIN, canvas.x - right - card.x - MARGIN), MARGIN)


## Where a card of `card` size goes beside `at` in a `canvas`: to the right of it when it
## fits, else to its left, always inside the canvas less `right` and `bottom` pixels.
static func position_beside(at: Vector2, card: Vector2, canvas: Vector2, right: float, bottom: float) -> Vector2:
	var max_x := maxf(MARGIN, canvas.x - right - card.x - MARGIN)
	var max_y := maxf(MARGIN, canvas.y - bottom - card.y - MARGIN)
	# Prefer the right side; flip left when the card would run into the view column.
	var x := at.x + GAP
	if x > max_x:
		x = at.x - GAP - card.x
	# Centre the card's upper third on the selection, as the eye lands there.
	var y := at.y - card.y / 3.0
	return Vector2(clampf(x, MARGIN, max_x), clampf(y, MARGIN, max_y))
