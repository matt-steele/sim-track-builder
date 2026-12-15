## Base for the cards that float over the map (the tool card and the inspector): a
## header (icon, title, extra buttons, close) over content that scrolls when it is
## taller than the room the canvas leaves. Its height follows its content.
extends PanelContainer

## The close (×) button was pressed.
signal close_pressed

const EditorTheme := preload("res://ui/editor_theme.gd")
const Icons := preload("res://ui/shell/icons.gd")

## Width of the card, pixels.
const WIDTH := 320
## Room kept free above and below the card inside the canvas (menu gap, dock), pixels.
const ROOM_KEPT := 90
## Size of the header icon, pixels.
const HEADER_ICON_SIZE := 16

var header := HBoxContainer.new()
var header_icon := TextureRect.new()
var title := Label.new()
var close_button := Button.new()
var scroll := ScrollContainer.new()
## Holds the pages; the subclasses add to it.
var content := VBoxContainer.new()


func _init() -> void:
	custom_minimum_size.x = WIDTH
	add_theme_stylebox_override("panel", EditorTheme.floating(EditorTheme.PADDING_CARD))
	var column := VBoxContainer.new()
	column.add_theme_constant_override("separation", EditorTheme.SPACING_FIELD)
	add_child(column)
	header_icon.stretch_mode = TextureRect.STRETCH_KEEP_CENTERED
	header.add_child(header_icon)
	title.theme_type_variation = EditorTheme.HEADING_VARIATION
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(title)
	close_button.icon = Icons.texture("close", HEADER_ICON_SIZE)
	close_button.tooltip_text = "Close (Esc)"
	close_button.theme_type_variation = EditorTheme.ICON_VARIATION
	close_button.pressed.connect(close_pressed.emit)
	header.add_child(close_button)
	column.add_child(header)
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	column.add_child(scroll)
	content.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	content.minimum_size_changed.connect(fit_height)
	scroll.add_child(content)


## Shows `text` and icon `icon_name` ("" for none) in the header.
func set_header(text: String, icon_name := "") -> void:
	title.text = text.to_upper()
	header_icon.texture = Icons.texture(icon_name, HEADER_ICON_SIZE) if icon_name != "" else null
	header_icon.visible = icon_name != ""


## The tallest the scrolling content may be: the canvas height less the room kept.
func max_content_height() -> float:
	var parent := get_parent() as Control
	var room := parent.size.y if parent != null else float(ROOM_KEPT * 4)
	return maxf(room - ROOM_KEPT - header.get_combined_minimum_size().y, float(ROOM_KEPT))


## Sizes the scroll area to the content, up to `max_content_height`, and shrinks the
## card to fit (a floating card has no container to size it).
func fit_height() -> void:
	scroll.custom_minimum_size.y = minf(content.get_combined_minimum_size().y, max_content_height())
	reset_size()
