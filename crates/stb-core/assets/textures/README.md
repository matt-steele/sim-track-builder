# Bundled texture library

Photographic detail textures for the export's road, grass, gravel and sand, plus the
dry dirt and scrub a track can choose for its land (T-216). Every file is
**CC0 1.0** (public domain dedication): no attribution is required, but each file's source
is recorded in `manifest.json` anyway, and a unit test (`texture::library`) fails if a file
has no record or a record is not CC0.

All of them are from [Poly Haven](https://polyhaven.com/license), whose assets are all CC0.

## Adding a texture

1. Take it only from a CC0 source (Poly Haven, ambientCG). Never from a page that says
   "free" without naming CC0, and never from a scan service with its own terms.
2. Convert it to an RGBA PNG here and add a record to `manifest.json` (name, author,
   source URL, `"licence": "CC0-1.0"`, the original file's name and MD5, the date, and any
   change made to it).
3. Add it to `LibraryTexture` and check the shipped size (`DEFAULT_TEXTURE_BUDGET_BYTES`
   applies to a track's exported textures, not to this folder).
