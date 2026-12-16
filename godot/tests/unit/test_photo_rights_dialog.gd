## Unit tests for ui/photo_rights_dialog.gd.
extends "res://tests/unit_test.gd"

const PhotoRightsDialog := preload("res://ui/photo_rights_dialog.gd")


func test_the_notice_is_the_cores_wording_word_for_word() -> void:
	var dialog: ConfirmationDialog = add(PhotoRightsDialog.new())
	check(dialog.notice.text == TrackSession.photo_rights_notice(), "notice text")
	check(dialog.notice.text.begins_with("By uploading a photo, you confirm"), "starts")
	check(dialog.notice.text.ends_with("rights of any third party."), "ends")
	check(dialog.notice.get_parent() == dialog, "label in dialog")


func test_the_buttons_say_what_they_do() -> void:
	var dialog: ConfirmationDialog = add(PhotoRightsDialog.new())
	check(dialog.title == PhotoRightsDialog.TITLE_TEXT, "title")
	check(dialog.ok_button_text == PhotoRightsDialog.ACCEPT_TEXT, "accept")
	check(dialog.cancel_button_text == PhotoRightsDialog.DECLINE_TEXT, "cancel")


func test_ask_opens_the_dialog_and_only_accepting_confirms() -> void:
	var dialog: ConfirmationDialog = add(PhotoRightsDialog.new())
	var accepted := []
	dialog.confirmed.connect(func() -> void: accepted.append(true))
	dialog.ask()
	check(dialog.visible, "not shown")
	dialog.hide()
	check(accepted.is_empty(), "hiding is not accepting")
	dialog.ask()
	dialog.get_ok_button().pressed.emit()
	check(accepted.size() == 1, "accept did not confirm")
