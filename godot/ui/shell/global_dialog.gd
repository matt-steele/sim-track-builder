## The look and memory shared by every global (app-wide) dialog: Preferences, Export
## settings, the file dialogs, Keyboard shortcuts and About. One instance wraps one
## dialog. It gives the dialog the global look (its own title-bar colour, plus a dimmed
## backdrop behind it (the dialogs are modal already), so it is never mistaken for a tool card), opens it where the
## user last left it (the title bar already drags it) and remembers where it was
## closed. Floating tool cards use ui/shell/floating_card.gd instead.
extends RefCounted

const EditorTheme := preload("res://ui/editor_theme.gd")
const CardLayout := preload("res://ui/shell/card_layout.gd")
const Preferences := preload("res://ui/preferences.gd")

## Room kept for the title bar, which sits above an embedded dialog's own size, pixels.
const TITLE_ALLOWANCE := 40

## The dialog being looked after.
var dialog: Window
## Names this dialog in the remembered positions.
var dialog_id: String
## Remembered choices (ui/preferences.gd or anything with the same methods); null keeps none.
var prefs: RefCounted
## Dims everything behind the dialog while it is open.
var backdrop := ColorRect.new()


## Wraps `target` (remembered under `id`), applying the global look. The wrapper stays
## alive as long as the dialog does, through the signal connections.
func _init(target: Window, id: String, preferences: RefCounted) -> void:
	dialog = target
	dialog_id = id
	prefs = preferences
	dialog.theme_type_variation = EditorTheme.GLOBAL_DIALOG_VARIATION
	backdrop.color = EditorTheme.COLOUR_BACKDROP
	backdrop.mouse_filter = Control.MOUSE_FILTER_STOP
	backdrop.set_anchors_preset(Control.PRESET_FULL_RECT)
	backdrop.visible = false
	dialog.visibility_changed.connect(_on_visibility_changed)
	dialog.tree_exiting.connect(_release_backdrop)


## Where a dialog of `size` opens: its remembered `stored` place pulled inside `canvas`,
## or an empty rectangle (size zero) when nothing valid is remembered, which means
## "centre it".
static func target_rect(stored: Variant, size: Vector2i, canvas: Vector2) -> Rect2i:
	var at := CardLayout.decode(stored)
	if at == Vector2.INF:
		return Rect2i()
	var placed := CardLayout.clamp_to_canvas(at, Vector2(size), canvas)
	return Rect2i(Vector2i(placed), size)


## `size` shrunk so a dialog, its title bar and `CardLayout.MARGIN` on every side fit in
## `canvas`: a tall dialog in a small window then shows all its buttons (its content
## scrolls instead). Never larger than `size`, and never below `CardLayout.MARGIN`.
static func fit_size(size: Vector2i, canvas: Vector2) -> Vector2i:
	# Step 1: the room left once the margins and the title bar are taken off.
	var room := canvas - Vector2(CardLayout.MARGIN * 2, CardLayout.MARGIN * 2 + TITLE_ALLOWANCE)
	# Step 2: keep the smaller of the wanted size and that room.
	return Vector2i(mini(size.x, maxi(CardLayout.MARGIN, int(room.x))), mini(size.y, maxi(CardLayout.MARGIN, int(room.y))))


## Shows the dialog where it was last left, or centred the first time. It is made to fit
## the window first (`fit_size`).
func show() -> void:
	dialog.size = fit_size(dialog.size, _canvas_size())
	var rect := target_rect(_stored(), dialog.size, _canvas_size())
	if rect.size == Vector2i.ZERO:
		if dialog is FileDialog:
			(dialog as FileDialog).popup_file_dialog()
		else:
			dialog.popup_centered()
	else:
		dialog.popup(rect)


## Saves the dialog's current place (called as it closes).
func remember() -> void:
	if prefs == null or dialog_id == "":
		return
	var stored: Variant = prefs.get_value(Preferences.KEY_DIALOG_POSITIONS, {})
	var all: Dictionary = (stored as Dictionary).duplicate() if stored is Dictionary else {}
	all[dialog_id] = CardLayout.encode(Vector2(dialog.position))
	prefs.put_value(Preferences.KEY_DIALOG_POSITIONS, all)
	prefs.save_file()


## The place stored for this dialog (a decoded-later value), or null.
func _stored() -> Variant:
	var all: Variant = prefs.get_value(Preferences.KEY_DIALOG_POSITIONS, {}) if prefs != null else {}
	return all.get(dialog_id) if all is Dictionary else null


## The size of the area the dialog may sit in: the window it belongs to.
func _canvas_size() -> Vector2:
	var host := dialog.get_parent()
	return Vector2(host.get_window().size) if host != null and host.get_window() != null else Vector2(dialog.size)


## Dims the window behind the dialog while it shows, and remembers its place when it closes.
func _on_visibility_changed() -> void:
	if dialog.visible:
		var host := dialog.get_tree().root if dialog.is_inside_tree() else null
		if host != null and backdrop.get_parent() != host:
			host.add_child(backdrop)
		backdrop.visible = true
	else:
		backdrop.visible = false
		remember()


## Frees the backdrop with the dialog, so nothing is left behind in the window. Freeing
## is queued: the window may be busy removing children as the dialog leaves.
func _release_backdrop() -> void:
	if is_instance_valid(backdrop):
		backdrop.queue_free()


## Frees a backdrop that never reached the window (the dialog was never shown), which
## nothing else would free; one in the window goes with the dialog (`_release_backdrop`).
func _notification(what: int) -> void:
	if what == NOTIFICATION_PREDELETE and is_instance_valid(backdrop) and backdrop.get_parent() == null:
		backdrop.free()
