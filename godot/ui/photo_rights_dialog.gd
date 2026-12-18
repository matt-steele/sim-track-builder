## The notice a user accepts before adding a photo (T-210): they confirm they own the
## photo or have the rights to use it. The wording comes from the core, word for word
## (NFR-18); the photo is only chosen once they press the accept button. The button sits
## below the text and is the only way out: there is no close (X) button, no Cancel and
## Escape does nothing.
extends AcceptDialog

const GlobalDialog := preload("res://ui/shell/global_dialog.gd")

## Words shown in the dialog.
const TITLE_TEXT := "Photo rights"
const ACCEPT_TEXT := "I confirm"
## Size of the dialog, pixels.
const DIALOG_SIZE := Vector2i(520, 220)
## Width the notice wraps at, pixels, so the text is tall rather than wide and the button stays in view.
const NOTICE_WIDTH := 480.0
## Theme icons that draw the title bar's close (X) button; blanked so none shows.
const CLOSE_ICONS: Array[String] = ["close", "close_pressed"]

var notice := Label.new()
## The global look and remembered place of the dialog.
var place: RefCounted = GlobalDialog.new(self, "photo_rights", null)


func _init() -> void:
	title = TITLE_TEXT
	ok_button_text = ACCEPT_TEXT
	# Step 1: accepting is the only way out (no X, no Escape).
	dialog_close_on_escape = false
	for icon_name in CLOSE_ICONS:
		add_theme_icon_override(icon_name, PlaceholderTexture2D.new())
	canceled.connect(_on_dismissed)
	size = DIALOG_SIZE
	notice.text = TrackSession.photo_rights_notice()
	notice.custom_minimum_size.x = NOTICE_WIDTH
	notice.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(notice)


## Asks the user to accept the notice; `confirmed` fires if they do.
func ask() -> void:
	place.show()


## Brings the dialog straight back if it was dismissed any way but the accept button
## (for example the window manager's own close), since it cannot be declined.
func _on_dismissed() -> void:
	ask.call_deferred()
