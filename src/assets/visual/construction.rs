//! Fixed, independently bounded RGBA sheets. The shared controls use desktop
//! pixels. Map cells and road texels use the world camera.
use super::{Image, Level, Origin, Result};
use crate::assets::visual::Directory;
use crate::render::Zoom;

// Atlas order, including the different Gold ordering of mine hover and helper.
pub(crate) const SLOTS: [usize; 23] = [
    50, 51, 52, 53, 54, 55, 40, 42, 43, 44, 41, 45, 20, 21, 22, 60, 61, 62, 63, 64, 65, 66, 67,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Control {
    Flag,
    Small,
    Medium,
    Large,
    Mine,
    Harbor,
    Landing,
    Trail,
    Boat,
    RemoveFlag,
    RemoveRoad,
    Compass,
    Road,
    RoadPressed,
    Wait,
    Cancel,
}

impl Control {
    pub const ALL: [Self; 16] = {
        use Control::*;
        [
            Flag,
            Small,
            Medium,
            Large,
            Mine,
            Harbor,
            Landing,
            Trail,
            Boat,
            RemoveFlag,
            RemoveRoad,
            Compass,
            Road,
            RoadPressed,
            Wait,
            Cancel,
        ]
    };

    pub fn hotspot(self) -> Option<[i32; 2]> {
        match self {
            Self::Road => Some([10, 7]),
            Self::RoadPressed => Some([10, 6]),
            Self::Wait => Some([16, 16]),
            _ => None,
        }
    }

    pub fn cell(self, sheet: &Image, pixels: usize) -> Level {
        let side = sheet.w / 4;
        let rect = [
            self as usize % 4 * side,
            self as usize / 4 * side,
            side,
            side,
        ];
        let anchor = self
            .hotspot()
            .unwrap_or_default()
            .map(|n| (n * pixels as i32 + 16) / 32);
        sheet.level(rect, [pixels; 2], anchor, None)
    }
}

// 150% has an exact 2:1 reduction from 3x. Integral magnifications use
// their native sheet. Smaller markers use the area filter within a cell.
pub(crate) fn density(zoom: Zoom) -> usize {
    match u16::from(zoom) {
        150 => 3,
        200 => 2,
        _ => 1,
    }
}

pub(crate) struct Construction {
    pub map_paths: [String; 3],
    pub control_paths: [String; 3],
    pub origin: Origin,
    pub controls: [Image; 3],
    markers: Vec<[Level; 6]>,
}

// Keep the opened paths for provenance checks and the coverage catalogue.
fn sheets(
    root: &Directory,
    dir: &str,
    name: &str,
    w: usize,
    h: usize,
) -> Result<([String; 3], [Image; 3])> {
    let paths = [1, 2, 3].map(|d| format!("{dir}/{name}-{d}x.png"));
    let open = |d: usize| Image::atlas(root, &paths[d - 1], w * d, h * d);
    let images = [open(1)?, open(2)?, open(3)?];
    Ok((paths, images))
}

impl Construction {
    pub(super) fn load(root: &Directory, dir: &str, origin: Origin) -> Result<Self> {
        let (map_paths, maps) = sheets(root, dir, "map", 240, 160)?;
        let (control_paths, controls) = sheets(root, dir, "interface", 128, 128)?;
        let markers = (0..SLOTS.len())
            .map(|i| {
                Zoom::ALL.map(|zoom| {
                    let d = density(zoom);
                    let side = 40 * d;
                    let rect = [i % 6 * side, i / 6 * side, side, side];
                    let percent = usize::from(u16::from(zoom));
                    let anchor = [20, 28].map(|n| (n * percent / 100) as i32);
                    maps[d - 1].level(rect, [40 * percent / 100; 2], anchor, None)
                })
            })
            .collect();
        Ok(Self {
            map_paths,
            control_paths,
            origin,
            markers,
            controls,
        })
    }

    pub fn marker(&self, slot: usize, zoom: Zoom) -> Option<&Level> {
        let index = SLOTS.iter().position(|&s| s == slot)?;
        Some(&self.markers[index][zoom.level()])
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RoadSpec {
    pub greenland: String,
    #[serde(default)]
    pub origin: Origin,
}

pub(crate) struct Roads {
    pub paths: [String; 3],
    pub origin: Origin,
    pub levels: [Level; 3],
}

impl RoadSpec {
    pub(super) fn load(self, root: &Directory) -> Result<Roads> {
        let (paths, sheets) = sheets(root, &self.greenland, "roads", 64, 64)?;
        Ok(Roads {
            paths,
            origin: self.origin,
            levels: sheets.map(|s| s.level([0, 0, s.w, s.h], [s.w, s.h], [0; 2], None)),
        })
    }
}
