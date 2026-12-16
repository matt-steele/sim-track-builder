//! `ui/ui_track.json`: the name, length and details shown in the track picker.

use std::fmt::Write;

use super::error::{DataError, check_positive};
use super::ini::CRLF;

/// Which way round the lap goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Run {
    /// Clockwise on the map.
    Clockwise,
    /// Anticlockwise on the map.
    Anticlockwise,
    /// From A to B with no lap (T-071).
    PointToPoint,
}

impl Run {
    /// The word AC's UI uses.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Clockwise => "clockwise",
            Self::Anticlockwise => "anticlockwise",
            Self::PointToPoint => "point-to-point",
        }
    }
}

/// How many fields come before `geotags` (name, description, tags), as in Mugello.
const GEOTAGS_AFTER: usize = 3;

/// What the track picker shows.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackInfo {
    /// Display name.
    pub name: String,
    /// One-line description.
    pub description: String,
    /// Tags such as `circuit`.
    pub tags: Vec<String>,
    /// Country name.
    pub country: String,
    /// City name.
    pub city: String,
    /// Lap length, metres.
    pub length_m: f64,
    /// Typical width, metres.
    pub width_m: f64,
    /// Number of pit boxes.
    pub pitboxes: usize,
    /// Direction of the lap.
    pub run: Run,
    /// Who made the track; left out of the file when empty (B-09).
    pub author: String,
    /// The track's own version text; left out of the file when empty (B-09).
    pub version: String,
    /// Latitude and longitude as `geotags` strings; left out when the place is not set.
    pub geotags: Option<[String; 2]>,
}

/// A JSON string literal for `text`, escaping quotes, backslashes and control characters.
fn json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                // Writing to a String cannot fail.
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `ui_track.json` text: tab-indented with CRLF endings and numbers as strings, as in Mugello.
///
/// # Errors
/// [`DataError::BadNumber`] if the length or width is not a finite positive number.
pub fn ui_track_json(info: &TrackInfo) -> Result<String, DataError> {
    check_positive(&[
        ("track length", info.length_m),
        ("track width", info.width_m),
    ])?;
    let tags: Vec<String> = info.tags.iter().map(|t| json_string(t)).collect();
    // Lengths round to whole metres, as the picker shows them.
    let fields = [
        ("name", json_string(&info.name)),
        ("description", json_string(&info.description)),
        ("tags", format!("[{}]", tags.join(","))),
        ("country", json_string(&info.country)),
        ("city", json_string(&info.city)),
        ("length", json_string(&format!("{:.0}", info.length_m))),
        ("width", json_string(&format!("{:.0}", info.width_m))),
        ("pitboxes", json_string(&info.pitboxes.to_string())),
        ("run", json_string(info.run.label())),
    ];
    // Author and version are optional: AC's picker reads them when present (B-09).
    let optional = [("author", &info.author), ("version", &info.version)]
        .into_iter()
        .filter(|(_, text)| !text.is_empty())
        .map(|(key, text)| (key, json_string(text)));
    // Geotags follow the tags, as in Mugello, when the track's place is set.
    let geotags = info.geotags.as_ref().map(|[lat, lon]| {
        (
            "geotags",
            format!("[{}, {}]", json_string(lat), json_string(lon)),
        )
    });
    let (head, tail) = fields.split_at(GEOTAGS_AFTER);
    let body: Vec<String> = head
        .iter()
        .cloned()
        .chain(geotags)
        .chain(tail.iter().cloned())
        .chain(optional)
        .map(|(k, v)| format!("\t\"{k}\": {v}"))
        .collect();
    Ok(format!(
        "{{{CRLF}{}{CRLF}}}",
        body.join(&format!(",{CRLF}"))
    ))
}

#[cfg(test)]
mod tests;
