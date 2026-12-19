# Export: download Blender on first polished export (TP-144)

**Done when:** The first File > Polished export on a computer without Blender downloads the pinned Blender 5.2.6, checks its checksum, installs it in the per-user data folder with progress and cancel, then runs the export; later exports reuse it; STB_BLENDER still overrides; offline gives a clear error

**Status:** merged (PR #478)

## What exists now

Polished export no longer needs Blender installed (TP-144, Matt 19 Dec).

- Lookup order in `polish_tools.gd`: `STB_BLENDER`, fixed system installs, then the editor's own
  install. `needs_install()` is true when none exists but a pin fits this computer.
- `polish_pipeline_runner.gd` runs the packet, then (if needed) `blender_installer.gd`, then Blender.
  Progress: packet 0 to 0.1, download and unpack 0.1 to 0.6, build the rest. Cancel stops the download.
- `blender_pins.gd` reads `blender_plus/scripts/blender/pins.env` (version, base URL, SHA-256 for
  Windows, Linux, macOS arm64; the last two were added here from download.blender.org).
- `blender_downloader.gd` streams to disk with `HTTPRequest`; `blender_extractor.gd` unpacks with
  `tar` or `hdiutil` and `ditto` on a worker thread. The install goes to
  `<OS.get_data_dir()>/SimTrackBuilder/blender/<version>/`, built in `.partial` and renamed, so a
  failed or cancelled install leaves nothing. A wrong checksum deletes the download.
- Offline gives "Could not download Blender. Check the internet connection..." and the quick AC
  export stays available. Not verified on a real network download from the editor yet: Matt's
  machines (Windows and macOS unpack paths) need a supervised test.

## Follow-ups

- Matt to try File > Polished export on a machine without Blender (Windows first).
- Intel Macs have no Blender 5.2 build; they must set `STB_BLENDER`.
- The SHA-256 of the ~300 MB archive runs on the main thread and may freeze the editor for a few seconds; move it into the unpack thread.
