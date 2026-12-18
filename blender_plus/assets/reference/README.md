# Reference imagery

Photos and links to draw from when styling a part of a track (FR-25): what real ground,
roads, kerbs, signage and vegetation look like, by topic and region. The written research
is in `docs/reference/`; this folder holds the pictures.

| Path | What it is |
| --- | --- |
| `manifest.json` | Topics (with what each covers), regions (the library's), every image and every link. Each entry says what to look for in it (`lookFor`). |
| `<topic>/` | The images of one topic: `road`, `kerbs`, `run-off`, `barriers`, `signage`, `terrain`, `vegetation`, `buildings`, `sky`. |

## Use it

```sh
python scripts/checks/reference.py --list terrain arid   # images and links on a topic for a region
python scripts/checks/reference.py                       # the check CI runs
```

`stb_plus.library.load_reference()` reads the manifest; `Reference.matching(topic, region)`
picks the entries.

## Rules (checked in CI)

- Only **CC0** images (`"licence": "CC0-1.0"`, with the source page) or **own work**
  (`"own-work"`, with the author: photos Matt or this project took) are committed. Each
  image is listed with its sha256, sits in its topic's folder, is a JPEG or PNG and is at
  most 600 kB (scale to about 1280 px wide).
- Imagery we may not copy (photos of real circuits, governing-body documents, other sites)
  goes under `links` with its URL and what to look for. Never commit it.
- No unlisted files.

## Adding references

- **Matt's own drop folder** is `reference/` in the project files, with one folder per topic.
  Any picture can go there, whatever its licence: it is read for look development and never
  committed. A thread lists new pictures in that folder's `manifest.json` (licence
  `private` unless it is CC0 or Matt's own; its `source.author` may name who supplied it
  when there is no page) and checks it with
  `python scripts/checks/reference.py --private <that folder>`; unlisted files are the ones
  still to catalogue. The project files store adds a provenance block to each image as it
  is written, so take each sha256 from the stored copy, not the original.
- **CC0 photos from a download** (Poly Haven backplates and panoramas today): add the entry
  with `source.download`, `md5`, `crop` (fractions: left, top, right, bottom; one view of a
  panorama), `widthPx` and `quality`, then run
  `python scripts/assets/build_reference.py --only <file>` (needs Pillow) to write the JPEG
  and its sha256. Every seeded image here was made that way.

The seeded images are CC0 photos from [Poly Haven](https://polyhaven.com); each entry
credits its photographer.
