//! Why an elevation file cannot be imported, in words a user can act on.

use std::fmt;

/// Why an elevation file cannot be imported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DemError {
    /// The file could not be read or decoded as a TIFF; the decoder's own words.
    Unreadable(String),
    /// The image is not a single band of numbers (it has colour channels, say).
    NotElevation,
    /// The file says nothing about where on the earth it lies.
    NoGeoreference,
    /// The image is turned or sheared on the map, which the importer does not support.
    Rotated,
    /// The file's map projection is not one the importer knows; the code it names.
    UnsupportedProjection(String),
    /// The file or the part of it the track needs is larger than the importer allows.
    TooLarge(String),
    /// The track has no place on the earth yet, so the file cannot be lined up with it.
    NoPlace,
    /// The file does not cover the track's place at all.
    Outside,
    /// Too little of the area round the track has heights in the file.
    TooSparse,
    /// The heights round the track cannot be real (a spike far above the rest, say); why.
    Implausible(String),
}

impl fmt::Display for DemError {
    /// One line for the editor to show.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case, each saying what to do about it.
        match self {
            Self::Unreadable(why) => {
                write!(f, "the file is not a TIFF image that can be read ({why})")
            }
            Self::NotElevation => write!(
                f,
                "the file is not an elevation map: it must have one band of heights"
            ),
            Self::NoGeoreference => write!(
                f,
                "the file does not say where on the earth it is (it is not a GeoTIFF)"
            ),
            Self::Rotated => write!(
                f,
                "the file is turned or sheared on the map, which is not supported"
            ),
            Self::UnsupportedProjection(code) => write!(
                f,
                "the file's map projection ({code}) is not supported: use latitude and longitude (such as EPSG:4326), UTM or Web Mercator"
            ),
            Self::TooLarge(what) => write!(f, "the file is too large to import: {what}"),
            Self::NoPlace => write!(
                f,
                "set the track's place on the earth first (Sky card in the 3D preview)"
            ),
            Self::Outside => write!(f, "the file does not cover the track's place"),
            Self::TooSparse => write!(
                f,
                "the file has heights for too little of the ground round the track"
            ),
            Self::Implausible(why) => write!(f, "the file's heights look wrong: {why}"),
        }
    }
}

impl std::error::Error for DemError {}

impl From<tiff::TiffError> for DemError {
    /// A decoder failure (a broken or unsupported file, or one over the decoder's limits).
    fn from(e: tiff::TiffError) -> Self {
        Self::Unreadable(e.to_string())
    }
}

#[cfg(test)]
mod tests;
