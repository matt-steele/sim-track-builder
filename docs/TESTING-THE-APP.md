# Installing Sim Track Builder (testers)

You have one of these files from the Releases page. Pick the one for your computer.

| Your computer | Download | Needs |
| --- | --- | --- |
| Windows 10 or 11 | `sim-track-builder-<version>-windows-setup.exe` | nothing; no administrator rights |
| macOS 11 or newer (Apple Silicon or Intel) | `sim-track-builder-<version>-macos.dmg` | nothing |
| Linux (64-bit x86) | `sim-track-builder-<version>-linux-x86_64.AppImage` | nothing |

Each release also has a plain `.zip` or `.tar.gz` of the same app (unpack it and run
`run.bat` or `run.sh`), and `SHA256SUMS.txt` if you want to check your download.

**These test builds are not signed yet.** Windows and macOS will warn you the first time.
That is expected. The steps below get past the warning for this app only.

## Windows (SmartScreen)

1. Run the setup file. Windows shows **"Windows protected your PC"**.
2. Click **More info**, then **Run anyway**.
3. Finish the installer. It installs for your user only, into
   `%LOCALAPPDATA%\Programs\Sim Track Builder`, and adds a Start menu entry.
4. To remove it: Settings > Apps > Installed apps > Sim Track Builder > Uninstall.

If your browser says it "blocked" the download, keep it (Edge: the three dots, **Keep**,
then **Keep anyway**).

## macOS (Gatekeeper)

1. Open the `.dmg` and drag **Sim Track Builder** onto **Applications**.
2. The first time, do not double-click it. **Right-click (or Control-click) the app and
   choose Open**, then **Open** again in the dialog.
3. If macOS only offers "Move to Bin": open **System Settings > Privacy & Security**,
   scroll to the message about "Sim Track Builder", and click **Open Anyway**.
4. Still blocked? In Terminal run
   `xattr -dr com.apple.quarantine "/Applications/Sim Track Builder.app"` and try again.

You only need to do this once per version you download.

## Linux (AppImage)

1. Make the file runnable: right-click > Properties > Permissions > "Allow executing as a
   program", or in a terminal `chmod +x sim-track-builder-*.AppImage`.
2. Double-click it, or run it from a terminal.
3. If it will not start and says it needs FUSE, run it with
   `./sim-track-builder-*.AppImage --appimage-extract-and-run`, or install FUSE 2
   (`sudo apt install libfuse2` on Ubuntu and Debian).

Once it runs, the [user guide](user-guide/README.md) takes you from a new track to an export.

## Which version am I running?

**Help > About** in the app shows the version, and the version is also in the installer's
file name. Please quote it when you report something.

## Reporting a problem

Say the version, what you did, what you expected, and what happened. Attach the track file
(`.stbtrack`) if it is about one track, and a screenshot if it is about how something looks.
