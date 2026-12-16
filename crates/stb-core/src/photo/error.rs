//! Why a background photo edit or image was refused.

use std::fmt;

use super::{MAX_IMAGE_BYTES, MAX_WIDTH_M, MIN_MARK_GAP_M, MIN_WIDTH_M};

/// Why a photo edit or image was refused. Every message reads well in the UI.
#[derive(Debug, Clone, PartialEq)]
pub enum PhotoError {
    /// The named value is not a usable number.
    BadNumber(&'static str),
    /// The photo would end up this many metres wide, outside the allowed range.
    WidthOutOfRange(f64),
    /// The two scale marks are too close together to measure.
    MarksTooClose,
    /// The track has no background photo.
    NoPhoto,
    /// The photo is locked against moving, turning and scaling.
    Locked,
    /// The image's media type is not one the app reads; holds it.
    UnsupportedImage(String),
    /// The image is empty, or larger than [`MAX_IMAGE_BYTES`]; holds its size.
    ImageSize(usize),
    /// The image's pixels could not be read (T-218); holds why.
    Undecodable(String),
}

impl fmt::Display for PhotoError {
    /// A one-line description for the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadNumber(what) => write!(f, "the photo's {what} is not a usable number"),
            Self::WidthOutOfRange(w) => write!(
                f,
                "that would make the photo {w:.0} m wide; it must be {MIN_WIDTH_M:.0} m to {MAX_WIDTH_M:.0} m"
            ),
            Self::MarksTooClose => write!(
                f,
                "the two marks must be at least {MIN_MARK_GAP_M} m apart on the map"
            ),
            Self::NoPhoto => write!(f, "the track has no background photo"),
            Self::Locked => write!(
                f,
                "the photo is locked; unlock it to move, turn or scale it"
            ),
            Self::UnsupportedImage(kind) => {
                write!(
                    f,
                    "`{kind}` images are not supported; use JPEG, PNG or WebP"
                )
            }
            Self::ImageSize(0) => write!(f, "the image is empty"),
            Self::ImageSize(n) => write!(
                f,
                "the image is {n} bytes; the most a track can hold is {MAX_IMAGE_BYTES}"
            ),
            Self::Undecodable(why) => write!(f, "the photo's pixels could not be read: {why}"),
        }
    }
}

impl std::error::Error for PhotoError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_has_a_message() {
        // Each variant says something specific.
        let cases = [
            (PhotoError::BadNumber("aspect"), "aspect"),
            (PhotoError::WidthOutOfRange(3.0), "3 m wide"),
            (PhotoError::MarksTooClose, "apart"),
            (PhotoError::NoPhoto, "no background photo"),
            (PhotoError::Locked, "locked"),
            (
                PhotoError::UnsupportedImage("image/gif".into()),
                "image/gif",
            ),
            (PhotoError::ImageSize(0), "empty"),
            (PhotoError::ImageSize(MAX_IMAGE_BYTES + 1), "the most"),
            (PhotoError::Undecodable("bad header".into()), "bad header"),
        ];
        for (error, words) in cases {
            assert!(error.to_string().contains(words), "{error}");
        }
    }
}
