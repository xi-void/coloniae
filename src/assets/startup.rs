//! Setup images keep their own DAC palette. The world mask contains
//! one-based mission IDs, not colors or simulation terrain.
use super::{graphics, iff, invalid, read, Mission, Result};
use std::path::Path;

pub(crate) struct Picture {
    pub pixels: Vec<u8>,
    pub palette: [u32; 256],
    pub disabled: [u8; 256],
}

impl Picture {
    pub fn setup(root: &Path, number: u16) -> Result<Self> {
        Self::open(&root.join(format!("GFX/PICS/SETUP{number:03}.LBM")))
    }
    fn open(path: &Path) -> Result<Self> {
        let bytes = read(path)?;
        let colors = iff::palette(&bytes)?;
        // MENU::LoadPicture and CONTROL::Grey apply the menu palette
        // remap twice, independently of the in-game shading tables.
        let shade = graphics::remap(&colors, |rgb| {
            let mean = rgb.into_iter().map(i32::from).sum::<i32>() / 3;
            [(mean * 224) >> 8; 3]
        });
        Ok(Self {
            disabled: shade.map(|i| shade[i as usize]),
            pixels: iff::page(&bytes, 640, 480)?,
            palette: graphics::dac(colors),
        })
    }
    pub fn loading(
        root: &Path,
        set: u8,
        mission: Option<(bool, u8)>,
        phase: usize,
    ) -> Result<Self> {
        if let Some((true, n)) = mission {
            let exe = read(&root.join("S2.EXE"))?;
            let rec = Mission::world_record(&exe, n)?;
            let raw = rec[43..].split(|&b| b == 0).next().unwrap();
            let name = std::str::from_utf8(raw).map_err(|_| invalid("invalid loading picture"))?;
            if !name
                .strip_suffix(".lbm")
                .is_some_and(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_alphabetic()))
            {
                return Err(invalid("invalid mission picture path"));
            }
            return Self::open(
                &root
                    .join("GFX/PICS/MISSION")
                    .join(name.to_ascii_uppercase()),
            );
        }
        let number = match set {
            0 => [801, 802, 803, 805, 806][phase % 5],
            1 => 804,
            2 => 810 + (phase % 2) as u16,
            _ => return Err(invalid("invalid loading landscape")),
        };
        Self::setup(root, number)
    }
}

pub(crate) struct Region {
    pub selected: (i32, i32),
    pub completed: (i32, i32),
}

pub(crate) struct Atlas {
    pub regions: Vec<Region>,
    pub pixels: Vec<u8>,
    mask: Vec<u8>,
    shade: [u8; 256],
}
impl Atlas {
    pub fn load(root: &Path) -> Result<Self> {
        let image = |name| iff::page(&read(&root.join("GFX/PICS").join(name))?, 512, 340);
        let mask = image("WORLDMSK.LBM")?;
        if mask.iter().any(|&n| n > 9) {
            return Err(invalid("invalid mission selection mask"));
        }
        let colors = iff::palette(&read(&root.join("GFX/PALETTE/PAL5.BBM"))?)?;
        let shade = graphics::remap(&colors, |rgb| rgb.map(|c| i32::from(c) / 2));
        let exe = read(&root.join("S2.EXE"))?;
        let mut regions = Vec::new();
        for n in 1..=9 {
            let rec = Mission::world_record(&exe, n)?;
            let pos = |offset: usize| {
                let v = |i: usize| i32::from_le_bytes(rec[i..i + 4].try_into().unwrap());
                let (x, y) = (v(offset), v(offset + 4));
                if !(0..512).contains(&x) || !(0..340).contains(&y) {
                    return Err(invalid("mission icon outside world map"));
                }
                Ok((64 + x, 30 + y))
            };
            regions.push(Region {
                selected: pos(27)?,
                completed: pos(35)?,
            });
        }
        Ok(Self {
            regions,
            pixels: image("WORLD.LBM")?,
            mask,
            shade,
        })
    }
    pub fn hit(&self, (x, y): (i32, i32), open: u16) -> Option<u8> {
        if !(64..576).contains(&x) || !(30..370).contains(&y) {
            return None;
        }
        let id = self.mask[((y - 30) * 512 + x - 64) as usize];
        (id > 0 && open & (1 << (id - 1)) != 0).then_some(id)
    }
    pub fn pixel(&self, i: usize, open: u16) -> u8 {
        let c = self.pixels[i];
        let id = self.mask[i];
        let shade = self.shade[c as usize];
        if id != 0 && open & (1 << (id - 1)) == 0 && shade != 0 {
            shade
        } else {
            c
        }
    }
}
