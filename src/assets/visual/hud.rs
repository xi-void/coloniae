//! Shared across landscapes. The measurements in the painter refer to these
//! source canvases, including the transparent margins in the separated art.
use super::{invalid, read, Image, Origin, Result};
use fontdue::Font;
use serde::Deserialize;
use std::fs::File;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Spec {
    directory: String,
    font: String,
    #[serde(default)]
    origin: Origin,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    Top,
    Bottom,
    Rail,
    Blossom,
    Crest,
    Toolbar,
    Map,
    Main,
    Aid,
    Mail,
    Unread,
    Clock,
    Pointer,
    Text,
}

use Role::*;

const SPRITES: &[(Role, &str, usize, usize)] = &[
    (Top, "corner-top-left", 332, 273),
    (Bottom, "corner-bottom-left", 250, 204),
    (Rail, "rail", 395, 61),
    (Blossom, "blossom", 136, 128),
    (Crest, "crest", 402, 78),
    (Toolbar, "toolbar", 1355, 217),
    (Map, "map", 230, 220),
    (Main, "main-selection", 230, 220),
    (Aid, "build-assistance", 230, 220),
    (Mail, "mail", 230, 220),
    (Unread, "unread", 195, 160),
    (Clock, "clock", 307, 147),
    (Pointer, "pointer", 180, 193),
];

pub(crate) struct Art {
    spec: Spec,
    images: Vec<Image>,
    pub font: Font,
}

impl Art {
    pub(super) fn load(root: &File, spec: Spec) -> Result<Self> {
        // Fixed canvases get a separate, exact allowance. Reject oversized
        // headers before allocating their pixel buffer.
        let mut images = Vec::new();
        for &(role, name, w, h) in SPRITES {
            debug_assert_eq!(role as usize, images.len());
            let path = format!("{}/{name}.png", spec.directory);
            let image = Image::open(root, &path, &mut (w * h))?;
            if (image.w, image.h) != (w, h) {
                return Err(invalid(format!("{path}: expected {w}x{h}")));
            }
            images.push(image);
        }
        let bytes = read(root, &spec.font, 512 * 1024)?;
        let font = Font::from_bytes(bytes, fontdue::FontSettings::default()).map_err(invalid)?;
        Ok(Self { spec, images, font })
    }
    pub fn image(&self, role: Role) -> &Image {
        &self.images[role as usize]
    }
    pub fn sources(&self) -> impl Iterator<Item = (Role, &'static str, String, Origin)> + '_ {
        SPRITES
            .iter()
            .map(|&(role, name, _, _)| {
                (
                    role,
                    name,
                    format!("{}/{name}.png", self.spec.directory),
                    self.spec.origin,
                )
            })
            .chain([(Text, "text", self.spec.font.clone(), self.spec.origin)])
    }
}
