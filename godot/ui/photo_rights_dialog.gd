## The notice a user accepts before adding a photo (T-210): they confirm they own the
## photo or have the rights to use it. The wording comes from the core, word for word
## (NFR-18); the photo is only chosen once they press the accept button.
extends ConfirmationDialog

const GlobalDialog := preload("res://ui/shell/global_dialog.gd")

## Words shown in the dialog.
const TITLE_TEXT := "Photo rights"
const ACCEPT_TEXT := "I confirm"
const DECLINE_TEXT := "Cancel"
## Size of the dialog, pixels.
const DIALOG_SIZE := Vector2i(520, 220)

var notice := Label.new()
## The global look and remembered place of the dialog.
var place: RefCounted = GlobalDialog.new(self, "photo_rights", null)


func _init() -> void:
	title = TITLE_TEXT
	ok_button_text = ACCEPT_TEXT
	cancel_button_text = DECLINE_TEXT
	size = DIALOG_SIZE
	notice.text = TrackSession.photo_rights_notice()
	notice.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(notice)


## Asks the user to accept the notice; `confirmed` fires if they do.
func ask() -> void:
	place.show()
