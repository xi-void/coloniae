//! Resolve presentation roles once, before the desktop is built.
//! Only known, validated archive resources can be used here.
use super::{Archive, Result, Shape, Tile};
use std::collections::BTreeMap;

pub(crate) const GOLD: &str = "gold";
pub(crate) const INSET: i32 = 12;
pub(crate) const END_CAP: i32 = 128;

#[derive(Default)]
struct Registry<'a> {
    nations: BTreeMap<&'a str, &'a str>,
    themes: BTreeMap<&'a str, Overrides<'a>>,
}

#[derive(Default)]
struct Overrides<'a> {
    sprites: BTreeMap<Ornament, &'a str>,
    tiles: BTreeMap<Panel, &'a str>,
}

impl<'a> Registry<'a> {
    fn resolve(
        &self,
        explicit: Option<&str>,
        nation: Option<&str>,
    ) -> (&'a str, Option<&Overrides<'a>>) {
        for id in [explicit, nation.and_then(|n| self.nations.get(n).copied())]
            .into_iter()
            .flatten()
        {
            if id == GOLD {
                break;
            }
            if let Some((id, theme)) = self.themes.get_key_value(id) {
                return (*id, Some(theme));
            }
            eprintln!("Unknown interface theme {id}");
        }
        (GOLD, None)
    }
}

fn resolve_asset<T>(gold: T, name: Option<&&str>, load: impl FnOnce(&str) -> Result<T>) -> T {
    if let Some(name) = name {
        match load(name) {
            Ok(replacement) => return replacement,
            Err(e) => eprintln!("Theme override {name}: {e}, using Gold"),
        }
    }
    gold
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Ornament {
    Frame640,
    Frame800,
    Frame1024,
    UpperLeft,
    UpperRight,
    LowerLeft,
    LowerRight,
    Toolbar,
    Pointer,
    Pressed,
    Scroll,
    Road,
    RoadPressed,
    Wait,
}
impl Ornament {
    pub(crate) const GOLD: &'static [(Self, &'static str)] = &[
        (Self::Frame640, "msk_6_1"),
        (Self::Frame800, "msk_8_1"),
        (Self::Frame1024, "msk10_1"),
        (Self::UpperLeft, "dskbobol"),
        (Self::UpperRight, "dskbobor"),
        (Self::LowerLeft, "dskbobul"),
        (Self::LowerRight, "dskbobur"),
        (Self::Toolbar, "dskbobic"),
        (Self::Pointer, "handa"),
        (Self::Pressed, "handb"),
        (Self::Scroll, "handc"),
        (Self::Road, "handk"),
        (Self::RoadPressed, "handl"),
        (Self::Wait, "handw"),
    ];
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Panel {
    ActiveTitle,
    LeftCap,
    RightCap,
    LeftFrame,
    RightFrame,
    BottomFrame,
    Pattern,
    Close,
    Corner,
    ClosePressed,
    CloseHover,
    Roll,
    RollPressed,
    RollHover,
    InactiveTitle,
    SelectedTitle,
    ButtonHover,
    Button,
    RedHover,
    Red,
    GreenHover,
    Green,
    ButtonEdge,
    RedEdge,
    GreenEdge,
    LightEdge,
    LightHover,
    Light,
}
impl Panel {
    pub(crate) const GOLD: &'static [(Self, &'static str)] = &[
        (Self::ActiveTitle, "titleact"),
        (Self::LeftCap, "leftbord"),
        (Self::RightCap, "rghtbord"),
        (Self::LeftFrame, "leftfram"),
        (Self::RightFrame, "rghtfram"),
        (Self::BottomFrame, "bottfram"),
        (Self::Pattern, "patter01"),
        (Self::Close, "closicup"),
        (Self::Corner, "dmmyicup"),
        (Self::ClosePressed, "closicdn"),
        (Self::CloseHover, "closicsl"),
        (Self::Roll, "iconicup"),
        (Self::RollPressed, "iconicdn"),
        (Self::RollHover, "iconicsl"),
        (Self::InactiveTitle, "titlepas"),
        (Self::SelectedTitle, "titleslc"),
        (Self::ButtonHover, "back_00"),
        (Self::Button, "back_01"),
        (Self::RedHover, "back_02"),
        (Self::Red, "back_03"),
        (Self::GreenHover, "back_04"),
        (Self::Green, "back_05"),
        (Self::ButtonEdge, "rahm_00"),
        (Self::RedEdge, "rahm_01"),
        (Self::GreenEdge, "rahm_02"),
        (Self::LightEdge, "rahm_03"),
        (Self::LightHover, "back_06"),
        (Self::Light, "back_07"),
    ];
}

pub(crate) struct Sprite {
    pub shape: Shape,
    pub width: i32,
    pub hotspot: (i32, i32),
}

pub(crate) struct Theme {
    pub id: String,
    pub hud: Option<std::sync::Arc<crate::assets::visual::hud::Art>>,
    images: Vec<Sprite>,
    tiles: Vec<Tile>,
}

impl Theme {
    pub fn image(&self, role: Ornament) -> &Sprite {
        &self.images[role as usize]
    }
    pub fn tile(&self, role: Panel) -> &Tile {
        &self.tiles[role as usize]
    }
    pub(super) fn load(desk: &Archive, io: &Archive, nation: Option<&str>) -> Result<Self> {
        let registry = Registry::default();
        let (id, optional) = registry.resolve(None, nation);
        let mut images = Vec::new();
        for &(role, name) in Ornament::GOLD {
            let load = |name: &str| {
                let mut r = desk.record(name, 2)?;
                let mut header = super::Reader(r.0);
                let x = header.word()? as i16;
                let (width, shape) = super::bitmap(&mut r, false)?;
                if matches!(
                    role,
                    Ornament::Frame640 | Ornament::Frame800 | Ornament::Frame1024
                ) && (width <= 2 * END_CAP || shape.height <= (2 * END_CAP) as usize)
                {
                    return Err(super::invalid("desktop mask lacks a repeatable interior"));
                }
                Ok(Sprite {
                    hotspot: (x.into(), shape.hot_y),
                    width,
                    shape,
                })
            };
            let base = load(name)?;
            images.push(resolve_asset(
                base,
                optional.and_then(|o| o.sprites.get(&role)),
                load,
            ));
        }
        let mut tiles = Vec::new();
        for &(role, name) in Panel::GOLD {
            let archive = if name.starts_with("back_") || name.starts_with("rahm_") {
                io
            } else {
                desk
            };
            tiles.push(resolve_asset(
                archive.tile(name)?,
                optional.and_then(|o| o.tiles.get(&role)),
                |n| archive.tile(n),
            ));
        }
        Ok(Self {
            id: id.into(),
            hud: None,
            images,
            tiles,
        })
    }
}

#[cfg(test)]
pub(crate) fn gold_reference(root: &std::path::Path) -> Result<Vec<Shape>> {
    let archive = Archive::load(root, "DATA/RESOURCE")?;
    ["dskbobol", "dskbobor", "dskbobul", "dskbobur"]
        .into_iter()
        .map(|name| archive.sprite(name))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_theme_and_partial_overrides() {
        let mut registry = Registry::default();
        for player in [
            None,
            Some("0"),
            Some("1"),
            Some("2"),
            Some("3"),
            Some("mod:unknown"),
        ] {
            assert_eq!(registry.resolve(None, player).0, GOLD);
        }
        registry.nations.insert("test:nation", "test:partial");
        let mut partial = Overrides::default();
        partial.sprites.insert(Ornament::LowerRight, "synthetic");
        registry.themes.insert("test:partial", partial);
        let nation = Some("test:nation");
        assert_eq!(registry.resolve(Some(GOLD), nation).0, GOLD);
        let (_, Some(roles)) = registry.resolve(None, nation) else {
            panic!()
        };
        let resolve = |role| resolve_asset(vec![1], roles.sprites.get(&role), |_| Ok(vec![2]));
        assert_eq!(resolve(Ornament::UpperLeft), [1]);
        assert_eq!(resolve(Ornament::LowerRight), [2]);
        assert_eq!(
            resolve_asset(1, Some(&"missing"), |_| Err(std::io::Error::other(
                "missing"
            ))),
            1
        );
    }
}
