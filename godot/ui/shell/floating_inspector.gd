## The inspector (C+ design): shown only while something is selected, as a card docked
## at the top-right of the canvas, left of the view column. It stays put: a new
## selection, an edit, or panning, zooming and turning the map never moves it. The
## user can drag it elsewhere and it comes back to that place. Each inspector panel is
## added once and shows itself only while it has a selection.
extends "res://ui/shell/floating_card.gd"

## Header text.
const TITLE := "Selection"
## Id of the remembered position.
const CARD_ID := "inspector"

## Room kept free at the canvas's right for the view column, pixels.
var keep_right := 0.0
## The inspector panels, in the order added.
var panels: Array[Control] = []


func _init() -> void:
	super()
	card_id = CARD_ID
	visible = false
	set_header(TITLE)


## Adds an inspector panel; it shows while it has a selection.
func add_panel(panel: Control) -> void:
	content.add_child(panel)
	panels.append(panel)


## Whether any panel has a selection to show.
func has_selection() -> bool:
	return panels.any(func(panel: Control) -> bool: return panel.visible)


## Shows the card while something is selected, sized to it. Only the most specific
## selection shows: panels added later (a kerb, a wall) win over earlier ones (the
## element under them), so the card holds one thing at a time.
func sync() -> void:
	var shown := false
	for k in range(panels.size() - 1, -1, -1):
		if panels[k].visible and shown:
			panels[k].visible = false
		shown = shown or panels[k].visible
	visible = shown
	if visible:
		fit_height()


## The default place: top-right, left of the view column.
func default_position(canvas: Vector2) -> Vector2:
	return CardLayout.docked_right(size, canvas, keep_right)
