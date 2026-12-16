//! Every texture is one the sims can load: embedded `.kn5` textures and skin
//! files are valid DDS, and the PNG images decode at the size `map.ini` says.

use super::{MAP_SECTION, parsed_kn5s};
use crate::check::{Check, Finding};
use crate::dds::check_dds;
use crate::png::png_size;
use crate::track::{DDS_EXTENSION, MAP_INI, MAP_PNG, OUTLINE_PNG, PREVIEW_PNG, TrackFolder};
use stb_core::export::DEFAULT_TEXTURE_BUDGET_BYTES;

/// The images AC shows, which must decode.
const IMAGES: [&str; 3] = [MAP_PNG, OUTLINE_PNG, PREVIEW_PNG];
/// Signature at the start of every PNG file.
const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
/// Bytes in a mebibyte, to show sizes the way the budget is set.
const BYTES_PER_MIB: u64 = 1024 * 1024;
/// How far `map.png` may differ from `map.ini`'s size, pixels (Mugello rounds down a fraction).
const MAP_SIZE_TOLERANCE_PX: f64 = 1.0;
/// `map.ini` width key.
const MAP_WIDTH: &str = "WIDTH";
/// `map.ini` height key.
const MAP_HEIGHT: &str = "HEIGHT";

/// Checks textures and images.
pub struct Textures;

impl Check for Textures {
    fn id(&self) -> &'static str {
        "textures"
    }

    fn description(&self) -> &'static str {
        "embedded and skin textures are valid DDS; map and UI images decode"
    }

    fn run(&self, track: &TrackFolder) -> Vec<Finding> {
        // Embedded textures, then loose DDS files (skins), then the PNG images.
        let mut out = Vec::new();
        for (file, kn5) in parsed_kn5s(track) {
            for texture in &kn5.textures {
                embedded(file, &texture.name, &texture.data, &mut out);
            }
            over_budget(file, kn5, &mut out);
        }
        for path in track
            .files()
            .filter(|f| f.to_ascii_lowercase().ends_with(DDS_EXTENSION))
        {
            match track.read(path) {
                Ok(bytes) => {
                    if let Err(e) = check_dds(&bytes) {
                        out.push(Finding::error(path, e.to_string()));
                    }
                }
                Err(e) => out.push(Finding::error(path, e.to_string())),
            }
        }
        images(track, &mut out);
        out
    }
}

/// Warns when a model's embedded textures take more than the default texture budget
/// (T-201). Only a warning: a user may have raised the budget on purpose.
fn over_budget(file: &str, kn5: &stb_core::kn5::Kn5, out: &mut Vec<Finding>) {
    // Step 1: add up the textures' bytes.
    let bytes: u64 = kn5.textures.iter().map(|t| t.data.len() as u64).sum();
    // Step 2: report a total over the budget, in whole mebibytes.
    if bytes > DEFAULT_TEXTURE_BUDGET_BYTES {
        out.push(Finding::warning(
            file,
            format!(
                "textures take {} MiB, over the {} MiB budget",
                bytes / BYTES_PER_MIB,
                DEFAULT_TEXTURE_BUDGET_BYTES / BYTES_PER_MIB
            ),
        ));
    }
}

/// Checks one embedded texture: DDS is validated, PNG is allowed with a warning, anything else fails.
fn embedded(file: &str, name: &str, data: &[u8], out: &mut Vec<Finding>) {
    if data.starts_with(PNG_SIGNATURE) {
        // AC reads PNG in a kn5; whether Formula Libre does is unconfirmed.
        out.push(Finding::warning(
            file,
            format!("texture {name} is PNG, not DDS"),
        ));
    } else if let Err(e) = check_dds(data) {
        out.push(Finding::error(file, format!("texture {name}: {e}")));
    }
}

/// Decodes the PNG images that exist, and compares `map.png` with `map.ini`.
fn images(track: &TrackFolder, out: &mut Vec<Finding>) {
    for path in IMAGES.into_iter().filter(|p| track.has(p)) {
        // A read failure is reported like a decode failure.
        let decoded = match track.read(path) {
            Ok(bytes) => png_size(&bytes),
            Err(e) => Err(e.to_string()),
        };
        match decoded {
            Err(e) => out.push(Finding::error(path, e)),
            Ok((width, height)) if path == MAP_PNG => map_size(track, width, height, out),
            Ok(_) => {}
        }
    }
}

/// Warns when `map.png` is not the size `map.ini` places, which skews the map marker.
fn map_size(track: &TrackFolder, width: u32, height: u32, out: &mut Vec<Finding>) {
    let Ok(ini) = track.ini(MAP_INI) else {
        return;
    };
    let Some(section) = ini.section(MAP_SECTION) else {
        return;
    };
    for (key, actual) in [(MAP_WIDTH, width), (MAP_HEIGHT, height)] {
        if let Some(wanted) = section.number(key)
            && (wanted - f64::from(actual)).abs() > MAP_SIZE_TOLERANCE_PX
        {
            out.push(Finding::warning(
                MAP_PNG,
                format!("is {width}x{height} but {MAP_INI} says {key}={wanted}"),
            ));
        }
    }
}

#[cfg(test)]
mod tests;
