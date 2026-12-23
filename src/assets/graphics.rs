//! The German Gold executable is a read-only source of data records.
//! File offsets and dimensions are tied to the build in docs/ARCHAEOLOGY.md.
use super::{iff, invalid, read, shapes, Reader, Result, Shape};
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
    kind: usize,
    edge: u8,
}

struct Tables {
    ground: [Ground; 23],
    blends: [[bool; 14]; 14],
    decor: [Option<(usize, usize)>; 55],
}

impl Tables {
    fn parse(exe: &[u8], set: usize) -> Result<Self> {
        if exe.len() != 1_939_570
            || !exe[0x141645..].starts_with(b"15:21:40\0Aug 11 1997")
            || !exe[0x140c17..].starts_with(b"Die Siedler II Gold Edition V1.51")
        {
            return Err(invalid(
                "expected the German Gold V1.51 August 1997 data layout in S2.EXE",
            ));
        }
        let mut ground = [Ground::default(); 23];
        let mut records = Reader(&exe[0x1c9a14..]);
        for g in &mut ground {
            let mut row = Reader(records.take(10)?);
            g.kind = usize::from(row.byte()?);
            row.byte()?;
            let texture = usize::from(row.word()?);
            g.edge = row.0[2 * set];
            if g.kind >= 14 || texture >= 24 || g.edge > 4 {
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
        let mut decor = [None; 55];
        let mut entries = Reader(&exe[0x1cc4cc..]);
        for entry in &mut decor {
            let mut record = Reader(entries.take(9)?);
            // Mission-specific lists are outside the terrain viewer.
            if record.byte()? == 255 {
                *entry = Some((
                    500 + usize::from(record.word()?),
                    500 + usize::from(record.word()?),
                ));
            }
        }
        Ok(Self {
            ground,
            blends,
            decor,
        })
    }
}

pub struct Graphics {
    tables: Tables,
    pub(crate) page: Vec<u8>,
    pub(crate) shades: Vec<u8>,
    pub(crate) palette: [u32; 256],
    pub(crate) shadow: [u8; 256],
    shapes: Vec<Option<Shape>>,
}

impl Graphics {
    pub fn load(root: &Path, set: u8) -> Result<Self> {
        if set > 2 {
            return Err(invalid("unknown texture set"));
        }
        let file = set + 5;
        let tables = Tables::parse(&read(&root.join("S2.EXE"))?, set.into())?;
        let page = iff::texture(&read(&root.join(format!("GFX/TEXTURES/TEX{file}.LBM")))?)?;
        let shades = read(&root.join(format!("DATA/TEXTURES/GOU{file}.DAT")))?;
        if shades.len() != 65536 {
            return Err(invalid("expected 65536 shade entries"));
        }
        let rgb = iff::palette(&read(&root.join(format!("GFX/PALETTE/PAL{file}.BBM")))?)?;
        // Simulate the six-bit VGA DAC and expand it to full-range RGB.
        let palette = rgb.map(|color| {
            color.into_iter().fold(0u32, |acc, v| {
                let six = u32::from(v >> 2);
                (acc << 8) | ((six << 2) | (six >> 4))
            })
        });
        let shadow = shadow_table(&rgb);
        let shapes = shapes::load(&read(&root.join(format!("DATA/MAP_{set}_Z.LST")))?)?;
        Ok(Self {
            tables,
            page,
            shades,
            palette,
            shadow,
            shapes,
        })
    }

    pub(crate) fn material(&self, ground: u8, face: Face) -> Material {
        self.tables.ground[usize::from(ground)].faces[face as usize]
    }

    pub(crate) fn blend(&self, current: u8, adjacent: u8) -> Option<Material> {
        let a = self.tables.ground[usize::from(current)];
        let b = self.tables.ground[usize::from(adjacent)];
        if current == adjacent || !self.tables.blends[a.kind][b.kind] {
            return None;
        }
        let v = (176 + 16 * i32::from(b.edge)) << 8;
        Some(Material {
            uv: [[192 << 8, v], [255 << 8, v], [224 << 8, v + (15 << 8)]],
            flat: b.edge == 4,
        })
    }

    pub(crate) fn scenery(
        &self,
        object: u16,
        phase: u8,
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
            0xc800 => (*self.tables.decor.get(id & 255)?)?,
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

fn shadow_table(colors: &[[u8; 3]; 256]) -> [u8; 256] {
    colors.map(|src| {
        let target = src.map(|channel| i32::from(channel) * 3 / 4);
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
