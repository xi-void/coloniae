//! The German Gold executable is a read-only source of data records.
//! File offsets and dimensions are tied to the build in docs/ARCHAEOLOGY.md.
use super::{iff, invalid, read, shapes, Reader, Result, Shape};
use crate::world::WorldRules;
use std::path::Path;

#[derive(Clone, Copy)]
pub(crate) enum Face {
    Lower,
    Right,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Material {
    pub uv: [[i32; 2]; 3],
    pub flat: bool,
}

#[derive(Clone, Copy, Default)]
struct Ground {
    faces: [Material; 2],
    edge: u8,
    map_color: u8,
}

/// Gold DECOR records address two different slot spaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decoration {
    pub mission: Option<u8>,
    pub image: usize,
    pub shadow: usize,
}

/// An unbound map preview uses the catalogue. Gold play selects one archive
/// for the session, and some modes deliberately select none.
#[derive(Clone, Copy)]
pub(crate) enum MissionArt {
    Catalogue,
    Active(Option<usize>),
}

struct Tables {
    rules: WorldRules,
    ground: [Ground; 23],
    blends: [[bool; 14]; 14],
    decor: [Decoration; 51],
    tree_colors: [u8; 9],
}

impl Tables {
    fn parse(exe: &[u8], set: usize) -> Result<Self> {
        let rules = WorldRules::parse(exe)?;
        let mut ground = [Ground::default(); 23];
        let mut records = Reader(&exe[0x1c9a14..]);
        for g in &mut ground {
            let mut row = Reader(records.take(10)?);
            row.take(2)?;
            let texture = usize::from(row.word()?);
            g.edge = row.0[2 * set];
            if texture >= 24 || g.edge > 4 {
                return Err(invalid("invalid ground table"));
            }
            let mut uv = Reader(&exe[0x1c9d48 + 29 * texture..]);
            for face in &mut g.faces {
                for p in &mut face.uv {
                    *p = [i32::from(uv.word()?), i32::from(uv.word()?)];
                }
            }
            let flat = uv.word()?;
            if flat > 1 {
                return Err(invalid("invalid lighting mode"));
            }
            // The game reads the first color byte in every terrain set.
            // 255 refers to the game's water swatch, zero to the texture.
            g.map_color = match uv.byte()? {
                255 => exe[0x1cc9f0],
                c => c,
            };
            for face in &mut g.faces {
                face.flat = flat == 1;
            }
        }
        let mut blends = [[false; 14]; 14];
        for (i, row) in blends.iter_mut().enumerate() {
            for (j, blend) in row.iter_mut().enumerate() {
                let v = exe[0x1c9afc + (i * 3 + set) * 14 + j];
                if v > 1 {
                    return Err(invalid("invalid blend flag"));
                }
                *blend = v == 0;
            }
        }
        // The last four records are uninitialized, not aliases of mission zero.
        let mut decor = [Decoration {
            mission: None,
            image: 0,
            shadow: 0,
        }; 51];
        let mut entries = Reader(&exe[0x1cc4cc..]);
        for entry in &mut decor {
            let mut record = Reader(entries.take(9)?);
            let file = record.byte()?;
            let base = match file {
                255 => 500,
                0..=4 => 0,
                _ => return Err(invalid("unknown decoration list")),
            };
            *entry = Decoration {
                mission: (file != 255).then_some(file),
                image: base + usize::from(record.word()?),
                shadow: base + usize::from(record.word()?),
            };
        }
        Ok(Self {
            rules,
            ground,
            blends,
            decor,
            tree_colors: std::array::from_fn(|i| exe[0x1cc26c + 4 * i + 2]),
        })
    }
}

pub struct Graphics {
    pub(crate) set: u8,
    pub(crate) pack: Option<std::sync::Arc<super::visual::Pack>>,
    pub(crate) hud: Option<std::sync::Arc<super::visual::hud::Art>>,
    tables: Tables,
    pub(crate) page: Vec<u8>,
    pub(crate) shades: Vec<u8>,
    pub(crate) palette: [u32; 256],
    pub(crate) shadow: [u8; 256],
    pub(crate) smoke: [u8; 256],
    pub(crate) fire_smoke: [u8; 256],
    pub(crate) highlight: [u8; 256],
    pub(crate) panel_shade: [u8; 256],
    pub(crate) shapes: Vec<Option<Shape>>,
    pub(crate) carry: [usize; 31],
    pub(crate) missions: Vec<Vec<Option<Shape>>>,
    pub(crate) boats: Vec<Option<Shape>>,
}

impl Graphics {
    pub fn with_visuals(mut self, visuals: &super::Visuals) -> Self {
        self.pack = visuals.for_set(self.set);
        self.hud.clone_from(&visuals.hud);
        self
    }
    pub(crate) fn shape(&self, slot: usize) -> Option<&Shape> {
        self.shapes.get(slot)?.as_ref()
    }
    /// Reproduce the base-list-only frames captured before M006.
    /// Normal loading and every executable mode include mission scenery.
    pub fn without_mission_scenery(mut self) -> Self {
        self.missions.clear();
        self
    }

    pub fn rules(&self) -> &WorldRules {
        &self.tables.rules
    }

    pub fn load(root: &Path, set: u8) -> Result<Self> {
        if set > 2 {
            return Err(invalid("unknown texture set"));
        }
        let file = set + 5;
        let exe = super::records(root)?;
        let tables = Tables::parse(&exe, set.into())?;
        let mut carry = [0; 31];
        for (i, p) in carry.iter_mut().enumerate() {
            *p = Reader(&exe[0x1cb4b8 + i * 5..]).word()? as usize;
            if *p > 33 {
                return Err(invalid("invalid ware carrier picture"));
            }
        }
        let page = iff::texture(&read(&root.join(format!("GFX/TEXTURES/TEX{file}.LBM")))?)?;
        let shades = read(&root.join(format!("DATA/TEXTURES/GOU{file}.DAT")))?;
        if shades.len() != 65536 {
            return Err(invalid("expected 65536 shade entries"));
        }
        let rgb = iff::palette(&read(&root.join(format!("GFX/PALETTE/PAL{file}.BBM")))?)?;
        let palette = dac(rgb);
        let shadow = remap(&rgb, |src| src.map(|channel| i32::from(channel) * 3 / 4));
        let grey = remap(&rgb, |src| {
            let mean = src.into_iter().map(i32::from).sum::<i32>() / 3;
            [(mean * 5 / 4).min(255); 3]
        });
        let panel_shade = shadow.map(|s| grey[shadow[s as usize] as usize]);
        let shapes = shapes::load(&read(&root.join(format!("DATA/MAP_{set}_Z.LST")))?)?;
        let mut missions = Vec::new();
        // All initialized DECOR records and shipped HQ overrides stop at
        // MIS4. MIS5 is archival art, with no installed scenario binding.
        for file in 0..=4 {
            let bytes = read(&root.join(format!("DATA/MIS{file}BOBS.LST")))?;
            let list = shapes::pictures(&bytes, if file < 2 { 100 } else { 20 })?;
            for item in tables.decor.iter().filter(|d| d.mission == Some(file)) {
                for (slot, shadow) in [(item.image, false), (item.shadow, true)] {
                    let s = list
                        .get(slot)
                        .and_then(Option::as_ref)
                        .ok_or_else(|| invalid("missing mission decoration"))?;
                    if s.spans.is_empty() || s.spans.iter().any(|r| r.pixels.is_empty() != shadow) {
                        return Err(invalid("wrong mission sprite type"));
                    }
                }
            }
            missions.push(list);
        }
        Ok(Self {
            set,
            pack: None,
            hud: None,
            missions,
            boats: shapes::ships(&read(&root.join("DATA/BOOT_Z.LST"))?)?,
            carry,
            tables,
            page,
            shades,
            palette,
            shadow,
            // Fire uses GAMECTL shade 5, a dark monochrome remap.
            fire_smoke: remap(&rgb, |src| {
                let mean = src.into_iter().map(i32::from).sum::<i32>() / 3;
                [mean * 3 / 4; 3]
            }),
            // GAMECTL shade 4 applies grey before 8.8 scale and clipping.
            smoke: remap(&rgb, |src| {
                let mean = src.into_iter().map(i32::from).sum::<i32>() / 3;
                [(mean * 2).min(255); 3]
            }),
            highlight: remap(&rgb, |src| {
                src.map(|channel| (i32::from(channel) * 5 / 4).min(255))
            }),
            panel_shade,
            shapes,
        })
    }

    pub(crate) fn material(&self, ground: u8, face: Face) -> Material {
        self.tables.ground[usize::from(ground)].faces[face as usize]
    }

    /// Gold samples the first UV of the right triangle's texture record,
    /// even though that UV belongs to the lower face.
    pub(crate) fn map_color(&self, ground: u8, light: u8, object: u16) -> u8 {
        if object & 0xfc38 == 0xc430 {
            let kind = usize::from((object >> 6) & 15);
            if let Some(&c) = self.tables.tree_colors.get(kind).filter(|&&c| c != 0) {
                return c;
            }
        }
        let g = self.tables.ground[usize::from(ground)];
        let face = g.faces[Face::Lower as usize];
        let c = if g.map_color == 0 {
            let [u, v] = face.uv[0];
            self.page[((v & 0xff00) + (u >> 8)) as usize]
        } else {
            g.map_color
        };
        if face.flat {
            c
        } else {
            self.shades[usize::from(light) * 256 + usize::from(c)]
        }
    }

    pub(crate) fn blend(&self, current: u8, adjacent: u8) -> Option<(Material, usize)> {
        let kind = |texture: u8| self.tables.rules.grounds[usize::from(texture)] as usize;
        let b = self.tables.ground[usize::from(adjacent)];
        if current == adjacent || !self.tables.blends[kind(current)][kind(adjacent)] {
            return None;
        }
        let v = (176 + 16 * i32::from(b.edge)) << 8;
        Some((
            Material {
                uv: [[192 << 8, v], [255 << 8, v], [224 << 8, v + (15 << 8)]],
                flat: b.edge == 4,
            },
            usize::from(b.edge),
        ))
    }

    pub fn decoration(&self, object: u16) -> Option<Decoration> {
        if object & 0xfc00 != 0xc800 {
            return None;
        }
        self.tables.decor.get(usize::from(object & 255)).copied()
    }

    pub(crate) fn mission_shape(&self, file: usize, index: usize) -> Option<&Shape> {
        self.missions.get(file)?.get(index)?.as_ref()
    }
    pub(crate) fn scenery(
        &self,
        object: u16,
        phase: u8,
    ) -> Option<(Option<&Shape>, Option<&Shape>)> {
        self.scenery_in(object, phase, MissionArt::Catalogue)
    }

    pub(crate) fn scenery_in(
        &self,
        object: u16,
        phase: u8,
        mission: MissionArt,
    ) -> Option<(Option<&Shape>, Option<&Shape>)> {
        let id = usize::from(object);
        let (image, mask) = match id & 0xfc00 {
            0xc400 => {
                let stage = (id >> 4) & 3;
                let pose = if id & 8 != 0 {
                    11 + stage
                } else if stage == 3 {
                    (id + usize::from(phase)) & 7
                } else {
                    8 + stage
                };
                let offset = ((id >> 6) & 15) * 15 + pose;
                (200 + offset, 350 + offset)
            }
            0xc800 => {
                let d = self.decoration(object)?;
                if let Some(file) = d.mission {
                    let active = match mission {
                        MissionArt::Catalogue => usize::from(file),
                        MissionArt::Active(selected) => selected?,
                    };
                    let list = self.missions.get(active)?;
                    return Some((
                        list.get(d.shadow).and_then(Option::as_ref),
                        list.get(d.image).and_then(Option::as_ref),
                    ));
                }
                (d.image, d.shadow)
            }
            0xd000 => {
                let offset = ((id >> 8) & 3) * 5 + (id & 7);
                (532 + offset, 632 + offset)
            }
            0xd400 if matches!(id & 127, 31 | 36 | 41 | 47 | 48) => {
                (500 + (id & 127), 600 + (id & 127))
            }
            0xcc00 => {
                let offset = ((id >> 8) & 3) * 6 + (id & 7);
                (515 + offset, 615 + offset)
            }
            _ => return None,
        };
        let get = |n| self.shapes.get(n).and_then(Option::as_ref);
        Some((get(mask), get(image)))
    }
}

pub(super) fn dac(rgb: [[u8; 3]; 256]) -> [u32; 256] {
    // Simulate the six-bit VGA DAC and expand it to full-range RGB.
    rgb.map(|color| {
        color.into_iter().fold(0u32, |acc, v| {
            let six = u32::from(v >> 2);
            (acc << 8) | ((six << 2) | (six >> 4))
        })
    })
}

pub(super) fn remap(colors: &[[u8; 3]; 256], filter: impl Fn([u8; 3]) -> [i32; 3]) -> [u8; 256] {
    colors.map(|src| {
        let target = filter(src);
        (0..256)
            .min_by_key(|&index| {
                let candidate = colors[index];
                let diff =
                    |i: usize, weight: i32| ((target[i] - i32::from(candidate[i])) * weight).pow(2);
                diff(0, 29) + diff(1, 65) + diff(2, 15)
            })
            .unwrap() as u8
    })
}
