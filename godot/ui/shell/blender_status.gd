## What the Export dialog knows about Blender before a run (TP-141 phase 2): one read-only
## value that both the Export dialog's status strip and Preferences > Export draw, so they can
## never disagree and tests need no Blender. A reader (blender_status_reader.gd) makes it.
extends RefCounted

## Where the state stands. READY can run; NOT_INSTALLED and WRONG_SERIES can be fixed by the
## download; DOWNLOADING is the download running; UNAVAILABLE cannot be fixed from here.
enum State { READY, NOT_INSTALLED, WRONG_SERIES, DOWNLOADING, UNAVAILABLE }

## Where a found Blender came from, for the detail line.
const SOURCE_OWN := "installed by Sim Track Builder"
const SOURCE_ENV := "set by STB_BLENDER"
const SOURCE_SYSTEM := "found on this computer"
## Heading texts. `%s` is the version.
const READY_TEXT := "Blender %s ready"
const READY_UNKNOWN_TEXT := "Blender ready (version not read)"
const MISSING_TEXT := "Blender not installed"
const WRONG_TEXT := "Found Blender %s"
const DOWNLOADING_TEXT := "Downloading Blender"
const UNAVAILABLE_TEXT := "Blender cannot be set up here"
## Detail texts. `%s` is the series, the pinned version or the source.
const NEEDS_TEXT := "Polished export needs Blender %s.x."
const WRONG_DETAIL_TEXT := "This build needs Blender %s.x (%s)."
const ENV_KEPT_TEXT := "Point STB_BLENDER at a Blender %s.x, or unset it so the downloaded one is used."
## Button texts. `%s` is the pinned version, then the size.
const DOWNLOAD_TEXT := "Download Blender %s (%s)"
const BESIDE_TEXT := "Install Blender %s beside it"
const CANCEL_TEXT := "Cancel download"
## Size shown on the download button; the archive is 300 to 380 MB depending on the system.
const DOWNLOAD_SIZE_TEXT := "about 350 MB"

## The state.
var state := State.UNAVAILABLE
## The version found or being installed ("" when unknown).
var version := ""
## The program found ("" when none).
var path := ""
## Where it came from (one of the SOURCE_ texts, or "").
var source := ""
## The pinned series and version this build needs ("" when the pins were not found).
var series := ""
var pinned_version := ""
## Whether the download can fix the state here.
var downloadable := false
## Why the state cannot be fixed (UNAVAILABLE), the line the download is on (DOWNLOADING), or
## why the last download failed (NOT_INSTALLED).
var message := ""
## Share of the download done, 0 to 1.
var fraction := 0.0


## The first two numbers of `version` ("5.2.6" gives "5.2"), or "" when there are none.
static func series_of(version_text: String) -> String:
	var parts := version_text.strip_edges().split(".")
	return "" if parts.size() < 2 else "%s.%s" % [parts[0], parts[1]]


## The version in the output of `blender --version` ("Blender 5.2.6 ..." gives "5.2.6"), or "".
static func parse_version(output: String) -> String:
	var found := RegEx.create_from_string("Blender\\s+(\\d+\\.\\d+(?:\\.\\d+)?)").search(output)
	return "" if found == null else found.get_string(1)


## Whether Export may run with this Blender.
func is_ready() -> bool:
	return state == State.READY


## Whether the strip should offer the download button (including installing beside).
func offers_download() -> bool:
	return downloadable and (state == State.NOT_INSTALLED or state == State.WRONG_SERIES)


## The strip's heading.
func headline() -> String:
	match state:
		State.READY:
			return READY_TEXT % version if not version.is_empty() else READY_UNKNOWN_TEXT
		State.NOT_INSTALLED:
			return MISSING_TEXT
		State.WRONG_SERIES:
			return WRONG_TEXT % version
		State.DOWNLOADING:
			return DOWNLOADING_TEXT
	return UNAVAILABLE_TEXT


## The strip's second line: where Blender came from, what is needed, or why it cannot be set up.
func detail() -> String:
	match state:
		State.READY:
			return source
		State.NOT_INSTALLED:
			return message if not message.is_empty() else NEEDS_TEXT % series
		State.WRONG_SERIES:
			return WRONG_DETAIL_TEXT % [series, source] if downloadable else ENV_KEPT_TEXT % series
		State.DOWNLOADING:
			return message
	return message


## The strip button's text: download, install beside, cancel, or "" when there is no action.
func action_text() -> String:
	if state == State.DOWNLOADING:
		return CANCEL_TEXT
	if not offers_download():
		return ""
	if state == State.WRONG_SERIES:
		return BESIDE_TEXT % series
	return DOWNLOAD_TEXT % [pinned_version, DOWNLOAD_SIZE_TEXT]
