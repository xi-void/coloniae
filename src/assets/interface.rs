//! Named records from the German desktop and icon archives.
use super::{invalid, read, shapes, Graphics, Reader, Result, Shape};
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) struct Tile {
    pub w: usize,
    pub pixels: Vec<u8>,
}

type Glyphs = Vec<Option<(i32, Shape)>>;

pub struct InterfaceArt {
    pub(crate) sprites: BTreeMap<&'static str, Shape>,
    pub(crate) tiles: BTreeMap<&'static str, Tile>,
    pub(crate) icons: BTreeMap<u8, Shape>,
    pub(crate) font: Glyphs,
    pub(crate) numbers: Glyphs,
    pub(crate) buildings: Vec<Option<Shape>>,
    pub(crate) wares: [usize; 31],
    pub(crate) jobs: [(usize, usize); 30],
}

struct Archive {
    bytes: Vec<u8>,
    records: BTreeMap<String, (usize, usize, u16)>,
}

impl Archive {
    fn load(root: &Path, name: &str) -> Result<Self> {
        Self::parse(
            &read(&root.join(format!("{name}.IDX")))?,
            read(&root.join(format!("{name}.DAT")))?,
        )
    }

    fn parse(index: &[u8], bytes: Vec<u8>) -> Result<Self> {
        let mut r = Reader(index);
        let count = r.length()?;
        if count == 0 || count > 1024 || r.0.len() != count * 28 {
            return Err(invalid("invalid desktop index length"));
        }
        let mut records = BTreeMap::new();
        let mut end = bytes.len();
        for row in r.0.rchunks_exact(28) {
            let mut item = Reader(row);
            let name = item.take(16)?.split(|&b| b == 0).next().unwrap();
            let name = std::str::from_utf8(name)
                .map_err(|_| invalid("invalid desktop name"))?
                .to_ascii_lowercase();
            let start = item.length()?;
            item.take(6)?;
            let kind = item.word()?;
            if start + 2 > end
                || name.is_empty()
                || records.insert(name, (start, end, kind)).is_some()
            {
                return Err(invalid("invalid desktop record"));
            }
            end = start;
        }
        Ok(Self { bytes, records })
    }

    fn record(&self, name: &str, tag: u16) -> Result<Reader<'_>> {
        let &(start, end, kind) = self
            .records
            .get(name)
            .ok_or_else(|| invalid(format!("missing desktop record {name}")))?;
        if kind != tag {
            return Err(invalid("unexpected desktop type"));
        }
        let mut r = Reader(&self.bytes[start..end]);
        r.tag(tag)?;
        Ok(r)
    }

    fn tile(&self, name: &str) -> Result<Tile> {
        let mut r = self.record(name, 14)?;
        let pixels = r.memory()?;
        r.take(4)?;
        let w = usize::from(r.word()?);
        let h = usize::from(r.word()?);
        if w == 0 || h == 0 || w * h != pixels.len() {
            return Err(invalid("bad tile dimensions"));
        }
        Ok(Tile {
            w,
            pixels: pixels.to_vec(),
        })
    }

    fn sprite(&self, name: &str) -> Result<Shape> {
        Ok(bitmap(&mut self.record(name, 2)?, false)?.1)
    }

    fn font(&self, name: &str) -> Result<Glyphs> {
        let mut r = self.record(name, 3)?;
        r.take(2)?;
        let mut glyphs = Vec::new();
        for _ in 32..=255 {
            glyphs.push(match r.word()? {
                0 => None,
                4 => Some(bitmap(&mut r, true)?),
                _ => return Err(invalid("unknown glyph type")),
            });
        }
        Ok(glyphs)
    }
}

fn bitmap(r: &mut Reader<'_>, glyph: bool) -> Result<(i32, Shape)> {
    let x = i32::from(r.word()? as i16);
    let y = i32::from(r.word()? as i16);
    r.take(4)?;
    let w = usize::from(r.word()?);
    let h = usize::from(r.word()?);
    let bytes = r.memory()?;
    if !(1..=1024).contains(&w) || !(1..=768).contains(&h) {
        return Err(invalid("bad desktop bitmap dimensions"));
    }
    let shape = if glyph {
        shapes::decode_flag(bytes, w, h, x, y)?
    } else {
        shapes::decode(bytes, w, h, x, y, false)?
    };
    Ok((w as i32, shape))
}

impl InterfaceArt {
    pub fn load(root: &Path, gfx: &Graphics) -> Result<Self> {
        let desk = Archive::load(root, "DATA/RESOURCE")?;
        let io = Archive::load(root, "DATA/IO/IO")?;
        let mut sprites = BTreeMap::new();
        for name in [
            "msk10_1", "dskbobol", "dskbobor", "dskbobul", "dskbobur", "dskbobic", "handa",
            "handb", "handc", "handk", "handl",
        ] {
            sprites.insert(name, desk.sprite(name)?);
        }
        let mut tiles = BTreeMap::new();
        for name in [
            "titleact", "leftbord", "rghtbord", "leftfram", "rghtfram", "bottfram", "patter01",
            "closicup", "dmmyicup",
        ] {
            tiles.insert(name, desk.tile(name)?);
        }
        for name in [
            "back_00", "back_01", "back_02", "back_03", "back_04", "back_05", "rahm_00", "rahm_01",
            "rahm_02",
        ] {
            tiles.insert(name, io.tile(name)?);
        }
        let mut icons = BTreeMap::new();
        for id in [1, 14, 32, 44, 47, 52, 65, 66, 76, 77, 92, 100, 174] {
            icons.insert(id, io.sprite(&format!("iocon_{id:03}"))?);
        }
        let buildings = shapes::pictures(&read(&root.join("DATA/MBOB/ROM_ICON.LST"))?, 50)?;
        if buildings[17].is_none() || buildings[33].is_none() {
            return Err(invalid("missing Roman building icons"));
        }
        let exe = read(&root.join("S2.EXE"))?;
        crate::world::WorldRules::parse(&exe)?;
        let mut wares = [0; 31];
        for (i, slot) in wares.iter_mut().enumerate() {
            *slot = 2200 + usize::from(Reader(&exe[0x1cb4ba + i * 5..]).word()?);
            if *slot >= 2298 || gfx.shape(*slot).is_none() {
                return Err(invalid("invalid inventory icon"));
            }
        }
        let mut jobs = [(0, 0); 30];
        let mut seen = [false; 30];
        for (i, item) in jobs.iter_mut().enumerate() {
            let job = usize::from(exe[0x1cb498 + i]);
            if job >= 30 || seen[job] {
                return Err(invalid("invalid occupation order"));
            }
            seen[job] = true;
            let slot = 2300 + usize::from(exe[0x1cb971 + job * 8]);
            if slot >= 2330 || gfx.shape(slot).is_none() {
                return Err(invalid("invalid occupation icon"));
            }
            *item = (job, slot);
        }
        for slot in (20..=22)
            .chain(40..=45)
            .chain(50..=55)
            .chain(60..=67)
            .chain([2298, 2299])
        {
            if gfx.shape(slot).is_none() {
                return Err(invalid(format!("missing marker {slot}")));
            }
        }
        Ok(Self {
            sprites,
            tiles,
            icons,
            buildings,
            wares,
            jobs,
            font: desk.font("font11")?,
            numbers: desk.font("font09")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_records() {
        let mut row = [0; 32];
        row[0] = 1;
        row[4] = b'a';
        row[30] = 14;
        assert!(Archive::parse(&row[..31], vec![]).is_err());
        assert!(Archive::parse(&row, vec![14]).is_err());
        let a = Archive::parse(&row, vec![14, 0, 1, 0, 255, 255, 255, 255]).unwrap();
        assert!(a.sprite("a").is_err());
        assert!(a.tile("a").is_err());
        assert!(a.tile("b").is_err());
    }
}
