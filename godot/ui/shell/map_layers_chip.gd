## The map's Layers chip: a small floating button in the bottom-left corner of the 2D
## map view that opens the Layers popover. Layers only change what the map draws, so the
## chip shows with the map and hides with the other views. Its label says how many
## layers are switched off, so a hidden layer is never a surprise.
extends PanelContainer

const EditorTheme := preload("res://ui/editor_theme.gd")
const Icons := preload("res://ui/shell/icons.gd")

## The chip was pressed; `button` is its button, so the popover can open beside it.
signal pressed(button: Button)

## The icon name, tooltip and labels of the button.
const ICON := "layers"
const TIP := "Choose which layers the map draws"
const TEXT := "Layers"
## Label when some layers are off: the word, then how many are hidden.
const HIDDEN_FORMAT := "Layers (%d hidden)"
## Padding inside the chip, pixels.
const PADDING := 4
## Icon size, pixels.
const ICON_SIZE := 20

## The button inside the chip.
var button := Button.new()
## The layers shown, set by `setup`.
var layers: RefCounted


func _init() -> void:
	add_theme_stylebox_override("panel", EditorTheme.floating(PADDING))
	button.icon = Icons.texture(ICON, ICON_SIZE)
	button.tooltip_text = TIP
	button.theme_type_variation = EditorTheme.ICON_VARIATION
	button.focus_mode = Control.FOCUS_NONE
	button.pressed.connect(func() -> void: pressed.emit(button))
	add_child(button)
	button.text = TEXT


## Follows `map_layers`: the label counts the hidden layers.
func setup(map_layers: RefCounted) -> void:
	layers = map_layers
	layers.changed.connect(refresh)
	refresh()


## The label for `hidden` switched-off layers.
static func label_for(hidden: int) -> String:
	return TEXT if hidden == 0 else HIDDEN_FORMAT % hidden


## Brings the label in line with the layers.
func refresh() -> void:
	button.text = label_for(layers.hidden_count())
