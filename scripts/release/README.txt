Sim Track Builder @VERSION@ (@PLATFORM@)
========================================

A track authoring tool for Formula Libre. Tracks export in the AC1 (Assetto Corsa)
format and also drive in Assetto Corsa itself.

Start the app
  Windows:        double-click run.bat
  Linux / macOS:  run ./run.sh from this folder

  These are unsigned test builds. If macOS refuses to open them, run
  `xattr -dr com.apple.quarantine .` in this folder first. On Windows choose
  "More info" then "Run anyway" if SmartScreen warns you. The setup .exe, .dmg and
  AppImage downloads are easier: see docs/TESTING-THE-APP.md in the repository.

Polished export (File > Polished export...)
  Needs Blender 5.2 (free, blender.org). If none is found, the first polished export downloads
  and sets up the pinned Blender itself (about 300 MB, one time, internet needed; Intel Macs
  must install Blender and set STB_BLENDER). Otherwise the app finds it in the usual install folder
  (C:\Program Files\Blender Foundation\Blender 5.2\blender.exe). If yours is elsewhere, set
  the STB_BLENDER environment variable to the full path of blender.exe before starting the app.

Command-line tools (in tools/)
  stb-export     exports a track without the app, e.g.
                   tools/stb-export layout --file my.stbtrack --out tracks --id my_track
  stb-validate   checks an exported track folder, e.g.
                   tools/stb-validate tracks/my_track
  Run either with --help for every option.

Folders
  godot-app/   the Godot @GODOT@ runtime the app runs on
  project/     the app itself, with its Rust extension in project/bin
  blender_plus/ the Blender scripts the polished export runs
  tools/       the command-line exporter and validator
  LICENSES/    licences of the software included here

Copyright (c) 2026 Matt Steele. All rights reserved. See LICENSE and LICENSES/.
