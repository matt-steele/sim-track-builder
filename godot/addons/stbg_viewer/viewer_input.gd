## Registers the .stbg viewer's keyboard actions (STBG-23) so the camera reads them by name
## and no key is hard-coded where it is used.
extends RefCounted

## Action name to the key that triggers it.
const KEYS := {
	&"viewer_forward": KEY_W,
	&"viewer_back": KEY_S,
	&"viewer_left": KEY_A,
	&"viewer_right": KEY_D,
	&"viewer_up": KEY_E,
	&"viewer_down": KEY_Q,
	&"viewer_fast": KEY_SHIFT,
	&"viewer_slow": KEY_CTRL,
}


## Adds every action in `KEYS` to the input map (safe to call twice). Returns how many were added.
static func register() -> int:
	var added := 0
	for action: StringName in KEYS:
		# Skip an action already there so a second call changes nothing.
		if InputMap.has_action(action):
			continue
		InputMap.add_action(action)
		var key := InputEventKey.new()
		key.physical_keycode = KEYS[action]
		InputMap.action_add_event(action, key)
		added += 1
	return added
