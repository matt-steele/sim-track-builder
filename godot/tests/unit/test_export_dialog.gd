## Unit tests for ui/shell/export_dialog.gd.
extends "res://tests/unit_test.gd"

const ExportDialog := preload("res://ui/shell/export_dialog.gd")
const ExportPanel := preload("res://ui/export_panel.gd")
const BlenderStatus := preload("res://ui/shell/blender_status.gd")
const ExportPresets := preload("res://ui/shell/export_presets.gd")
const PolishRequest := preload("res://ui/shell/polish_request.gd")


## Counts what the dialog sends.
class Catcher extends RefCounted:
	var requests: Array = []

	func on_request(request: RefCounted) -> void:
		requests.append(request)


## A dialog bound to a real export panel, whose folder is `/tmp/out`.
func _dialog() -> ConfirmationDialog:
	var dialog: ConfirmationDialog = add(ExportDialog.new())
	var panel: VBoxContainer = add(ExportPanel.new())
	panel.setup(TrackSession.new())
	dialog.bind_panel(panel)
	panel.out_dir.text = "/tmp/out"
	dialog.refresh()
	return dialog


func test_binding_moves_the_destination_into_the_dialog() -> void:
	var dialog := _dialog()
	check(dialog.destination_slot.is_ancestor_of(dialog.panel.track_id), "id")
	check(dialog.destination_slot.is_ancestor_of(dialog.panel.out_dir), "folder")
	check(not dialog.panel.is_ancestor_of(dialog.panel.out_dir), "folder left on the card")


func test_choosing_a_preset_ticks_its_outputs() -> void:
	var dialog := _dialog()
	dialog.select_preset(ExportPresets.EVERYTHING)
	check(dialog.format_boxes["kn5"].button_pressed and dialog.format_boxes["stbg"].button_pressed, "everything")
	check(dialog.preset_id() == ExportPresets.EVERYTHING, "preset")
	dialog.select_preset(ExportPresets.QUICK_AC)
	check(not dialog.format_boxes["kn5"].button_pressed and dialog.preset_id() == ExportPresets.QUICK_AC, "quick")


func test_the_chooser_ticks_outputs_and_ticking_moves_the_chooser() -> void:
	var dialog := _dialog()
	dialog.preset_choice.item_selected.emit(ExportPresets.PRESETS.find_custom(func(p: Dictionary) -> bool: return p["id"] == ExportPresets.FORMULA_LIBRE))
	check(dialog.format_boxes["stbg"].button_pressed and not dialog.format_boxes["kn5"].button_pressed, "chooser ticks")
	dialog.format_boxes["kn5"].button_pressed = true
	check(dialog.preset_id() == ExportPresets.EVERYTHING, "ticking found everything")
	dialog.format_boxes["stbg"].button_pressed = false
	dialog.format_boxes["kn5"].button_pressed = false
	check(dialog.preset_id() == ExportPresets.CUSTOM, "nothing ticked is custom")


func test_choosing_custom_keeps_the_ticks() -> void:
	var dialog := _dialog()
	dialog.select_preset(ExportPresets.AC_POLISHED)
	dialog.preset_choice.item_selected.emit(dialog.preset_choice.item_count - 1)
	check(dialog.format_boxes["kn5"].button_pressed and dialog.preset_id() == ExportPresets.CUSTOM, "custom kept the tick")
	dialog.select_preset(ExportPresets.CUSTOM, ["stbg"])
	check(dialog.format_boxes["stbg"].button_pressed and not dialog.format_boxes["kn5"].button_pressed, "custom formats")


func test_export_is_off_until_something_to_write_and_a_folder_exist() -> void:
	var dialog := _dialog()
	dialog.select_preset(ExportPresets.CUSTOM, [])
	check(dialog.get_ok_button().disabled and dialog.hint.text == PolishRequest.NO_FORMAT_TEXT, "no format")
	dialog.select_preset(ExportPresets.AC_POLISHED)
	check(not dialog.get_ok_button().disabled and not dialog.hint.visible, "ready")
	dialog.panel.out_dir.text = ""
	dialog.refresh()
	check(dialog.get_ok_button().disabled and dialog.hint.text == PolishRequest.NO_FOLDER_TEXT, "no folder")


func test_choosing_a_folder_turns_export_back_on_without_touching_a_tick_box() -> void:
	var dialog := _dialog()
	dialog.select_preset(ExportPresets.AC_POLISHED)
	dialog.panel.set_folder("")
	check(dialog.get_ok_button().disabled, "no folder, Export off")
	dialog.panel.dialog.dir_selected.emit("/tmp/out")
	check(not dialog.get_ok_button().disabled, "Export stayed grey after choosing a folder")
	dialog.panel.out_dir.text_changed.emit("")
	check(dialog.get_ok_button().disabled == dialog.current_request().folder.is_empty(), "typing refreshes too")


func test_a_quick_preset_needs_no_format() -> void:
	var dialog := _dialog()
	dialog.select_preset(ExportPresets.QUICK_AC)
	check(not dialog.get_ok_button().disabled, "quick blocked")
	var request: RefCounted = dialog.current_request()
	check(request.quick and request.preset == ExportPresets.QUICK_AC and request.folder == "/tmp/out", "request")


func test_a_wrong_track_id_turns_export_off() -> void:
	var dialog := _dialog()
	dialog.select_preset(ExportPresets.QUICK_AC)
	dialog.panel.track_id.text = "Bad Id"
	dialog.panel.check_id()
	check(dialog.get_ok_button().disabled, "export left on")
	dialog.panel.use_suggested_id()
	check(not dialog.get_ok_button().disabled, "export stayed off")


func test_live_re_export_is_offered_for_quick_ac_only() -> void:
	var dialog := _dialog()
	dialog.select_preset(ExportPresets.QUICK_AC)
	check(dialog.panel.live.visible, "live hidden for quick")
	dialog.panel.live.button_pressed = true
	dialog.select_preset(ExportPresets.EVERYTHING)
	check(not dialog.panel.live.visible and not dialog.panel.live.button_pressed, "live kept for blender")


func test_the_note_says_what_the_preset_does() -> void:
	var dialog := _dialog()
	dialog.select_preset(ExportPresets.QUICK_AC)
	check(dialog.note.text == ExportDialog.QUICK_NOTE, "quick note")
	dialog.select_preset(ExportPresets.BLENDER_PACKET)
	check(dialog.note.text == ExportDialog.PACKET_NOTE, "packet note")
	dialog.select_preset(ExportPresets.EVERYTHING)
	check(dialog.note.text == ExportDialog.POLISHED_NOTE, "polished note")


func test_the_request_carries_both_formats_and_the_folder() -> void:
	var dialog := _dialog()
	dialog.select_preset(ExportPresets.EVERYTHING)
	var request: RefCounted = dialog.current_request()
	check(request.formats == PolishRequest.FORMATS and request.folder == "/tmp/out" and not request.quick, "request")


func test_the_request_has_no_folder_before_a_panel_is_bound() -> void:
	var dialog: ConfirmationDialog = add(ExportDialog.new())
	check(dialog.current_request().folder == "", "folder")


func test_the_preview_exe_option_is_a_disabled_placeholder() -> void:
	var dialog := _dialog()
	check(dialog.preview_box.disabled and not dialog.current_request().preview_exe, "preview")


func test_confirming_sends_only_a_ready_request() -> void:
	var dialog := _dialog()
	var catcher := Catcher.new()
	dialog.requested.connect(catcher.on_request)
	dialog.select_preset(ExportPresets.CUSTOM, [])
	dialog._on_confirmed()
	check(catcher.requests.is_empty(), "sent an empty request")
	dialog.select_preset(ExportPresets.FORMULA_LIBRE)
	dialog._on_confirmed()
	check(catcher.requests.size() == 1 and catcher.requests[0].wants(PolishRequest.FORMAT_STBG), "not sent")
	dialog.panel.track_id.text = "Bad Id"
	dialog.panel.check_id()
	dialog._on_confirmed()
	check(catcher.requests.size() == 1, "sent with a wrong id")


func test_open_with_chooses_the_preset_and_shows_the_dialog() -> void:
	var dialog := _dialog()
	dialog.open_with(ExportPresets.CUSTOM, ["kn5"])
	check(dialog.visible and dialog.format_boxes["kn5"].button_pressed and dialog.preset_id() == ExportPresets.CUSTOM, "open")
	check(dialog.size.y < 700, "dialog height %s" % dialog.size.y)
	dialog.hide()


func test_the_dialog_is_sized_to_its_content_so_its_buttons_stay_in_view() -> void:
	var dialog: ConfirmationDialog = add(ExportDialog.new())
	check(dialog.hint.custom_minimum_size.x == ExportDialog.TEXT_WIDTH, "hint wraps at a width")
	check(dialog.get_contents_minimum_size().y < 700.0, "content is not tall: %s" % dialog.get_contents_minimum_size())


## Stands in for the status reader: one status, and counts of what was asked.
class StubReader:
	extends RefCounted
	signal changed
	var status: RefCounted
	var installs := 0
	var cancels := 0

	func read() -> RefCounted:
		return status

	func install() -> bool:
		installs += 1
		return true

	func cancel() -> void:
		cancels += 1


## A Blender status in `state`, downloadable.
func _blender(state: int) -> RefCounted:
	var status: RefCounted = BlenderStatus.new()
	status.state = state
	status.pinned_version = "5.2.6"
	status.series = "5.2"
	status.downloadable = true
	return status


## A ready-to-export AC polished dialog whose Blender is in `state`.
func _with_blender(state: int) -> Array:
	var dialog := _dialog()
	var reader := StubReader.new()
	reader.status = _blender(state)
	dialog.bind_blender(reader)
	dialog.select_preset(ExportPresets.AC_POLISHED)
	return [dialog, reader]


func test_the_strip_shows_for_polished_presets_only() -> void:
	var made := _with_blender(BlenderStatus.State.READY)
	var dialog: ConfirmationDialog = made[0]
	check(dialog.strip.visible, "polished shows it")
	dialog.select_preset(ExportPresets.QUICK_AC)
	check(not dialog.strip.visible and not dialog.quick_instead.visible, "quick hides it")


func test_export_is_off_until_blender_is_ready() -> void:
	var made := _with_blender(BlenderStatus.State.NOT_INSTALLED)
	var dialog: ConfirmationDialog = made[0]
	check(dialog.get_ok_button().disabled and not dialog.blender_ok, "missing blender")
	check(dialog.strip.button.visible and dialog.quick_instead.visible, "fix and fallback offered")
	var catcher := Catcher.new()
	dialog.requested.connect(catcher.on_request)
	dialog._on_confirmed()
	check(catcher.requests.is_empty(), "nothing sent")
	made[1].status = _blender(BlenderStatus.State.READY)
	made[1].changed.emit()
	check(not dialog.get_ok_button().disabled and not dialog.quick_instead.visible, "ready now")


func test_a_wrong_series_also_stops_the_run() -> void:
	var made := _with_blender(BlenderStatus.State.WRONG_SERIES)
	check(made[0].get_ok_button().disabled, "wrong series refused before starting")


func test_the_strip_button_downloads_or_cancels() -> void:
	var made := _with_blender(BlenderStatus.State.NOT_INSTALLED)
	made[0].strip.button.pressed.emit()
	check(made[1].installs == 1, "download")
	made[1].status = _blender(BlenderStatus.State.DOWNLOADING)
	made[1].changed.emit()
	made[0].strip.button.pressed.emit()
	check(made[1].cancels == 1, "cancel")


func test_quick_instead_chooses_the_quick_preset() -> void:
	var made := _with_blender(BlenderStatus.State.NOT_INSTALLED)
	made[0].quick_instead.pressed.emit()
	check(made[0].preset_id() == ExportPresets.QUICK_AC and not made[0].get_ok_button().disabled, "quick chosen")
	made[0]._on_custom_action("other")
	check(made[0].preset_id() == ExportPresets.QUICK_AC, "other actions ignored")
