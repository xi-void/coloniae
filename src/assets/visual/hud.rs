//! Shared across landscapes. The measurements in the painter refer to these
//! source canvases, including the transparent margins in the separated art.
use super::construction::{Construction, Control};
use super::{invalid, read, Image, Origin, Result};
use crate::assets::visual::Directory;
use fontdue::Font;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Spec {
    directory: String,
    font: String,
    reading_font: Option<String>,
    windows: Option<String>,
    inventory: Option<String>,
    window_icons: Option<String>,
    construction: Option<String>,
    #[serde(default)]
    origin: Origin,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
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
    Goods,
    Transport,
    Tools,
    General,
    Production,
    Buildings,
    Inventory,
    Productivity,
    Military,
    Fleet,
    Options,
    Scroll,
    Dispatch,
    Scales,
    Tower,
    Anchor,
    Parchment,
    Shell,
    Face,
    Amber,
    Soldier,
    Worker,
    Letter,
    Crown,
    Mission,
    Bin,
    Go,
    Stock1,
    Stock2,
    Stock3,
    Window1,
    Window2,
    Window3,
    Text,
    Reading,
    Activity(Control, usize),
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

const WINDOWS: &[(Role, &str, usize, usize)] = &[
    (Goods, "00-goods", 251, 235),
    (Transport, "01-transport", 260, 220),
    (Tools, "02-tools", 245, 236),
    (General, "03-general", 257, 242),
    (Production, "04-production", 239, 236),
    (Buildings, "05-buildings", 277, 240),
    (Inventory, "06-inventory", 263, 262),
    (Productivity, "07-productivity", 271, 262),
    (Military, "08-military", 225, 248),
    (Fleet, "09-fleet", 278, 257),
    (Options, "10-options", 278, 217),
    (Scroll, "scroll", 255, 248),
    (Dispatch, "dispatch", 256, 225),
    (Scales, "scales", 270, 245),
    (Tower, "tower", 199, 274),
    (Anchor, "anchor", 248, 270),
    (Parchment, "parchment", 629, 485),
    (Shell, "panel", 552, 471),
    (Face, "button", 209, 208),
    (Amber, "button-active", 209, 208),
    (Soldier, "soldier", 154, 237),
    (Worker, "worker", 215, 216),
    (Letter, "letter", 231, 213),
    (Crown, "crown-scroll", 252, 209),
    (Mission, "mission", 215, 219),
    (Bin, "bin", 177, 217),
    (Go, "go-to", 160, 96),
];

const STOCK: &[(Role, &str, usize, usize)] = &[
    (Stock1, "stock-1x", 192, 192),
    (Stock2, "stock-2x", 384, 384),
    (Stock3, "stock-3x", 576, 576),
];

const WINDOW_ICONS: &[(Role, &str, usize, usize)] = &[
    (Window1, "window-1x", 192, 144),
    (Window2, "window-2x", 384, 288),
    (Window3, "window-3x", 576, 432),
];

impl Spec {
    fn sprites(&self) -> impl Iterator<Item = (Role, &'static str, String, usize, usize)> + '_ {
        std::iter::once((&self.directory, SPRITES))
            .chain(self.windows.iter().map(|directory| (directory, WINDOWS)))
            .chain(self.inventory.iter().map(|directory| (directory, STOCK)))
            .chain(
                self.window_icons
                    .iter()
                    .map(|directory| (directory, WINDOW_ICONS)),
            )
            .flat_map(|(directory, roles)| {
                roles.iter().map(move |&(role, name, w, h)| {
                    (role, name, format!("{directory}/{name}.png"), w, h)
                })
            })
    }
}

pub(crate) struct Art {
    spec: Spec,
    images: BTreeMap<Role, Image>,
    pub font: Font,
    pub reading_font: Option<Font>,
    pub construction: Option<Construction>,
}

impl Art {
    pub(super) fn load(root: &Directory, spec: Spec) -> Result<Self> {
        // Fixed canvases get a separate, exact allowance. Reject oversized
        // headers before allocating their pixel buffer.
        if spec.inventory.is_some() && spec.windows.is_none() {
            return Err(invalid("inventory requires the Sakura window set"));
        }
        if spec.window_icons.is_some() && spec.inventory.is_none() {
            return Err(invalid("window_icons requires the inventory set"));
        }
        if spec.construction.is_some() && spec.windows.is_none() {
            return Err(invalid("construction requires the Sakura window set"));
        }
        let construction = spec
            .construction
            .as_deref()
            .map(|dir| Construction::load(root, dir, spec.origin))
            .transpose()?;
        let mut images = BTreeMap::new();
        for (role, _, path, w, h) in spec.sprites() {
            let image = Image::open(root, &path, &mut (w * h))?;
            if (image.w, image.h) != (w, h) {
                return Err(invalid(format!("{path}: expected {w}x{h}")));
            }
            images.insert(role, image);
        }
        let load_font = |path: &str| {
            let bytes = read(root, path, 512 * 1024)?;
            Font::from_bytes(bytes, fontdue::FontSettings::default()).map_err(invalid)
        };
        let font = load_font(&spec.font)?;
        let reading_font = spec.reading_font.as_deref().map(load_font).transpose()?;
        Ok(Self {
            spec,
            images,
            font,
            reading_font,
            construction,
        })
    }
    pub fn image(&self, role: Role) -> &Image {
        &self.images[&role]
    }
    pub fn windows(&self) -> bool {
        self.spec.windows.is_some()
    }
    pub fn stock(&self, pixels: usize) -> Option<Role> {
        self.spec.inventory.as_ref()?;
        Some(STOCK[(pixels.saturating_sub(1) / 24).min(STOCK.len() - 1)].0)
    }
    pub fn window_icons(&self, pixels: usize) -> Option<Role> {
        self.spec.window_icons.as_ref()?;
        Some(WINDOW_ICONS[(pixels.saturating_sub(1) / 24).min(WINDOW_ICONS.len() - 1)].0)
    }
    pub fn sources(&self) -> impl Iterator<Item = (Role, &'static str, String, Origin)> + '_ {
        self.spec
            .sprites()
            .map(|(role, name, path, _, _)| (role, name, path, self.spec.origin))
            .chain([(Text, "text", self.spec.font.clone(), self.spec.origin)])
            .chain(
                self.spec
                    .reading_font
                    .iter()
                    .map(|path| (Reading, "reading", path.clone(), self.spec.origin)),
            )
    }
}
