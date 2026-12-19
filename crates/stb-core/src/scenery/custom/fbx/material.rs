//! The materials and images found while reading, merged so each is kept once.

use std::collections::HashMap;

use ufbx::{Material, Texture};

use crate::scenery::custom::image::to_png;
use crate::scenery::custom::loader::SiblingFiles;
use crate::scenery::custom::mesh::{CustomImage, CustomMaterial, MAX_IMAGE_COUNT};

/// The colour of a material the file does not describe: a neutral grey.
const DEFAULT_COLOUR: [f32; 3] = [0.7, 0.7, 0.7];
/// The name of the material faces get when the file gives them none.
const DEFAULT_NAME: &str = "default";

/// The materials and images met so far, by the element they came from.
pub(super) struct Materials<'a> {
    /// Finds textures kept in files of their own.
    siblings: SiblingFiles<'a>,
    /// The materials, in the order met.
    found: Vec<CustomMaterial>,
    /// Where each source material (by element id) sits in `found`.
    by_element: HashMap<u32, usize>,
    /// The images, in the order met.
    images: Vec<CustomImage>,
    /// Where each source texture (by element id) sits in `images`, if it could be read.
    image_of: HashMap<u32, Option<usize>>,
    /// What the person should know about.
    warnings: Vec<String>,
    /// Where the default material sits, once something needed it.
    fallback: Option<usize>,
}

impl<'a> Materials<'a> {
    /// An empty table that looks for separate texture files with `siblings`.
    pub(super) fn new(siblings: SiblingFiles<'a>) -> Self {
        Self {
            siblings,
            found: Vec::new(),
            by_element: HashMap::new(),
            images: Vec::new(),
            image_of: HashMap::new(),
            warnings: Vec::new(),
            fallback: None,
        }
    }

    /// The slot of the source material `m`, adding it the first time.
    pub(super) fn slot(&mut self, m: &Material) -> usize {
        let id = m.element.element_id;
        if let Some(&slot) = self.by_element.get(&id) {
            return slot;
        }
        // Step 1: the base colour, taken from the PBR map or else the diffuse one.
        let map = if m.pbr.base_color.has_value || m.pbr.base_color.texture.is_some() {
            &m.pbr.base_color
        } else {
            &m.fbx.diffuse_color
        };
        let colour = if map.has_value {
            let v = map.value_vec4;
            [v.x as f32, v.y as f32, v.z as f32]
        } else {
            DEFAULT_COLOUR
        };
        // Step 2: its image, if the file has one we can read.
        let image = map.texture.as_ref().and_then(|t| self.image(t));
        self.found.push(CustomMaterial {
            name: m.element.name.to_string(),
            colour,
            image,
        });
        self.by_element.insert(id, self.found.len() - 1);
        self.found.len() - 1
    }

    /// The slot faces with no material use, adding it the first time.
    pub(super) fn fallback(&mut self) -> usize {
        if let Some(slot) = self.fallback {
            return slot;
        }
        self.found.push(CustomMaterial {
            name: DEFAULT_NAME.to_owned(),
            colour: DEFAULT_COLOUR,
            image: None,
        });
        self.fallback = Some(self.found.len() - 1);
        self.found.len() - 1
    }

    /// The image of texture `t`: embedded in the file, or found beside it. A texture
    /// that cannot be had is warned about once and the material keeps its colour.
    fn image(&mut self, t: &Texture) -> Option<usize> {
        let id = t.element.element_id;
        if let Some(&known) = self.image_of.get(&id) {
            return known;
        }
        let name = base_name(&t.relative_filename, &t.filename);
        let found = self.read(t, &name);
        self.image_of.insert(id, found);
        found
    }

    /// Reads the bytes of `t` and keeps them as a PNG called `name`.
    fn read(&mut self, t: &Texture, name: &str) -> Option<usize> {
        let embedded: &[u8] = &t.content;
        let bytes = if embedded.is_empty() {
            (self.siblings)(name)
        } else {
            Some(embedded.to_vec())
        };
        let Some(bytes) = bytes else {
            self.warnings
                .push(format!("texture {name} is not in the file or beside it"));
            return None;
        };
        if self.images.len() >= MAX_IMAGE_COUNT {
            self.warnings
                .push(format!("texture {name} left out: too many images"));
            return None;
        }
        match to_png(&bytes) {
            Ok(png) => {
                self.images.push(CustomImage {
                    name: name.to_owned(),
                    png,
                });
                Some(self.images.len() - 1)
            }
            Err(why) => {
                self.warnings
                    .push(format!("texture {name} left out: {why}"));
                None
            }
        }
    }

    /// The materials, the images and the warnings, when the reading is done.
    pub(super) fn into_parts(self) -> (Vec<CustomMaterial>, Vec<CustomImage>, Vec<String>) {
        (self.found, self.images, self.warnings)
    }
}

/// The file name in `relative`, or in `fallback` when that is empty, without folders
/// (either slash).
fn base_name(relative: &str, fallback: &str) -> String {
    let path = if relative.is_empty() {
        fallback
    } else {
        relative
    };
    path.rsplit(['/', '\\']).next().unwrap_or(path).to_owned()
}

#[cfg(test)]
mod tests;
