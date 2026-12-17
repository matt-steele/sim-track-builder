# Dev tooling: tester installers (T-245 T-246 T-247 T-248)

**Done when:** One tag (or a manual run) builds an unsigned installer for Windows (setup .exe), macOS (.dmg) and Linux (AppImage), each named with its version and showing it in the app, with a tester README covering Gatekeeper and SmartScreen.

**Status:** in review (PR stack below; update with numbers)

## What exists now

- `release.yml` (T-008) already built one archive per platform on a tag. It now also builds
  each platform's installer from that archive (`scripts/release/make-installer.sh`,
  `scripts/lib/installer.sh`, templates in `scripts/release/installer/`), checks it
  (`check-installer.sh`: install or open, start the installed app headless) and attaches it.
- Signing hooks: `STB_SIGN_WINDOWS_CMD`, `STB_MACOS_SIGN_IDENTITY`, `STB_SIGN_MACOS_CMD`,
  `STB_SIGN_LINUX_CMD`. All unset, so builds are unsigned. See `docs/RELEASING.md`.
- Testers: `docs/TESTING-THE-APP.md` (SmartScreen, Gatekeeper, AppImage steps).
- Help > About shows "Version x.y.z".

## Follow-ups

- Matt: add signing (Windows certificate, Apple Developer ID and notarisation) when ready.
- Pin the AppImage runtime (see `decisions/release.md`); a real app icon (.ico, .icns, .png).
- Windows and macOS installers are first exercised by CI; look at the first dispatch run.
