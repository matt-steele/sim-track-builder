## The selected decor item's card in the inspector (T-047, T-267, T-269): what it stands in
## for, where it is, its turn and size, whether Auto-place may replace it, and for a sign
## its text and colours with a live preview. The selection itself lives in the Decor card.
## Names and ranges come from the core (NFR-18).
extends "res://ui/panel.gd"

const UnitSpin := preload("res://ui/unit_spin.gd")
const SignPreview := preload("res://ui/sign_preview.gd")
const GlobalDialog := preload("res://ui/shell/global_dialog.gd")

## Words shown in the card.
const TITLE_TEXT := "Item %d"
const LOCK_TEXT := "Locked (Auto-place leaves it alone)"
const ORIGIN_AUTO_TEXT := "Made by Auto-place"
const ORIGIN_HAND_TEXT := "Placed by hand"
## Width of a colour button, pixels.
const SWATCH_WIDTH := 48.0
const SIGN_TEXT_LABEL := "Sign text"
const SIGN_INK_LABEL := "Lettering"
const SIGN_PAPER_LABEL := "Background"
const IMAGE_TEXT := "Use a picture..."
const IMAGE_CLEAR_TEXT := "Use lettering"
const IMAGE_SHOWN_TEXT := "Showing the picture %s. Its lettering below returns when you use lettering again."
const IMAGE_FILTER_TEXT := "%s ; Pictures"
const IMAGE_HEIGHT := 96.0
const WHERE_TEXT := "At %.0f m %s, %.0f m %s"
const HINT_TEXT := "A plain stand-in. Its kind is the tag the Blender polish stage reads to build a detailed model in its place. Turn is clockwise on the map; width runs along the front. Cars collide with it unless you switch that off. Drag it on the map to move it. Delete removes it."
## Each number's label, whether it is a length (shown in the user's units) and its step,
## by the core's name (TrackSession.structure_field_names()).
const FIELDS := {
	"rotationDeg": {"label": "Turn (°)", "length": false, "step": 1.0},
	"widthM": {"label": "Width", "length": true, "step": 0.1},
	"depthM": {"label": "Depth", "length": true, "step": 0.1},
	"heightM": {"label": "Height", "length": true, "step": 0.1},
}

var title := Label.new()
var where_label := Label.new()
var kind_picker := OptionButton.new()
## Number name to its box.
var spins := {}
## Whether cars collide with the structure.
var collides_box := CheckBox.new()
## Whether the structure stands on the road surface (a bridge deck, the pit road).
var on_road_box := CheckBox.new()
## Whether Auto-place must leave the item alone.
var locked_box := CheckBox.new()
var origin_label := Label.new()
## The sign section: its text, colours and live preview. Shown only for a sign.
var sign_box := VBoxContainer.new()
var sign_text := LineEdit.new()
var ink_button := ColorPickerButton.new()
var paper_button := ColorPickerButton.new()
var sign_preview: Control = SignPreview.new()
## The picture a hoarding or banner shows, its file name, and the buttons that set it.
var image_label := Label.new()
var image_rect := TextureRect.new()
var image_button := Button.new()
var image_clear_button := Button.new()
var image_dialog := FileDialog.new()
## The global look of the picture file dialog.
var image_place: RefCounted = GlobalDialog.new(image_dialog, "sign_image_file", null)
var remove_button := Button.new()
var hint := Label.new()
## The Structures card that holds the selection; set before `setup`.
var structure_panel: VBoxContainer


func _build() -> void:
	title.theme_type_variation = EditorTheme.HEADING_VARIATION
	add_child(title)
	add_child(where_label)
	for label: String in TrackSession.structure_kind_labels():
		kind_picker.add_item(label)
	kind_picker.item_selected.connect(set_kind)
	add_child(kind_picker)
	for field: String in TrackSession.structure_field_names():
		add_child(_field_row(field))
	collides_box.text = "Cars collide with it"
	collides_box.toggled.connect(set_collides)
	add_child(collides_box)
	on_road_box.text = "Stands on the road or bridge deck"
	on_road_box.toggled.connect(set_on_road)
	add_child(on_road_box)
	locked_box.text = LOCK_TEXT
	locked_box.toggled.connect(set_locked)
	add_child(locked_box)
	add_child(origin_label)
	_build_sign_box()
	add_child(sign_box)
	remove_button.text = "Remove item"
	remove_button.pressed.connect(func() -> void: structure_panel.remove_selected())
	add_child(remove_button)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## Builds the sign section: text box, the two colours and the preview.
func _build_sign_box() -> void:
	var label := Label.new()
	label.text = SIGN_TEXT_LABEL
	sign_box.add_child(label)
	sign_text.max_length = TrackSession.sign_max_chars()
	sign_text.text_changed.connect(func(_text: String) -> void: set_face())
	sign_box.add_child(sign_text)
	for pair: Array in [[SIGN_INK_LABEL, ink_button], [SIGN_PAPER_LABEL, paper_button]]:
		var row := HBoxContainer.new()
		var name_label := Label.new()
		name_label.text = pair[0]
		name_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		row.add_child(name_label)
		var button: ColorPickerButton = pair[1]
		button.custom_minimum_size = Vector2(SWATCH_WIDTH, 0.0)
		button.edit_alpha = false
		button.color_changed.connect(func(_c: Color) -> void: set_face())
		row.add_child(button)
		sign_box.add_child(row)
	sign_box.add_child(sign_preview)
	_build_image_controls()


## Builds the picture controls of the sign section: what is shown, and the buttons and
## file dialog that set it. They show only for a hoarding or banner.
func _build_image_controls() -> void:
	image_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	sign_box.add_child(image_label)
	image_rect.custom_minimum_size = Vector2(0.0, IMAGE_HEIGHT)
	image_rect.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	image_rect.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	sign_box.add_child(image_rect)
	image_button.text = IMAGE_TEXT
	image_button.pressed.connect(image_place.show)
	sign_box.add_child(image_button)
	image_clear_button.text = IMAGE_CLEAR_TEXT
	image_clear_button.pressed.connect(clear_image)
	sign_box.add_child(image_clear_button)
	image_dialog.file_mode = FileDialog.FILE_MODE_OPEN_FILE
	image_dialog.access = FileDialog.ACCESS_FILESYSTEM
	var extensions := PackedStringArray()
	for extension: String in TrackSession.sign_image_extensions():
		extensions.append("*." + extension)
	image_dialog.filters = PackedStringArray([IMAGE_FILTER_TEXT % ", ".join(extensions)])
	image_dialog.file_selected.connect(set_image)
	add_child(image_dialog)


## Makes the selected sign show the picture file at `path`.
func set_image(path: String) -> bool:
	return report(session.set_sign_image_file(structure_id(), path))


## Takes the picture off the selected sign, which shows its lettering again.
func clear_image() -> bool:
	return report(session.clear_sign_image(structure_id()))


## Shows the picture controls for `structure` (a TrackSession.structures() entry): only a
## hoarding or banner has them, and the picture replaces the lettering preview.
func _show_image(structure: Dictionary) -> void:
	var can: bool = structure.get("canShowImage", false)
	var shown: String = structure.get("image", "")
	image_button.visible = can
	image_clear_button.visible = can and shown != ""
	image_label.visible = shown != ""
	image_rect.visible = shown != ""
	sign_preview.visible = shown == ""
	if shown == "":
		image_rect.texture = null
		return
	image_label.text = IMAGE_SHOWN_TEXT % shown
	var picture := Image.new()
	if picture.load_png_from_buffer(session.sign_image_png(structure["id"])) == OK:
		image_rect.texture = ImageTexture.create_from_image(picture)


## The number box row for `field`, with the core's range.
func _field_row(field: String) -> HBoxContainer:
	var info: Dictionary = FIELDS.get(field, {"label": field, "length": false, "step": 1.0})
	var range_of: Vector2 = TrackSession.structure_field_range(field)
	var spin: SpinBox
	if info["length"]:
		spin = UnitSpin.new()
		spin.set_metric_range(range_of.x, range_of.y, info["step"])
		spin.metric_changed.connect(func(v: float) -> void: set_number(field, v))
	else:
		spin = SpinBox.new()
		spin.min_value = range_of.x
		spin.max_value = range_of.y
		spin.step = info["step"]
		spin.value_changed.connect(func(v: float) -> void: set_number(field, v))
	spins[field] = spin
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = info["label"]
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(label)
	row.add_child(spin)
	return row


## The selected structure's id, or empty.
func structure_id() -> String:
	return structure_panel.selected_structure


## Sets number `field` of the selected structure.
func set_number(field: String, value: float) -> bool:
	return report(session.set_structure_number(structure_id(), field, value))


## Changes the selected structure to the kind at picker index `index`.
func set_kind(index: int) -> bool:
	return report(session.set_structure_kind(structure_id(), TrackSession.structure_kind_names()[index]))


## Sets the selected sign's text and colours from the boxes. Text that cannot be drawn
## is refused with the reason, and the sign keeps what it said.
func set_face() -> bool:
	if not TrackSession.sign_text_ok(sign_text.text):
		return report("Sign text may use only letters, digits, space, - . and /")
	return report(session.set_structure_face(structure_id(), sign_text.text, _hex(ink_button.color), _hex(paper_button.color)))


## Locks or unlocks the selected item against Auto-place.
func set_locked(on: bool) -> bool:
	return report(session.set_structure_locked(structure_id(), on))


## `colour` as `#rrggbb`.
static func _hex(colour: Color) -> String:
	return "#" + colour.to_html(false)


## Sets whether cars collide with the selected structure.
func set_collides(on: bool) -> bool:
	return report(session.set_structure_collides(structure_id(), on))


## Sets whether the selected structure stands on the road surface, a bridge deck or the
## pit road, instead of the lowest ground under it.
func set_on_road(on: bool) -> bool:
	return report(session.set_structure_on_road(structure_id(), on))


func refresh() -> void:
	# Shown only while a structure is selected.
	var structure: Dictionary = structure_panel.selected_view(session.structures())
	visible = not structure.is_empty()
	if structure.is_empty():
		return
	title.text = TITLE_TEXT % structure["number"]
	where_label.text = where_text(structure["at"])
	kind_picker.select(TrackSession.structure_kind_names().find(structure["kind"]))
	collides_box.set_pressed_no_signal(structure["collides"])
	# A custom model keeps its mesh and is drawn only, so it has no kind or collision to set.
	var custom: bool = structure["kind"] == "custom"
	kind_picker.visible = not custom
	collides_box.visible = not custom
	on_road_box.set_pressed_no_signal(structure["onRoad"])
	locked_box.set_pressed_no_signal(structure["locked"])
	origin_label.text = ORIGIN_AUTO_TEXT if structure["origin"] == "auto" else ORIGIN_HAND_TEXT
	_show_face(structure.get("face", {}))
	_show_image(structure)
	for field: String in spins:
		var spin: SpinBox = spins[field]
		if spin.has_method("show_metric"):
			spin.show_metric(structure[field])
		else:
			spin.set_value_no_signal(structure[field])


## Shows the sign section for `face` ({text, ink, paper}), or hides it for an item with none.
## The text box is only rewritten when it differs, so typing keeps its caret.
func _show_face(face: Dictionary) -> void:
	sign_box.visible = not face.is_empty()
	if face.is_empty():
		return
	if sign_text.text != face["text"]:
		sign_text.text = face["text"]
	ink_button.color = Color.html(face["ink"])
	paper_button.color = Color.html(face["paper"])
	sign_preview.show_face(face["text"], face["ink"], face["paper"])


## Where map position `at` is, in words: metres east or west, and south or north (map Y is south).
static func where_text(at: Vector2) -> String:
	var east_west := "east" if at.x >= 0.0 else "west"
	var south_north := "south" if at.y >= 0.0 else "north"
	return Units.convert_text(WHERE_TEXT % [absf(at.x), east_west, absf(at.y), south_north])
