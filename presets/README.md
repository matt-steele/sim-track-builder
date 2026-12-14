# Presets

Built-in tracks that ship with the app (TRK-6).

## Track presets

Every `.stbtrack` file in `tracks/` appears under **☰ > Presets** in the app and opens in one tap, offline too. They are listed in file name order, so a number prefix such as `03-` sets the order.

To add or change one:

1. Build the track in the app.
2. Name it in **Track saves**, then tap **Export track**. The browser downloads a `.stbtrack` file named after it.
3. Optionally open the file in a text editor and add a `"description"` line under `"name"`: it shows under the name in the Presets list.
4. Put the file in `tracks/` (on GitHub: Add file > Upload files) and open a pull request. CI fails if any preset cannot be read, has no name or description, or does not build a track.

## The `.stbtrack` file format (TRK-19)

A `.stbtrack` file is plain JSON:

```json
{
  "format": "stb-file",
  "version": 1,
  "kind": "track",
  "name": "Hairpin onto long straight",
  "description": "Optional words shown under the name.",
  "createdAt": "2026-12-14T00:00:00.000Z",
  "scenario": { "format": "stb-track", "version": 1, "track": { "elements": [] } },
  "assets": { "<id>": { "dataUrl": "data:image/jpeg;base64,..." } }
}
```

- `kind` is `track` or `scenario`. Today both hold a track and its background image; `scenario` is the whole working state and leaves room for more, such as 3D surface data.
- `scenario` is the same versioned save file the app keeps on the device (TRK-9), so every upgrade step for saves also upgrades files. The envelope has its own `version` and upgrade steps in `src/storage/app-file.ts`.
- `assets` holds images the track refers to by id, such as a background photo (TRK-13). Saves on the device keep only the id and store the image once on their own; only a file embeds it.
- The app also opens a bare save, as found in local storage, and Racing Line Simulator `.rlsim` files and saves (version 1), keeping their track and background only.
