## The editor's look ("Calm Cards"): a dark slate theme with rounded cards, a blue
## accent and generous spacing. Everything visual lives here as named constants, so
## restyling the editor means editing this one file. Built in code (no .tres) so
## the values stay reviewable and testable.
extends RefCounted

## Surfaces, darkest to lightest.
const COLOUR_CANVAS := Color("10131a")
const COLOUR_SIDEBAR := Color("191d24")
const COLOUR_CARD := Color("1f242d")
const COLOUR_CONTROL := Color("14171c")
const COLOUR_CONTROL_HOVER := Color("222833")
const COLOUR_BORDER := Color("2a303b")
const COLOUR_CONTROL_BORDER := Color("303846")
## Text.
const COLOUR_TEXT := Color("dfe5ee")
const COLOUR_TEXT_MUTED := Color("7f8aa0")
const COLOUR_TEXT_DISABLED := Color("566073")
## Accent (selection, primary actions, slider fill) and error.
const COLOUR_ACCENT := Color("4c8dff")
const COLOUR_SELECTION := Color("2a3a58")
const COLOUR_ERROR := Color(1.0, 0.55, 0.5)
const COLOUR_WARNING := Color(1.0, 0.75, 0.35)

## Corner radius of cards and controls, pixels.
const RADIUS_CARD := 12
const RADIUS_CONTROL := 8
## Padding inside a card, and between cards or fields, pixels.
const PADDING_CARD := 16
const SPACING_SECTION := 16
const SPACING_FIELD := 14
## Padding inside a control (button, input), pixels.
const PADDING_CONTROL_X := 12
const PADDING_CONTROL_Y := 8
## Font sizes, pixels.
const FONT_SIZE := 14
const FONT_SIZE_TITLE := 18
const FONT_SIZE_HEADING := 11
## Thickness of a slider's track and the size of its grabber, pixels.
const SLIDER_TRACK := 5
const SLIDER_GRABBER := 14
## Shadow under floating cards (dock, tool card, inspector, view column), so they read over a busy map.
const SHADOW_SIZE := 12
const COLOUR_SHADOW := Color(0, 0, 0, 0.45)
## Padding inside a drop-down menu, pixels.
const PADDING_MENU := 5
## Vertical gap between list rows, pixels.
const LIST_SEPARATION := 4
## Theme type variation for a card (PanelContainer).
const CARD_VARIATION := &"Card"
## Theme type variation for the primary action button.
const PRIMARY_VARIATION := &"PrimaryButton"
## Theme type variation for icon-only buttons (view column, tool dock): no fill until
## hovered, and an accent-tinted fill while on.
const ICON_VARIATION := &"IconButton"
## Padding inside an icon button, pixels.
const PADDING_ICON := 7
## Theme type variation for small section headings.
const HEADING_VARIATION := &"SectionHeading"
## Theme type variation for global (app-wide) dialogs, which look unlike tool cards.
const GLOBAL_DIALOG_VARIATION := &"GlobalDialog"
## Dim laid over the window behind an open global dialog.
const COLOUR_BACKDROP := Color(0.03, 0.04, 0.07, 0.55)
## Outline of a global dialog and its title bar, pixels.
const BORDER_GLOBAL_DIALOG := 2
## Theme type variation for the main window title.
const TITLE_VARIATION := &"WindowTitle"


## Builds the whole theme.
static func build() -> Theme:
	var theme := Theme.new()
	theme.default_font_size = FONT_SIZE
	_add_labels(theme)
	_add_buttons(theme)
	_add_inputs(theme)
	_add_sliders(theme)
	_add_lists(theme)
	_add_cards(theme)
	_add_menus(theme)
	return theme


## A rounded rectangle style; `border` of 0 means no outline.
static func box(fill: Color, radius: int, border := Color.TRANSPARENT, pad_x := 0, pad_y := 0) -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = fill
	style.set_corner_radius_all(radius)
	if border.a > 0.0:
		style.set_border_width_all(1)
		style.border_color = border
	style.content_margin_left = pad_x
	style.content_margin_right = pad_x
	style.content_margin_top = pad_y
	style.content_margin_bottom = pad_y
	return style


## A card that floats over the map: the card look plus a soft shadow.
static func floating(pad: int) -> StyleBoxFlat:
	var style := box(COLOUR_CARD, RADIUS_CARD, COLOUR_BORDER, pad, pad)
	style.shadow_size = SHADOW_SIZE
	style.shadow_color = COLOUR_SHADOW
	return style


## Plain text, the window title and the small-caps section headings.
static func _add_labels(theme: Theme) -> void:
	theme.set_color("font_color", "Label", COLOUR_TEXT)
	theme.set_type_variation(TITLE_VARIATION, "Label")
	theme.set_font_size("font_size", TITLE_VARIATION, FONT_SIZE_TITLE)
	theme.set_type_variation(HEADING_VARIATION, "Label")
	theme.set_font_size("font_size", HEADING_VARIATION, FONT_SIZE_HEADING)
	theme.set_color("font_color", HEADING_VARIATION, COLOUR_TEXT_MUTED)


## Buttons, menu buttons and check boxes.
static func _add_buttons(theme: Theme) -> void:
	for type in ["Button", "MenuButton", "OptionButton"]:
		_style_button(theme, type, COLOUR_CONTROL_HOVER, COLOUR_CONTROL_BORDER)
	_style_button(theme, PRIMARY_VARIATION, COLOUR_ACCENT, COLOUR_ACCENT, "Button")
	theme.set_color("font_color", PRIMARY_VARIATION, Color.WHITE)
	theme.set_color("font_hover_color", PRIMARY_VARIATION, Color.WHITE)
	theme.set_color("font_pressed_color", PRIMARY_VARIATION, Color.WHITE)
	theme.set_type_variation(ICON_VARIATION, "Button")
	theme.set_stylebox("normal", ICON_VARIATION, box(Color.TRANSPARENT, RADIUS_CONTROL, Color.TRANSPARENT, PADDING_ICON, PADDING_ICON))
	theme.set_stylebox("hover", ICON_VARIATION, box(COLOUR_CONTROL_HOVER, RADIUS_CONTROL, Color.TRANSPARENT, PADDING_ICON, PADDING_ICON))
	theme.set_stylebox("pressed", ICON_VARIATION, box(COLOUR_SELECTION, RADIUS_CONTROL, Color.TRANSPARENT, PADDING_ICON, PADDING_ICON))
	theme.set_stylebox("hover_pressed", ICON_VARIATION, box(COLOUR_SELECTION, RADIUS_CONTROL, Color.TRANSPARENT, PADDING_ICON, PADDING_ICON))
	theme.set_color("icon_normal_color", ICON_VARIATION, COLOUR_TEXT_MUTED)
	theme.set_color("icon_hover_color", ICON_VARIATION, Color.WHITE)
	theme.set_color("icon_pressed_color", ICON_VARIATION, COLOUR_ACCENT.lightened(0.3))
	theme.set_color("icon_hover_pressed_color", ICON_VARIATION, COLOUR_ACCENT.lightened(0.3))
	for type in ["CheckBox", "CheckButton"]:
		theme.set_color("font_color", type, COLOUR_TEXT)
		theme.set_constant("h_separation", type, PADDING_CONTROL_X)


## Gives `type` normal, hover, pressed and disabled looks; `base` is its parent type for variations.
static func _style_button(theme: Theme, type: StringName, fill: Color, border: Color, base := "") -> void:
	if base != "":
		theme.set_type_variation(type, base)
	var hover := fill.lightened(0.1)
	theme.set_stylebox("normal", type, box(fill, RADIUS_CONTROL, border, PADDING_CONTROL_X, PADDING_CONTROL_Y))
	theme.set_stylebox("hover", type, box(hover, RADIUS_CONTROL, border, PADDING_CONTROL_X, PADDING_CONTROL_Y))
	# Pressed also marks a toggle that is on (a chosen view, the chosen units), so it takes the accent.
	theme.set_stylebox("pressed", type, box(COLOUR_SELECTION, RADIUS_CONTROL, COLOUR_ACCENT, PADDING_CONTROL_X, PADDING_CONTROL_Y))
	theme.set_color("font_pressed_color", type, Color.WHITE)
	theme.set_stylebox("disabled", type, box(COLOUR_CONTROL, RADIUS_CONTROL, COLOUR_BORDER, PADDING_CONTROL_X, PADDING_CONTROL_Y))
	theme.set_color("font_disabled_color", type, COLOUR_TEXT_DISABLED)
	theme.set_color("font_color", type, COLOUR_TEXT)


## Text boxes and number boxes: a darker well with a thin outline.
static func _add_inputs(theme: Theme) -> void:
	var well := box(COLOUR_CONTROL, RADIUS_CONTROL, COLOUR_CONTROL_BORDER, PADDING_CONTROL_X, PADDING_CONTROL_Y)
	theme.set_stylebox("normal", "LineEdit", well)
	theme.set_stylebox("focus", "LineEdit", box(COLOUR_CONTROL, RADIUS_CONTROL, COLOUR_ACCENT, PADDING_CONTROL_X, PADDING_CONTROL_Y))
	theme.set_color("font_color", "LineEdit", COLOUR_TEXT)
	theme.set_stylebox("up_background", "SpinBox", well)


## Slider: thin track, accent fill up to the grabber.
static func _add_sliders(theme: Theme) -> void:
	var track := box(COLOUR_CONTROL_BORDER, SLIDER_TRACK, Color.TRANSPARENT)
	track.content_margin_top = SLIDER_TRACK / 2.0
	track.content_margin_bottom = SLIDER_TRACK / 2.0
	theme.set_stylebox("slider", "HSlider", track)
	theme.set_stylebox("grabber_area", "HSlider", box(COLOUR_ACCENT, SLIDER_TRACK))
	theme.set_stylebox("grabber_area_highlight", "HSlider", box(COLOUR_ACCENT.lightened(0.15), SLIDER_TRACK))
	var grabber := _grabber_icon(Color.WHITE)
	theme.set_icon("grabber", "HSlider", grabber)
	theme.set_icon("grabber_highlight", "HSlider", _grabber_icon(COLOUR_ACCENT.lightened(0.4)))
	theme.set_icon("grabber_disabled", "HSlider", grabber)


## A round slider handle drawn into a small image.
static func _grabber_icon(colour: Color) -> ImageTexture:
	var image := Image.create(SLIDER_GRABBER, SLIDER_GRABBER, false, Image.FORMAT_RGBA8)
	var centre := (SLIDER_GRABBER - 1) / 2.0
	for y in SLIDER_GRABBER:
		for x in SLIDER_GRABBER:
			var inside := Vector2(x, y).distance_to(Vector2(centre, centre)) <= SLIDER_GRABBER / 2.0 - 0.5
			image.set_pixel(x, y, colour if inside else Color.TRANSPARENT)
	return ImageTexture.create_from_image(image)


## The element list: no outline, a rounded accent-tinted selection.
static func _add_lists(theme: Theme) -> void:
	theme.set_stylebox("panel", "ItemList", box(Color.TRANSPARENT, 0))
	theme.set_stylebox("selected", "ItemList", box(COLOUR_SELECTION, RADIUS_CONTROL))
	theme.set_stylebox("selected_focus", "ItemList", box(COLOUR_SELECTION, RADIUS_CONTROL))
	theme.set_stylebox("hovered", "ItemList", box(COLOUR_CONTROL_HOVER, RADIUS_CONTROL))
	theme.set_constant("v_separation", "ItemList", LIST_SEPARATION)
	theme.set_color("font_color", "ItemList", COLOUR_TEXT_MUTED)
	theme.set_color("font_selected_color", "ItemList", Color.WHITE)


## The card container that groups each panel.
static func _add_cards(theme: Theme) -> void:
	theme.set_type_variation(CARD_VARIATION, "PanelContainer")
	theme.set_stylebox("panel", CARD_VARIATION, box(COLOUR_CARD, RADIUS_CARD, COLOUR_BORDER, PADDING_CARD, PADDING_CARD))


## The menu bar, its drop-down menus and dialogs: dark rounded panels like the cards,
## with the accent-tinted selection the lists use.
static func _add_menus(theme: Theme) -> void:
	theme.set_stylebox("panel", "PopupMenu", box(COLOUR_SIDEBAR, RADIUS_CONTROL, COLOUR_CONTROL_BORDER, PADDING_MENU, PADDING_MENU))
	theme.set_stylebox("hover", "PopupMenu", box(COLOUR_SELECTION, RADIUS_CONTROL - 2))
	theme.set_color("font_color", "PopupMenu", COLOUR_TEXT)
	theme.set_color("font_hover_color", "PopupMenu", Color.WHITE)
	theme.set_color("font_disabled_color", "PopupMenu", COLOUR_TEXT_DISABLED)
	theme.set_color("font_accelerator_color", "PopupMenu", COLOUR_TEXT_MUTED)
	theme.set_constant("v_separation", "PopupMenu", PADDING_MENU * 2)
	theme.set_constant("h_separation", "PopupMenu", PADDING_CONTROL_X)
	for state in ["normal", "hover", "pressed"]:
		var fill := Color.TRANSPARENT if state == "normal" else COLOUR_CONTROL_HOVER
		theme.set_stylebox(state, "MenuBar", box(fill, RADIUS_CONTROL - 2, Color.TRANSPARENT, PADDING_MENU * 2, PADDING_MENU))
	theme.set_color("font_color", "MenuBar", COLOUR_TEXT)
	theme.set_color("font_hover_color", "MenuBar", Color.WHITE)
	theme.set_color("font_pressed_color", "MenuBar", Color.WHITE)
	var dialog := box(COLOUR_SIDEBAR, RADIUS_CARD, COLOUR_CONTROL_BORDER, PADDING_CARD, PADDING_CARD)
	theme.set_stylebox("panel", "AcceptDialog", dialog)
	theme.set_stylebox("embedded_border", "Window", dialog)
	theme.set_stylebox("embedded_unfocused_border", "Window", dialog)
	theme.set_color("title_color", "Window", COLOUR_TEXT)
	_add_global_dialog(theme, dialog)


## The global dialog look: the dialog panel with an accent outline and accent title text.
## Tool cards keep the plain dark border, so the two are told apart at a glance.
static func _add_global_dialog(theme: Theme, base: StyleBoxFlat) -> void:
	theme.set_type_variation(GLOBAL_DIALOG_VARIATION, "AcceptDialog")
	var framed: StyleBoxFlat = base.duplicate()
	framed.set_border_width_all(BORDER_GLOBAL_DIALOG)
	framed.border_color = COLOUR_ACCENT
	for item in ["panel", "embedded_border", "embedded_unfocused_border"]:
		theme.set_stylebox(item, GLOBAL_DIALOG_VARIATION, framed)
	theme.set_color("title_color", GLOBAL_DIALOG_VARIATION, COLOUR_ACCENT)
