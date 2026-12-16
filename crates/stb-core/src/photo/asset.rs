//! The photo's image, embedded in `.stbtrack` files as a data URL under the file's
//! `assets` (the web app's `AppFileAsset`). The data URL is held in an [`Arc`], so the
//! undo history's snapshots share one copy of the pixels instead of cloning them on
//! every edit.

use std::sync::{Arc, OnceLock};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;

use super::{PhotoError, decode_image};
use crate::texture::Image;

/// Start of every asset id, as the web app's asset store writes them.
pub const ASSET_ID_PREFIX: &str = "img-";
/// Media types an image may have: what Godot and the web app can both decode.
pub const ACCEPTED_MEDIA_TYPES: [&str; 3] = ["image/jpeg", "image/png", "image/webp"];
/// Longest side an added photo is scaled down to, pixels (as the web app): enough to
/// trace a circuit, small enough to keep files light.
pub const MAX_IMAGE_PX: u32 = 2048;
/// JPEG quality an added photo is re-encoded at, 0 to 1 (as the web app).
pub const JPEG_QUALITY: f64 = 0.85;
/// Largest encoded image a track may hold, bytes. Base64 grows it by a third, which
/// keeps a file well inside the 16 MiB the file reader accepts.
pub const MAX_IMAGE_BYTES: usize = 8 * 1024 * 1024;
/// What comes between the media type and the data in a data URL.
const BASE64_MARKER: &str = ";base64,";
/// What every data URL starts with.
const DATA_PREFIX: &str = "data:";
/// FNV-1a 32-bit offset basis, the first hash's seed (as the web app).
const FNV_SEED_A: u32 = 0x811c_9dc5;
/// The second hash's seed (as the web app).
const FNV_SEED_B: u32 = 0x050c_5d1f;
/// FNV-1a 32-bit prime.
const FNV_PRIME: u32 = 0x0100_0193;

/// A 32-bit FNV-1a hash of `text` from `seed`. Data URLs are ASCII, so hashing bytes
/// matches the web app hashing UTF-16 units.
fn fnv1a(text: &str, seed: u32) -> u32 {
    text.bytes()
        .fold(seed, |h, b| (h ^ u32::from(b)).wrapping_mul(FNV_PRIME))
}

/// The id the web app gives an image: two hashes and the data URL's length, such as
/// `img-1a2b3c4d5e6f7a8b-52431`, so the same photo always gets the same id.
#[must_use]
pub fn asset_id_of(data_url: &str) -> String {
    format!(
        "{ASSET_ID_PREFIX}{:08x}{:08x}-{}",
        fnv1a(data_url, FNV_SEED_A),
        fnv1a(data_url, FNV_SEED_B),
        data_url.len()
    )
}

/// The media type and base64 data of a base64 data URL, if it is one.
fn split_data_url(data_url: &str) -> Option<(&str, &str)> {
    data_url
        .strip_prefix(DATA_PREFIX)?
        .split_once(BASE64_MARKER)
}

/// Refuses a media type the app cannot decode.
fn check_media_type(media_type: &str) -> Result<(), PhotoError> {
    if ACCEPTED_MEDIA_TYPES.contains(&media_type) {
        Ok(())
    } else {
        Err(PhotoError::UnsupportedImage(media_type.to_owned()))
    }
}

/// An image embedded in a track file: its id and its data URL.
#[derive(Debug, Clone)]
pub struct ImageAsset {
    /// The id the photo's placement refers to.
    id: String,
    /// The image as a base64 data URL, shared between undo snapshots.
    data_url: Arc<str>,
    /// The decoded pixels (T-218), read the first time they are asked for and shared
    /// by every copy of the asset; `None` inside when the image cannot be read.
    pixels: Arc<OnceLock<Option<Arc<Image>>>>,
}

impl PartialEq for ImageAsset {
    /// Two assets are equal when their id and image are; whether the pixels have been
    /// decoded yet makes no difference.
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.data_url == other.data_url
    }
}

impl Eq for ImageAsset {}

impl ImageAsset {
    /// An asset from encoded image bytes (a JPEG, PNG or WebP file), with the id the
    /// web app would give it.
    ///
    /// # Errors
    /// [`PhotoError::UnsupportedImage`] for another media type, and
    /// [`PhotoError::ImageSize`] for no bytes or more than [`MAX_IMAGE_BYTES`].
    pub fn from_bytes(media_type: &str, bytes: &[u8]) -> Result<Self, PhotoError> {
        // Step 1: check the type and size before encoding anything.
        check_media_type(media_type)?;
        if bytes.is_empty() || bytes.len() > MAX_IMAGE_BYTES {
            return Err(PhotoError::ImageSize(bytes.len()));
        }
        // Step 2: encode it and name it by its content.
        let data_url = format!(
            "{DATA_PREFIX}{media_type}{BASE64_MARKER}{}",
            BASE64.encode(bytes)
        );
        Ok(Self {
            id: asset_id_of(&data_url),
            data_url: data_url.into(),
            pixels: Arc::default(),
        })
    }

    /// An asset as a file holds it: `id` and its data URL, kept exactly as read so
    /// saving writes it back unchanged. `None` when the data URL is not a base64
    /// image of an accepted type, or is too large.
    #[must_use]
    pub fn from_data_url(id: &str, data_url: &str) -> Option<Self> {
        // Only the header is checked here; the pixels are decoded when drawn.
        let (media_type, data) = split_data_url(data_url)?;
        let fits = data.len() <= MAX_IMAGE_BYTES.div_ceil(3) * 4;
        (check_media_type(media_type).is_ok() && fits && !id.is_empty()).then(|| Self {
            id: id.to_owned(),
            data_url: data_url.into(),
            pixels: Arc::default(),
        })
    }

    /// The asset's id.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The image as a data URL.
    #[must_use]
    pub fn data_url(&self) -> &str {
        &self.data_url
    }

    /// The image's media type, such as `image/jpeg`.
    #[must_use]
    pub fn media_type(&self) -> &str {
        // The constructors only keep data URLs that split.
        split_data_url(&self.data_url).map_or("", |(t, _)| t)
    }

    /// The encoded image bytes, ready for an image decoder; `None` when the base64
    /// is damaged.
    #[must_use]
    pub fn bytes(&self) -> Option<Vec<u8>> {
        let (_, data) = split_data_url(&self.data_url)?;
        BASE64.decode(data).ok()
    }

    /// The image's pixels (T-218), decoded on first use and kept for every copy of
    /// this asset (the undo history's snapshots share them); `None` when the image
    /// is not a readable JPEG or PNG.
    #[must_use]
    pub fn pixels(&self) -> Option<Arc<Image>> {
        self.pixels
            .get_or_init(|| {
                // Decode once; a failure is kept as `None` so it is not retried.
                let bytes = self.bytes()?;
                decode_image(self.media_type(), &bytes).ok().map(Arc::new)
            })
            .clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asset_ids_match_the_web_app() {
        // Worked by hand from the web app's FNV-1a: the empty string hashes to the seeds.
        assert_eq!(asset_id_of(""), "img-811c9dc5050c5d1f-0");
        // Same content, same id; different content, different id.
        assert_eq!(asset_id_of("data:a"), asset_id_of("data:a"));
        assert_ne!(asset_id_of("data:a"), asset_id_of("data:b"));
        assert!(asset_id_of("data:a").ends_with("-6"));
    }

    #[test]
    fn fnv1a_mixes_each_byte() {
        // One step by hand: (seed ^ 'a') * prime, wrapping.
        let expected = (FNV_SEED_A ^ u32::from(b'a')).wrapping_mul(FNV_PRIME);
        assert_eq!(fnv1a("a", FNV_SEED_A), expected);
        assert_eq!(fnv1a("", FNV_SEED_B), FNV_SEED_B);
    }

    #[test]
    fn bytes_round_trip_through_a_data_url() {
        let asset = ImageAsset::from_bytes("image/png", &[1, 2, 3, 250]).unwrap();
        assert!(asset.data_url().starts_with("data:image/png;base64,"));
        assert_eq!(asset.media_type(), "image/png");
        assert_eq!(asset.bytes().unwrap(), vec![1, 2, 3, 250]);
        assert_eq!(asset.id(), asset_id_of(asset.data_url()));
    }

    #[test]
    fn pixels_decode_once_and_are_shared_by_copies() {
        let png = include_bytes!("decode/fixtures/two_tone.png");
        let asset = ImageAsset::from_bytes("image/png", png).unwrap();
        let copy = asset.clone();
        let (a, b) = (asset.pixels().unwrap(), copy.pixels().unwrap());
        assert_eq!(a.width(), 16);
        // The copy made before the first decode sees the same pixels, not its own.
        assert!(Arc::ptr_eq(&a, &b));
    }

    #[test]
    fn unreadable_pixels_are_none_and_do_not_change_equality() {
        let asset = ImageAsset::from_bytes("image/jpeg", &[1, 2, 3]).unwrap();
        let fresh = asset.clone();
        assert!(asset.pixels().is_none());
        assert_eq!(asset, fresh);
    }

    #[test]
    fn from_bytes_refuses_bad_types_and_sizes() {
        assert_eq!(
            ImageAsset::from_bytes("image/gif", &[1]),
            Err(PhotoError::UnsupportedImage("image/gif".into()))
        );
        assert_eq!(
            ImageAsset::from_bytes("image/jpeg", &[]),
            Err(PhotoError::ImageSize(0))
        );
        let huge = vec![0_u8; MAX_IMAGE_BYTES + 1];
        assert_eq!(
            ImageAsset::from_bytes("image/jpeg", &huge),
            Err(PhotoError::ImageSize(MAX_IMAGE_BYTES + 1))
        );
    }

    #[test]
    fn from_data_url_keeps_good_images_as_read() {
        let url = "data:image/jpeg;base64,AQID";
        let asset = ImageAsset::from_data_url("img-x", url).unwrap();
        assert_eq!((asset.id(), asset.data_url()), ("img-x", url));
        assert_eq!(asset.bytes().unwrap(), vec![1, 2, 3]);
        // Not a data URL, not base64, a type we cannot draw, or no id: refused.
        for bad in ["AQID", "data:image/jpeg,AQID", "data:image/gif;base64,AQID"] {
            assert!(ImageAsset::from_data_url("img-x", bad).is_none(), "{bad}");
        }
        assert!(ImageAsset::from_data_url("", url).is_none());
        // Too much data for the limit.
        let big = format!("data:image/png;base64,{}", "A".repeat(MAX_IMAGE_BYTES * 2));
        assert!(ImageAsset::from_data_url("img-x", &big).is_none());
    }

    #[test]
    fn damaged_base64_has_no_bytes() {
        let asset = ImageAsset::from_data_url("img-x", "data:image/png;base64,@@@").unwrap();
        assert!(asset.bytes().is_none());
        assert_eq!(asset.media_type(), "image/png");
    }

    #[test]
    fn check_media_type_accepts_only_the_listed_types() {
        for ok in ACCEPTED_MEDIA_TYPES {
            assert!(check_media_type(ok).is_ok());
        }
        assert!(check_media_type("text/plain").is_err());
    }

    #[test]
    fn split_data_url_needs_the_prefix_and_marker() {
        assert_eq!(
            split_data_url("data:image/png;base64,QQ=="),
            Some(("image/png", "QQ=="))
        );
        assert_eq!(split_data_url("image/png;base64,QQ=="), None);
        assert_eq!(split_data_url("data:image/png,QQ=="), None);
    }
}
