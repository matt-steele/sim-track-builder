//! A small GeoTIFF writer for the importer's tests: one band of 32-bit floats or 16-bit
//! integers, in strips or tiles, uncompressed or Deflate, little-endian, with the tie
//! point, pixel scale, GeoKeys and "no data" tags. Real files come from GDAL; these
//! carry the same tags.

use std::io::Write;

/// TIFF field type: 16-bit unsigned.
const SHORT: u16 = 3;
/// TIFF field type: 32-bit unsigned.
const LONG: u16 = 4;
/// TIFF field type: 64-bit float.
const DOUBLE: u16 = 12;
/// TIFF field type: text.
const ASCII: u16 = 2;

/// How the test image's values are stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sample {
    /// 32-bit IEEE floats.
    F32,
    /// 16-bit signed integers.
    I16,
}

/// A test GeoTIFF to write.
#[derive(Debug, Clone)]
pub(crate) struct TestTiff {
    /// Columns.
    pub width: u32,
    /// Rows.
    pub height: u32,
    /// The values, row by row.
    pub values: Vec<f32>,
    /// How values are stored.
    pub sample: Sample,
    /// Tiles of this size, or None for strips of `strip_rows` rows.
    pub tile: Option<u32>,
    /// Rows per strip when not tiled.
    pub strip_rows: u32,
    /// Deflate-compress the chunks.
    pub deflate: bool,
    /// Samples per pixel (1 for an elevation file).
    pub samples: u16,
    /// `ModelPixelScale`, or None to leave it out.
    pub scale: Option<[f64; 3]>,
    /// `ModelTiepoint`, or None to leave it out.
    pub tiepoint: Option<[f64; 6]>,
    /// GeoKey (id, value) pairs, or None to leave the directory out.
    pub geokeys: Option<Vec<(u16, u16)>>,
    /// GDAL "no data" text.
    pub nodata: Option<String>,
}

impl TestTiff {
    /// A `width` by `height` WGS84 latitude and longitude float image with its top-left
    /// corner at (`lon`, `lat`) and `step_deg` pixels, values from `value(col, row)`, in
    /// strips of 4 rows.
    pub fn geographic(
        width: u32,
        height: u32,
        corner: (f64, f64),
        step_deg: f64,
        value: impl Fn(u32, u32) -> f32,
    ) -> Self {
        Self {
            width,
            height,
            values: (0..height)
                .flat_map(|r| (0..width).map(move |c| (c, r)))
                .map(|(c, r)| value(c, r))
                .collect(),
            sample: Sample::F32,
            tile: None,
            strip_rows: 4,
            deflate: false,
            samples: 1,
            scale: Some([step_deg, step_deg, 0.0]),
            tiepoint: Some([0.0, 0.0, 0.0, corner.0, corner.1, 0.0]),
            geokeys: Some(vec![(1024, 2), (1025, 1), (2048, 4326)]),
            nodata: None,
        }
    }

    /// The bytes of one value.
    fn value_bytes(&self, v: f32) -> Vec<u8> {
        match self.sample {
            Sample::F32 => v.to_le_bytes().to_vec(),
            Sample::I16 => (v as i16).to_le_bytes().to_vec(),
        }
    }

    /// The chunks (strips or tiles, padded tiles), each encoded and maybe compressed.
    fn chunks(&self) -> Vec<Vec<u8>> {
        // Each chunk's pixel rectangle; tiles are padded with zeros past the image.
        let (cw, ch) = self.tile.map_or((self.width, self.strip_rows), |t| (t, t));
        let (across, down) = (self.width.div_ceil(cw), self.height.div_ceil(ch));
        let mut out = Vec::new();
        for tr in 0..down {
            for tc in 0..across {
                let rows = if self.tile.is_some() {
                    ch
                } else {
                    ch.min(self.height - tr * ch)
                };
                let mut raw = Vec::new();
                for r in tr * ch..tr * ch + rows {
                    for c in tc * cw..tc * cw + cw {
                        let inside = c < self.width && r < self.height;
                        let v = if inside {
                            self.values[(r * self.width + c) as usize]
                        } else {
                            0.0
                        };
                        for _ in 0..self.samples {
                            raw.extend(self.value_bytes(v));
                        }
                    }
                }
                out.push(if self.deflate { deflate(&raw) } else { raw });
            }
        }
        out
    }

    /// The whole file.
    pub fn bytes(&self) -> Vec<u8> {
        // Step 1: header, then the chunks' data straight after it.
        let mut file = b"II*\0".to_vec();
        file.extend(0u32.to_le_bytes());
        let chunks = self.chunks();
        let mut offsets = Vec::new();
        for c in &chunks {
            offsets.push(file.len() as u32);
            file.extend(c);
        }
        let counts: Vec<u32> = chunks.iter().map(|c| c.len() as u32).collect();
        // Step 2: the tags, sorted, then the directory pointing at their values.
        let tags = self.tags(&offsets, &counts);
        write_ifd(&mut file, tags);
        file
    }

    /// Every tag as (id, type, value bytes, count).
    fn tags(&self, offsets: &[u32], counts: &[u32]) -> Vec<(u16, u16, Vec<u8>, u32)> {
        let short = |v: u16| (SHORT, v.to_le_bytes().to_vec(), 1);
        let longs = |v: &[u32]| {
            (
                LONG,
                v.iter().flat_map(|x| x.to_le_bytes()).collect(),
                v.len() as u32,
            )
        };
        let doubles = |v: &[f64]| {
            (
                DOUBLE,
                v.iter().flat_map(|x| x.to_le_bytes()).collect(),
                v.len() as u32,
            )
        };
        let (bits, format) = match self.sample {
            Sample::F32 => (32, 3),
            Sample::I16 => (16, 2),
        };
        let mut tags = vec![
            (256, longs(&[self.width])),
            (257, longs(&[self.height])),
            (
                258,
                (
                    SHORT,
                    [bits; 4]
                        .iter()
                        .take(self.samples as usize)
                        .flat_map(|b: &u16| b.to_le_bytes())
                        .collect(),
                    u32::from(self.samples),
                ),
            ),
            (259, short(if self.deflate { 8 } else { 1 })),
            (262, short(1)),
            (277, short(self.samples)),
            (284, short(1)),
            (
                339,
                (
                    SHORT,
                    [format; 4]
                        .iter()
                        .take(self.samples as usize)
                        .flat_map(|b: &u16| b.to_le_bytes())
                        .collect(),
                    u32::from(self.samples),
                ),
            ),
        ];
        if let Some(t) = self.tile {
            tags.extend([
                (322, longs(&[t])),
                (323, longs(&[t])),
                (324, longs(offsets)),
                (325, longs(counts)),
            ]);
        } else {
            tags.extend([
                (273, longs(offsets)),
                (278, longs(&[self.strip_rows])),
                (279, longs(counts)),
            ]);
        }
        if let Some(s) = self.scale {
            tags.push((33550, doubles(&s)));
        }
        if let Some(t) = self.tiepoint {
            tags.push((33922, doubles(&t)));
        }
        if let Some(keys) = &self.geokeys {
            let mut d = vec![1u16, 1, 0, keys.len() as u16];
            for &(id, v) in keys {
                d.extend([id, 0, 1, v]);
            }
            tags.push((
                34735,
                (
                    SHORT,
                    d.iter().flat_map(|x| x.to_le_bytes()).collect(),
                    d.len() as u32,
                ),
            ));
        }
        if let Some(n) = &self.nodata {
            let mut text = n.as_bytes().to_vec();
            text.push(0);
            let count = text.len() as u32;
            tags.push((42113, (ASCII, text, count)));
        }
        tags.sort_by_key(|t| t.0);
        tags.into_iter()
            .map(|(id, (ty, bytes, count))| (id, ty, bytes, count))
            .collect()
    }
}

/// Appends a directory holding `tags` to `file` and points the header at it; values over
/// four bytes go after the directory.
fn write_ifd(file: &mut Vec<u8>, tags: Vec<(u16, u16, Vec<u8>, u32)>) {
    // The directory starts on a word boundary; its out-of-line values follow it.
    if file.len() % 2 == 1 {
        file.push(0);
    }
    let start = file.len() as u32;
    file[4..8].copy_from_slice(&start.to_le_bytes());
    let mut extra_at = start + 2 + 12 * tags.len() as u32 + 4;
    let mut extra = Vec::new();
    file.extend((tags.len() as u16).to_le_bytes());
    for (id, ty, bytes, count) in tags {
        file.extend(id.to_le_bytes());
        file.extend(ty.to_le_bytes());
        file.extend(count.to_le_bytes());
        if bytes.len() <= 4 {
            let mut inline = bytes.clone();
            inline.resize(4, 0);
            file.extend(inline);
        } else {
            file.extend(extra_at.to_le_bytes());
            extra_at += bytes.len() as u32;
            extra.extend(bytes);
        }
    }
    file.extend(0u32.to_le_bytes());
    file.extend(extra);
}

/// `raw` as a zlib (TIFF Deflate) stream.
fn deflate(raw: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(raw).expect("in-memory write");
    encoder.finish().expect("in-memory write")
}

/// About 40 m of smooth ridges and a bowl round 45 N, 7 E, metres above sea level.
pub(crate) fn hills_height(lon: f64, lat: f64) -> f32 {
    // Metres east and north of 45 N, 7 E, then two waves and a hollow.
    let (x, y) = ((lon - 7.0) * 78_850.0, (lat - 45.0) * 111_132.0);
    let ridge = 18.0 * (x * 0.0021 + y * 0.0013).sin();
    let roll = 9.0 * (x * 0.0047 - y * 0.0031).cos();
    let bowl = -14.0 * (-((x - 150.0).powi(2) + (y + 80.0).powi(2)) / 250_000.0).exp();
    (430.0 + ridge + roll + bowl) as f32
}

/// The shared test file `tests/fixtures/hills-45n-7e.tif`: [`hills_height`] about 4 km
/// square round 45 N, 7 E in 0.0003 degree pixels, Deflate in 16 px tiles, so the app's
/// tests can import a real file from disk.
pub(crate) fn hills_fixture() -> TestTiff {
    // Corner 0.024 degrees west and north of the place, 160 by 120 pixels.
    let (step, corner) = (0.0003, (6.976, 45.018));
    let mut tiff = TestTiff::geographic(160, 120, corner, step, |c, r| {
        hills_height(
            corner.0 + (f64::from(c) + 0.5) * step,
            corner.1 - (f64::from(r) + 0.5) * step,
        )
    });
    tiff.tile = Some(16);
    tiff.deflate = true;
    tiff.nodata = Some("-9999".to_owned());
    tiff
}
