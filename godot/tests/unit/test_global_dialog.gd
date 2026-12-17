## Unit tests for ui/shell/global_dialog.gd: the global look, the dimmed backdrop and
## the remembered place of app-wide dialogs.
extends "res://tests/unit_test.gd"

const GlobalDialog := preload("res://ui/shell/global_dialog.gd")
const EditorTheme := preload("res://ui/editor_theme.gd")
const CardLayout := preload("res://ui/shell/card_layout.gd")
const Preferences := preload("res://ui/preferences.gd")

## Size used for the dialogs under test, pixels.
const SIZE := Vector2i(300, 200)


## A dialog in the live tree, wrapped with preferences in a temporary file.
func _wrapped(id := "demo", with_prefs := true) -> Array:
	var dialog := AcceptDialog.new()
	dialog.size = SIZE
	add(dialog)
	var prefs: RefCounted = null
	if with_prefs:
		prefs = Preferences.new("user://test-global-dialog.cfg")
		prefs.load_file()
	return [dialog, GlobalDialog.new(dialog, id, prefs), prefs]


func test_the_global_look_is_applied() -> void:
	var made := _wrapped()
	check(made[0].theme_type_variation == EditorTheme.GLOBAL_DIALOG_VARIATION, "variation")
	check(made[0].exclusive, "not modal")


func test_target_rect_clamps_a_stored_place_into_the_canvas() -> void:
	var rect := GlobalDialog.target_rect(CardLayout.encode(Vector2(5000, 5000)), SIZE, Vector2(800, 600))
	check(rect.size == SIZE, "size")
	check(rect.end.x <= 800 and rect.end.y <= 600, "off canvas %s" % rect)
	var kept := GlobalDialog.target_rect(CardLayout.encode(Vector2(100, 80)), SIZE, Vector2(800, 600))
	check(kept.position == Vector2i(100, 80), "moved %s" % kept)


func test_fit_size_shrinks_a_dialog_taller_than_the_window() -> void:
	var fitted := GlobalDialog.fit_size(Vector2i(440, 720), Vector2(1280, 720))
	check(fitted.x == 440, "width kept %s" % fitted)
	check(fitted.y + GlobalDialog.TITLE_ALLOWANCE + CardLayout.MARGIN * 2 <= 720, "height %s" % fitted)


func test_fit_size_keeps_a_dialog_that_already_fits() -> void:
	check(GlobalDialog.fit_size(SIZE, Vector2(1280, 720)) == SIZE, "changed")
	check(GlobalDialog.fit_size(Vector2i(900, 200), Vector2(400, 720)).x < 400, "narrow window")
	check(GlobalDialog.fit_size(SIZE, Vector2(10, 10)).x >= CardLayout.MARGIN, "floor")


func test_show_fits_a_tall_dialog_into_a_small_window() -> void:
	tree.root.size = Vector2i(1280, 720)
	var made := _wrapped("tall")
	made[0].size = Vector2i(440, 720)
	made[1].show()
	check(made[0].size.y <= 720 - GlobalDialog.TITLE_ALLOWANCE, "not fitted %s" % made[0].size)
	made[0].hide()


func test_target_rect_is_empty_without_a_valid_stored_place() -> void:
	check(GlobalDialog.target_rect(null, SIZE, Vector2(800, 600)).size == Vector2i.ZERO, "null")
	check(GlobalDialog.target_rect({"x": "a"}, SIZE, Vector2(800, 600)).size == Vector2i.ZERO, "bad")


func test_remember_stores_the_place_and_show_reopens_there() -> void:
	tree.root.size = Vector2i(1200, 900)
	var made := _wrapped("moved")
	made[0].position = Vector2i(120, 90)
	made[1].remember()
	var stored: Dictionary = made[2].get_value(Preferences.KEY_DIALOG_POSITIONS, {})
	check(CardLayout.decode(stored.get("moved")) == Vector2(120, 90), "not stored %s" % stored)
	var again := _wrapped("moved")
	again[1].show()
	check(again[0].visible and again[0].position == Vector2i(120, 90), "reopened at %s" % again[0].position)
	again[0].hide()


func test_show_without_a_remembered_place_centres_the_dialog() -> void:
	var dialog := AcceptDialog.new()
	dialog.size = SIZE
	add(dialog)
	var handle := GlobalDialog.new(dialog, "fresh-%d" % Time.get_ticks_usec(), Preferences.new("user://test-global-fresh.cfg"))
	handle.show()
	check(dialog.visible, "not shown")
	dialog.hide()


func test_show_without_preferences_still_opens() -> void:
	var made := _wrapped("none", false)
	made[1].show()
	check(made[0].visible, "not shown")
	made[0].hide()
	made[1].remember()


func test_backdrop_dims_while_the_dialog_is_open() -> void:
	var made := _wrapped("dim")
	var handle: RefCounted = made[1]
	check(not handle.backdrop.visible, "dim before show")
	handle.show()
	check(handle.backdrop.visible and handle.backdrop.get_parent() == tree.root, "no dim")
	made[0].hide()
	check(not handle.backdrop.visible, "dim after hide")


func test_a_file_dialog_opens_through_its_own_popup() -> void:
	var dialog := FileDialog.new()
	add(dialog)
	var handle := GlobalDialog.new(dialog, "files-%d" % Time.get_ticks_usec(), Preferences.new("user://test-global-files.cfg"))
	handle.show()
	check(dialog.visible, "file dialog not shown")
	dialog.hide()


func test_the_backdrop_is_freed_with_the_dialog() -> void:
	var made := _wrapped("gone")
	made[1].show()
	var backdrop: ColorRect = made[1].backdrop
	made[0].get_parent().remove_child(made[0])
	await tree.process_frame
	check(not is_instance_valid(backdrop), "backdrop left behind")
	made[0].free()


func test_a_backdrop_that_was_never_shown_is_freed_with_the_wrapper() -> void:
	var made := _wrapped("never-shown")
	var backdrop: ColorRect = made[1].backdrop
	made[0].free()
	made.clear()
	check(not is_instance_valid(backdrop), "unused backdrop left behind")
