## Unit tests for ui/editor_theme.gd.
extends "res://tests/unit_test.gd"

const EditorTheme := preload("res://ui/editor_theme.gd")


func test_box_has_radius_padding_and_optional_border() -> void:
	var plain := EditorTheme.box(Color.RED, 5, Color.TRANSPARENT, 3, 4)
	check(plain.bg_color == Color.RED and plain.corner_radius_top_left == 5, "fill or radius")
	check(plain.border_width_left == 0, "unexpected border")
	check(plain.content_margin_left == 3.0 and plain.content_margin_top == 4.0, "padding")
	var outlined := EditorTheme.box(Color.RED, 5, Color.BLUE)
	check(outlined.border_width_top == 1 and outlined.border_color == Color.BLUE, "border")


func test_build_sets_the_default_font_size() -> void:
	check(EditorTheme.build().default_font_size == EditorTheme.FONT_SIZE, "font size")


func test_build_defines_the_variations() -> void:
	var theme := EditorTheme.build()
	for variation in [EditorTheme.CARD_VARIATION, EditorTheme.PRIMARY_VARIATION,
			EditorTheme.HEADING_VARIATION, EditorTheme.TITLE_VARIATION]:
		check(theme.get_type_variation_base(variation) != &"", "no base for %s" % variation)
	check(theme.has_stylebox("panel", EditorTheme.CARD_VARIATION), "card style")
	check(theme.get_font_size("font_size", EditorTheme.TITLE_VARIATION) == EditorTheme.FONT_SIZE_TITLE, "title")


func test_global_dialogs_have_their_own_accent_outlined_look() -> void:
	var theme := EditorTheme.build()
	var global_box: StyleBoxFlat = theme.get_stylebox("panel", EditorTheme.GLOBAL_DIALOG_VARIATION)
	var plain_box: StyleBoxFlat = theme.get_stylebox("panel", "AcceptDialog")
	check(global_box.border_color == EditorTheme.COLOUR_ACCENT, "accent outline")
	check(global_box.border_width_left == EditorTheme.BORDER_GLOBAL_DIALOG, "outline width")
	check(plain_box.border_color != EditorTheme.COLOUR_ACCENT, "plain dialogs must differ")
	check(theme.get_color("title_color", EditorTheme.GLOBAL_DIALOG_VARIATION) == EditorTheme.COLOUR_ACCENT, "title")


func test_buttons_have_every_state_and_the_primary_uses_the_accent() -> void:
	var theme := EditorTheme.build()
	for state in ["normal", "hover", "pressed", "disabled"]:
		check(theme.has_stylebox(state, "Button"), "button %s" % state)
	var primary: StyleBoxFlat = theme.get_stylebox("normal", EditorTheme.PRIMARY_VARIATION)
	check(primary.bg_color == EditorTheme.COLOUR_ACCENT, "primary colour")


func test_inputs_and_sliders_are_styled() -> void:
	var theme := EditorTheme.build()
	check(theme.has_stylebox("normal", "LineEdit") and theme.has_stylebox("focus", "LineEdit"), "line edit")
	check(theme.has_stylebox("slider", "HSlider") and theme.has_stylebox("grabber_area", "HSlider"), "slider")
	check(theme.has_stylebox("selected", "ItemList"), "list selection")


func test_grabber_icon_is_a_filled_circle() -> void:
	var icon := EditorTheme._grabber_icon(Color.WHITE)
	var image := icon.get_image()
	check(image.get_width() == EditorTheme.SLIDER_GRABBER, "size")
	var middle := EditorTheme.SLIDER_GRABBER / 2
	check(image.get_pixel(middle, middle) == Color.WHITE, "centre not filled")
	check(image.get_pixel(0, 0).a == 0.0, "corner not transparent")


func test_menus_and_dialogs_are_styled() -> void:
	var theme := EditorTheme.build()
	check(theme.has_stylebox("panel", "PopupMenu") and theme.has_stylebox("hover", "PopupMenu"), "popup menu")
	for state in ["normal", "hover", "pressed"]:
		check(theme.has_stylebox(state, "MenuBar"), "menu bar " + state)
	check(theme.has_stylebox("panel", "AcceptDialog") and theme.has_stylebox("embedded_border", "Window"), "dialogs")
	check(theme.get_color("font_pressed_color", "Button") == Color.WHITE, "pressed toggles")
	check(theme.get_type_variation_base(EditorTheme.ICON_VARIATION) == &"Button", "icon buttons")
	check(theme.has_stylebox("pressed", EditorTheme.ICON_VARIATION), "icon pressed look")


func test_floating_cards_have_a_shadow_and_padding() -> void:
	var style := EditorTheme.floating(7)
	check(style.shadow_size == EditorTheme.SHADOW_SIZE and style.content_margin_left == 7, "floating look")
