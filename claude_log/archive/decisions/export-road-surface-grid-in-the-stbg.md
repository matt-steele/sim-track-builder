# Export: road surface grid in the .stbg

- **2026-12-19: Road surface is a binary grid in physics/*.bin, as format 0.2.0, with heights relative to the racing line.** Alternatives: a PNG or EXR in maps/ (needs an image decoder in the physics code, and 8-bit height is too coarse); extend 0.1.0 in place (published versions are never edited); absolute world heights (f32 loses precision far from the origin, against STBG-3). Why: a small documented binary, like the instance buffers, reads without conversion and is exact; an optional key is a minor version. Reverse: move the grid to maps/ as EXR.
