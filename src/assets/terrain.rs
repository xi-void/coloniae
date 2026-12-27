use super::{invalid, read, Reader, Result};
use crate::world::{Layer, Node, World, STORED};
use std::path::Path;

pub struct Map {
    pub world: World,
    pub set: u8,
    pub start: Option<Node>,
    pub header_size: (u16, u16),
}

impl Map {
    /// GAMEFILE::LoadHeader reads a 20-byte Gold string immediately after
    /// the signature. Preserve the glyph codes instead of converting to UTF-8.
    pub fn read_title(path: &Path) -> Result<Vec<u8>> {
        use std::{fs, io::Read};
        if !fs::metadata(path)?.is_file() {
            return Err(invalid("expected WLD file"));
        }
        let mut header = [0; 30];
        fs::File::open(path)?.read_exact(&mut header)?;
        if &header[..10] != b"WORLD_V1.0" {
            return Err(invalid("expected WORLD_V1.0"));
        }
        let title = header[10..].split(|&c| c == 0).next().unwrap();
        if title.is_empty() || title.iter().any(|&c| c < 32) {
            return Err(invalid("invalid WLD title"));
        }
        Ok(title.to_vec())
    }

    pub fn load(path: &Path) -> Result<Self> {
        Self::decode(&read(path)?).map_err(|e| invalid(format!("{}: {e}", path.display())))
    }

    /// Plain WORLD_V1.0 maps only. Retain valid animal records independently
    /// of the stored object planes. Some Gold maps have off-sheet records.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let mut r = Reader(bytes);
        if r.take(10)? != b"WORLD_V1.0" {
            return Err(invalid("expected WORLD_V1.0"));
        }
        r.take(20)?;
        let header_size = (r.word()?, r.word()?);
        let set = r.byte()?;
        if set > 2 {
            return Err(invalid("unknown texture set"));
        }
        r.take(21)?;
        let x = i32::from(r.word()?);
        r.take(12)?;
        let y = i32::from(r.word()?);
        r.take(12 + 8 + 250 * 9)?;
        if r.0.starts_with(&[0, 0, 0x11, 0x27]) {
            return Err(invalid("expected object 10001, found 0 before WORLD (shifted map layout, no safe elevation recovery enabled)"));
        }
        r.tag(10001)?;
        let rect = r.take(8)?;
        if rect[..4] != [0; 4] {
            return Err(invalid("expected a plain zero-origin WORLD"));
        }
        // WORLD::Publish takes precedence over possible header size hints.
        let mut dims = Reader(&rect[4..]);
        let mut world = World::new(dims.word()?, dims.word()?)
            .ok_or_else(|| invalid("unsupported WORLD dimensions"))?;
        for layer in STORED {
            r.tag(10000)?;
            if r.take(8)? != rect {
                return Err(invalid(format!("inconsistent {layer:?} rectangle")));
            }
            let data = r.memory()?;
            let plane = world.plane_mut(layer);
            if data.len() != plane.len() {
                return Err(invalid(format!("wrong {layer:?} length")));
            }
            if matches!(layer, Layer::Lower | Layer::Right) && data.iter().any(|b| b & 63 >= 23) {
                return Err(invalid("ground id outside the Gold terrain table"));
            }
            plane.copy_from_slice(data);
        }
        loop {
            let code = r.byte()?;
            if code == 0xff {
                break;
            }
            let n = Node {
                // GetFigure and PutFigure take signed 16-bit coordinates.
                // Keep the original position for historical save matching.
                x: i32::from(r.word()? as i16),
                y: i32::from(r.word()? as i16),
            };
            // WLD editor species are numbered differently from map figures.
            let kind = match code {
                1 => 1,
                2 => 3,
                3 => 4,
                4 => 5,
                5 => 6,
                6 => 8,
                _ => continue,
            };
            if world.animals.len() == 65536 {
                return Err(invalid("too many animal records"));
            }
            world.animals.push((n, kind));
        }
        if !r.0.is_empty() {
            return Err(invalid("trailing bytes after animal terminator"));
        }
        let start = (x < world.width() && y < world.height()).then_some(Node { x, y });
        Ok(Self {
            world,
            set,
            start,
            header_size,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny() -> Vec<u8> {
        let mut data = b"WORLD_V1.0".to_vec();
        data.resize(2342, 0);
        data.extend(10001u16.to_le_bytes());
        let rect = [0, 0, 0, 0, 4, 0, 2, 0];
        data.extend(rect);
        for index in 0..14 {
            data.extend(10000u16.to_le_bytes());
            data.extend(rect);
            data.extend([1, 0, 8, 0, 0, 0]);
            data.extend([index; 8]);
        }
        data.push(255);
        data
    }

    #[test]
    fn uses_world_dimensions_and_skips_scratch() {
        let map = Map::decode(&tiny()).unwrap();
        assert_eq!(map.header_size, (0, 0));
        assert_eq!(map.world.width(), 4);
        assert_eq!(map.world.plane(Layer::Scratch), &[0; 8]);
        assert_eq!(map.world.plane(Layer::Continent), &[13; 8]);
    }

    #[test]
    fn animal_records_preserve_order_and_wrap_both_signed_coordinates() {
        let mut bytes = tiny();
        bytes.pop();
        for code in [1, 2, 3, 4, 5, 6, 6, 0, 7] {
            bytes.extend([code, 3, 0, 1, 0]);
        }
        bytes.extend([3, 4, 0, 1, 0, 2, 255, 255, 2, 0, 255]);
        let map = Map::decode(&bytes).unwrap();
        let n = Node { x: 3, y: 1 };
        assert_eq!(
            map.world.animal_starts(true).collect::<Vec<_>>(),
            [1, 3, 4, 5, 6, 8, 8].map(|kind| (n, kind))
        );
        let records = map.world.animal_starts(false).collect::<Vec<_>>();
        assert_eq!(&records[..7], &[1, 3, 4, 5, 6, 8, 8].map(|kind| (n, kind)));
        assert_eq!(
            &records[7..],
            &[(Node { x: 0, y: 1 }, 4), (Node { x: 3, y: 0 }, 3)]
        );
        assert!(Map::decode(&bytes[..bytes.len() - 2]).is_err());
        bytes.push(255);
        assert!(Map::decode(&bytes).is_err());
    }

    #[test]
    fn rejects_missing_tags_truncation_and_bad_sizes() {
        let data = tiny();
        for end in 0..data.len() {
            assert!(Map::decode(&data[..end]).is_err());
        }
        for i in [0, 2342, 2352, 2358, 2362, 2364] {
            let mut bad = data.clone();
            bad[i] ^= 1;
            assert!(Map::decode(&bad).is_err());
        }
    }
}
