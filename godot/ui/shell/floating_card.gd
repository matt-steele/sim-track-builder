## Base for the cards that float over the map (the tool card and the inspector): a
## header (icon, title, extra buttons, close) over content that scrolls when it is
## taller than the room the canvas leaves. Its height follows its content. The user
## drags it by the header; where it was left is remembered (per `card_id`) and used
## the next time it opens. Cards never move with the map: panning, zooming or turning
## the view leaves them where they are.
extends PanelContainer

## The close (×) button was pressed.
signal close_pressed

const EditorTheme := preload("res://ui/editor_theme.gd")
const Icons := preload("res://ui/shell/icons.gd")
const CardLayout := preload("res://ui/shell/card_layout.gd")
const Preferences := preload("res://ui/preferences.gd")

## Width of the card, pixels.
const WIDTH := 320
## Room kept free above and below the card inside the canvas (menu gap, dock), pixels.
const ROOM_KEPT := 90
## Tooltip on the header.
const HEADER_TIP := "Drag to move. Double-click to put back."
## Size of the header icon, pixels.
const HEADER_ICON_SIZE := 16

## Names this card in the remembered positions; subclasses set it.
var card_id := ""
## Remembered choices (ui/preferences.gd or anything with the same methods); null keeps none.
var prefs: RefCounted
## Where the user left the card (canvas pixels), or Vector2.INF to use the default place.
var user_position := Vector2.INF
## Where inside the card the drag took hold, or Vector2.INF while not dragging.
var _grab := Vector2.INF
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
	header.mouse_filter = Control.MOUSE_FILTER_STOP
	header.mouse_default_cursor_shape = Control.CURSOR_MOVE
	header.tooltip_text = HEADER_TIP
	header.gui_input.connect(_on_header_input)
	column.add_child(header)
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	# Keep the scroll bar's room even when it is hidden, so content that grows past the
	# window never narrows the card's text and moves its buttons (U-21, L-14).
	scroll.vertical_scroll_mode = ScrollContainer.SCROLL_MODE_RESERVE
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
	place()


## Where the card sits when the user has not moved it. Subclasses override this.
func default_position(_canvas: Vector2) -> Vector2:
	return Vector2(CardLayout.MARGIN, CardLayout.MARGIN)


## Puts the card at the user's remembered place, or its default, inside the canvas.
func place() -> void:
	var parent := get_parent() as Control
	if parent == null:
		return
	var wanted := user_position if user_position != Vector2.INF else default_position(parent.size)
	position = CardLayout.clamp_to_canvas(wanted, size, parent.size)


## Loads the remembered place from the preferences (none: the default stays).
func restore_position() -> void:
	var stored: Variant = prefs.get_value(Preferences.KEY_CARD_POSITIONS, {}) if prefs != null else {}
	user_position = CardLayout.decode(stored.get(card_id)) if stored is Dictionary else Vector2.INF
	place()


## Starts a drag with the mouse at `mouse` (global pixels).
func begin_drag(mouse: Vector2) -> void:
	_grab = mouse - global_position


## Whether a drag is in progress.
func dragging() -> bool:
	return _grab != Vector2.INF


## Moves the card so it follows the mouse at `mouse` (global pixels), inside the canvas.
func drag_to(mouse: Vector2) -> void:
	var parent := get_parent() as Control
	if not dragging() or parent == null:
		return
	user_position = CardLayout.clamp_to_canvas(mouse - _grab - parent.global_position, size, parent.size)
	position = user_position


## Ends a drag and remembers where the card was left.
func end_drag() -> void:
	if dragging():
		_grab = Vector2.INF
		_remember(user_position)


## Forgets the user's place so the card returns to its default.
func reset_position() -> void:
	user_position = Vector2.INF
	_remember(Vector2.INF)
	place()


## Stores (or, for INF, drops) this card's place in the preferences and saves.
func _remember(at: Vector2) -> void:
	if prefs == null or card_id == "":
		return
	var stored: Variant = prefs.get_value(Preferences.KEY_CARD_POSITIONS, {})
	var all: Dictionary = (stored as Dictionary).duplicate() if stored is Dictionary else {}
	if at == Vector2.INF:
		all.erase(card_id)
	else:
		all[card_id] = CardLayout.encode(at)
	prefs.put_value(Preferences.KEY_CARD_POSITIONS, all)
	prefs.save_file()


## Header mouse input: press and drag moves the card, release drops it, a double-click resets it.
func _on_header_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT:
		if event.double_click:
			reset_position()
		elif event.pressed:
			begin_drag(event.global_position)
		else:
			end_drag()
	elif event is InputEventMouseMotion and dragging():
		drag_to(event.global_position)
