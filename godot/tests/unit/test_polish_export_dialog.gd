## Unit tests for ui/shell/polish_export_dialog.gd.
extends "res://tests/unit_test.gd"

const PolishExportDialog := preload("res://ui/shell/polish_export_dialog.gd")
const PolishRequest := preload("res://ui/shell/polish_request.gd")


## Counts what the dialog sends.
class Catcher extends RefCounted:
	var requests: Array = []
	var quick := 0

	func on_request(request: RefCounted) -> void:
		requests.append(request)

	func on_quick() -> void:
		quick += 1


func _dialog() -> ConfirmationDialog:
	var dialog: ConfirmationDialog = add(PolishExportDialog.new())
	return dialog


func test_export_is_off_until_a_format_and_a_folder_are_chosen() -> void:
	var dialog := _dialog()
	check(dialog.get_ok_button().disabled and dialog.hint.visible, "starts ready")
	dialog.format_boxes[PolishRequest.FORMAT_KN5].button_pressed = true
	check(dialog.hint.text == PolishRequest.NO_FOLDER_TEXT, "folder hint")
	dialog.set_folder("/tmp/out")
	check(not dialog.get_ok_button().disabled and not dialog.hint.visible, "still off")


func test_the_request_carries_both_formats_and_the_folder() -> void:
	var dialog := _dialog()
	dialog.open_with("/tmp/out", [PolishRequest.FORMAT_KN5, PolishRequest.FORMAT_STBG])
	var request: RefCounted = dialog.current_request()
	check(request.formats == PolishRequest.FORMATS and request.folder == "/tmp/out", "request")
	dialog.hide()


func test_the_preview_exe_option_is_a_disabled_placeholder() -> void:
	var dialog := _dialog()
	check(dialog.preview_box.disabled and not dialog.current_request().preview_exe, "preview")


func test_confirming_sends_only_a_ready_request() -> void:
	var dialog := _dialog()
	var catcher := Catcher.new()
	dialog.requested.connect(catcher.on_request)
	dialog._on_confirmed()
	check(catcher.requests.is_empty(), "sent an empty request")
	dialog.format_boxes[PolishRequest.FORMAT_STBG].button_pressed = true
	dialog.set_folder("/tmp/out")
	dialog._on_confirmed()
	check(catcher.requests.size() == 1 and catcher.requests[0].wants(PolishRequest.FORMAT_STBG), "not sent")


func test_the_quick_button_closes_and_asks_for_the_quick_export() -> void:
	var dialog := _dialog()
	var catcher := Catcher.new()
	dialog.quick_export_requested.connect(catcher.on_quick)
	dialog.quick_button.pressed.emit()
	check(catcher.quick == 1 and not dialog.visible, "quick")


func test_the_dialog_is_sized_to_its_content_so_its_buttons_stay_in_view() -> void:
	var dialog: ConfirmationDialog = add(PolishExportDialog.new())
	check(dialog.hint.custom_minimum_size.x == PolishExportDialog.TEXT_WIDTH, "hint wraps at a width")
	check(dialog.get_contents_minimum_size().y < 600.0, "content is not tall: %s" % dialog.get_contents_minimum_size())
	dialog.open_with("", [])
	check(dialog.size.y < 600, "dialog height %s" % dialog.size.y)
