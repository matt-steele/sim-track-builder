# Bundled photographic skies

Every file here is a CC0 1.0 (public domain) HDRI panorama from [Poly Haven](https://polyhaven.com/hdris),
2K, Radiance `.hdr`, downloaded on 16 December 2026 from `dl.polyhaven.org`. CC0 needs no credit;
the authors are named anyway. The set is kept under `SKY_BUDGET_BYTES` (20 MiB, `stb-core::sky`),
checked by a test, and each row below must match `HdriSky` in `stb-core::sky::hdri`.

| File | Sky id | Poly Haven asset | Author | Licence | Bytes |
| --- | --- | --- | --- | --- | --- |
| `clear-noon.hdr` | `clearNoon` | [Kloofendal 43d Clear (Pure Sky)](https://polyhaven.com/a/kloofendal_43d_clear_puresky) | Greg Zaal | CC0 1.0 | 4624289 |
| `partly-cloudy.hdr` | `partlyCloudy` | [Kloofendal 48d Partly Cloudy (Pure Sky)](https://polyhaven.com/a/kloofendal_48d_partly_cloudy_puresky) | Greg Zaal (original), Jarod Guest (sky edits) | CC0 1.0 | 5451493 |
| `sunset.hdr` | `sunset` | [Industrial Sunset 02 (Pure Sky)](https://polyhaven.com/a/industrial_sunset_02_puresky) | Sergej Majboroda (original), Jarod Guest (sky edits) | CC0 1.0 | 4132592 |
| `overcast.hdr` | `overcast` | [Kloofendal Overcast (Pure Sky)](https://polyhaven.com/a/kloofendal_overcast_puresky) | Greg Zaal | CC0 1.0 | 4335717 |

"Pure Sky" editions have the ground removed, so the track's own ground shows below the horizon.

The sun's bearing and height in `HdriSky::baked_sun` were measured from the brightest pixels of each
picture (equirectangular, picture centre facing north, the way `track_sky_hdri.gdshader` reads it).

Adding a sky: use a CC0 asset only, add the file and a row here, add the variant to `HdriSky`, and keep
the total under the budget.
