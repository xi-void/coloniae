//! German Gold Z lists. Preserve original slot numbers for frame selection.
use super::{invalid, Reader, Result};

pub(crate) struct Span {
    pub x: i32,
    pub y: i32,
    pub len: usize,
    /// Empty for a shadow, which remaps the destination instead.
    pub pixels: Vec<u8>,
}

type Sizes = [std::sync::OnceLock<Box<[Span]>>; crate::render::Zoom::ALL.len()];

pub(crate) struct Shape {
    pub scales: std::sync::OnceLock<Box<Sizes>>,
    pub height: usize,
    pub hot_y: i32,
    pub spans: Vec<Span>,
}

pub(super) fn load(data: &[u8]) -> Result<Vec<Option<Shape>>> {
    parse(data, 3200, List::Map)
}

/// National map sprites. Building and flag numbers share the same list.
pub struct FlagSprites {
    pub(crate) slots: Vec<Option<Shape>>,
    academy_map: Shape,
    pub(crate) nation: usize,
    pub(crate) set: u8,
}

impl FlagSprites {
    pub fn load(root: &std::path::Path, set: u8) -> Result<Self> {
        Self::national(root, set, 0)
    }

    pub(super) fn national(root: &std::path::Path, set: u8, nation: usize) -> Result<Self> {
        let name = ["ROM", "VIK", "JAP", "AFR"]
            .get(nation)
            .ok_or_else(|| invalid("unknown nation"))?;
        let prefix = match set {
            0 | 1 => "",
            2 => "W",
            _ => return Err(invalid("unknown flag terrain set")),
        };
        let file = format!("{prefix}{name}_Z.LST");
        let count = if set == 2 && nation == 0 { 600 } else { 550 };
        let bytes = super::read(&root.join("DATA/MBOB").join(file))?;
        let mut slots = parse(&bytes, count, List::National)?;
        let file = format!("GFX/PALETTE/PAL{}.BBM", set + 5);
        let palette = super::graphics::dac(super::iff::palette(&super::read(&root.join(file))?)?);
        use super::academy::{sprite, View};
        slots.resize_with(250 + 5 * super::academy::PICTURE, || None);
        slots.push(Some(sprite(&palette, View::Window)?));
        slots.push(None);
        slots.push(Some(sprite(&palette, View::Frame)?));
        if slots[0].is_none() {
            return Err(invalid("missing national border stone"));
        }
        for start in [100, 110, 120, 130, 140, 150] {
            if slots[start..start + 8].iter().any(Option::is_none) {
                return Err(invalid("missing flag frame"));
            }
        }
        Ok(Self {
            slots,
            academy_map: sprite(&palette, View::Map)?,
            nation,
            set,
        })
    }

    /// The workshop and demolition panels retain the original-size portrait.
    pub(crate) fn map_shape(&self, slot: usize) -> Option<&Shape> {
        if slot == 250 + 5 * super::academy::PICTURE {
            Some(&self.academy_map)
        } else {
            self.shape(slot)
        }
    }

    pub(crate) fn shape(&self, slot: usize) -> Option<&Shape> {
        self.slots.get(slot)?.as_ref()
    }

    pub(crate) fn frames(&self, landing: bool, improved: bool, phase: u8) -> [&Shape; 2] {
        let i = (if landing {
            140
        } else if improved {
            120
        } else {
            100
        }) + usize::from(phase & 7);
        [i + 10, i].map(|slot| self.slots[slot].as_ref().unwrap())
    }
}

pub(super) fn ships(data: &[u8]) -> Result<Vec<Option<Shape>>> {
    parse(data, 50, List::Workers)
}
pub(super) fn work_art(data: &[u8]) -> Result<Vec<Option<Shape>>> {
    parse(data, 2600, List::Workers)
}

pub(super) fn pictures(data: &[u8], expected: usize) -> Result<Vec<Option<Shape>>> {
    parse(data, expected, List::Pictures)
}

#[derive(PartialEq, Eq)]
enum List {
    Map,
    National,
    Workers,
    Pictures,
}

fn parse(data: &[u8], expected: usize, list: List) -> Result<Vec<Option<Shape>>> {
    let mut r = Reader(data);
    r.tag(20000)?;
    let count = r.length()?;
    if count != expected {
        return Err(invalid("unexpected Gold shape count"));
    }
    let mut slots = Vec::with_capacity(count);
    for slot in 0..count {
        let shape = if r.word()? == 0 {
            None
        } else {
            let kind = r.word()?;
            match kind {
                5 => {
                    let n = usize::from(r.word()?);
                    r.take(3 * n)?;
                    None
                }
                2 | 4 | 7 => {
                    let hx = i32::from(r.word()? as i16);
                    let hy = i32::from(r.word()? as i16);
                    r.take(4)?;
                    let (w, h) = (usize::from(r.word()?), usize::from(r.word()?));
                    if w == 0 || h == 0 {
                        None
                    } else {
                        let data = r.memory()?;
                        if list == List::Pictures {
                            match kind {
                                2 | 7 => Some(decode(data, w, h, hx, hy, kind == 7)?),
                                _ => None,
                            }
                        } else if list == List::Workers {
                            match kind {
                                4 => Some(decode_flag(data, w, h, hx, hy)?),
                                2 | 7 => Some(decode(data, w, h, hx, hy, kind == 7)?),
                                _ => None,
                            }
                        } else if list == List::National {
                            match (slot, kind) {
                                (0, 4) => Some(decode_flag(data, w, h, hx, hy)?),
                                (250..=451 | 455..=456 | 460..=539, 2 | 7) => {
                                    Some(decode(data, w, h, hx, hy, kind == 7)?)
                                }
                                (100..=107 | 120..=127 | 140..=147, 4) => {
                                    Some(decode_flag(data, w, h, hx, hy)?)
                                }
                                (110..=117 | 130..=137 | 150..=157, 7) => {
                                    Some(decode(data, w, h, hx, hy, true)?)
                                }
                                _ => None,
                            }
                        } else if matches!(slot, 680..=692 | 695 | 740..=747 | 3100 | 3102..=3105 | 3150..=3169)
                            && kind == 4
                        {
                            // MAP_*_Z stores beacon flames, the flying stone and
                            // impact dust with SHADEBOB runs in literal colours.
                            Some(decode_flag(data, w, h, hx, hy)?)
                        } else if (matches!(slot,200..=731|1600..=2073|2180..=2187) && kind != 4)
                            || (matches!(slot,900..=947 | 2530..=2545 | 3101) && kind == 7)
                            || (matches!(slot, 20..=23 | 40..=46 | 50..=55 | 60..=67 | 2200..=2330 | 2350..=2383 | 2500..=2515 | 2524..=2525)
                                && kind == 2)
                        {
                            Some(decode(data, w, h, hx, hy, kind == 7)?)
                        } else {
                            None
                        }
                    }
                }
                _ => {
                    return Err(invalid(format!(
                        "unsupported shape type {kind} in slot {slot}"
                    )))
                }
            }
        };
        slots.push(shape);
    }
    if !r.0.is_empty() {
        return Err(invalid("extra shape records"));
    }
    Ok(slots)
}

// The selected sprite and shadow rows are contiguous in the German Z lists.
// Check the offset table so malformed rows cannot cause unbounded re-decoding.
pub(super) fn decode(
    data: &[u8],
    w: usize,
    h: usize,
    hx: i32,
    hy: i32,
    shadow: bool,
) -> Result<Shape> {
    let mut r = Reader(data);
    let mut table = Reader(r.take(h * 2)?);
    let mut spans = Vec::new();
    for row in 0..h {
        if usize::from(table.word()?) != data.len() - r.0.len() {
            return Err(invalid("inconsistent sprite row offset"));
        }
        let mut x = 0;
        loop {
            let len = usize::from(r.byte()?);
            if len == 255 {
                break;
            }
            let pixels = if shadow {
                Vec::new()
            } else {
                r.take(len)?.to_vec()
            };
            if len != 0 {
                spans.push(Span {
                    x: x as i32 - hx,
                    y: row as i32 - hy,
                    len,
                    pixels,
                });
            }
            x += len + usize::from(r.byte()?);
            if x > w {
                return Err(invalid("sprite run exceeds width"));
            }
        }
        if x != w {
            return Err(invalid("incomplete sprite row"));
        }
    }
    Ok(Shape {
        scales: Default::default(),
        spans,
        height: h,
        hot_y: hy,
    })
}

// SHADEBOB rows terminate at the declared width. Only the player-color runs
// receive the palette base, here fixed to the fixture's player zero.
pub(super) fn decode_flag(data: &[u8], w: usize, h: usize, hx: i32, hy: i32) -> Result<Shape> {
    if w > 320 || h > 256 {
        return Err(invalid("oversized flag sprite"));
    }
    let mut r = Reader(data);
    let mut offsets = Reader(r.take(2 * h)?);
    let mut spans = Vec::new();
    for y in 0..h {
        if usize::from(offsets.word()?) != data.len() - r.0.len() {
            return Err(invalid("inconsistent flag row offset"));
        }
        shade_row(&mut r, w, -hx, y as i32 - hy, &mut spans)?;
    }
    Ok(Shape {
        scales: Default::default(),
        spans,
        height: h,
        hot_y: hy,
    })
}

pub(super) fn shade_row(
    r: &mut Reader,
    w: usize,
    left: i32,
    top: i32,
    spans: &mut Vec<Span>,
) -> Result<()> {
    let mut x = 0;
    while x < w {
        let cmd = r.byte()?;
        let len = usize::from(cmd & 63);
        if len == 0 || x + len > w {
            return Err(invalid("invalid flag run"));
        }
        let start = x;
        x += len;
        let pixels = match cmd >> 6 {
            0 => continue,
            1 => r.take(len)?.to_vec(),
            2 => vec![r.byte()?.wrapping_add(128); len],
            _ => vec![r.byte()?; len],
        };
        spans.push(Span {
            x: start as i32 + left,
            y: top,
            len,
            pixels,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shared_beacon_uses_shade_runs_and_keeps_its_hotspot() {
        // A sparse map list with one literal and one fill run in slot 740.
        let mut bytes = 20000_u16.to_le_bytes().to_vec();
        bytes.extend(3200_u32.to_le_bytes());
        bytes.resize(6 + 740 * 2, 0);
        for word in [1_u16, 4, 2, 5, 0, 0, 4, 1, 1] {
            bytes.extend(word.to_le_bytes());
        }
        let runs = [2, 0, 1, 0x41, 5, 0xc2, 2];
        bytes.extend((runs.len() as u32).to_le_bytes());
        bytes.extend(runs);
        bytes.extend([0; (3200 - 741) * 2]);
        let map = load(&bytes).unwrap();
        let flame = map[740].as_ref().unwrap();
        assert_eq!((flame.spans[0].x, flame.spans[0].y), (-1, -5));
        assert_eq!(flame.spans[0].pixels, [5]);
        assert_eq!(flame.spans[1].pixels, [2, 2]);
    }

    #[test]
    fn flag_runs_check_offsets_width_and_player_color() {
        let s = decode_flag(&[2, 0, 1, 0x41, 7, 0x82, 3, 0xc1, 9], 5, 1, 2, 3).unwrap();
        assert_eq!((s.spans[0].x, s.spans[0].y), (-1, -3));
        assert_eq!(s.spans[0].pixels, [7]);
        assert_eq!(s.spans[1].pixels, [131, 131]);
        assert_eq!(s.spans[2].pixels, [9]);
        for bad in [[2, 0, 0], [2, 0, 2], [0, 0, 1], [2, 0, 0x41]] {
            assert!(decode_flag(&bad, 1, 1, 0, 0).is_err());
        }
    }
    #[test]
    fn sprite_gaps_hotspots_and_mask() {
        let s = decode(&[2, 0, 0, 1, 2, 5, 6, 0, 255], 3, 1, 2, 1, false).unwrap();
        assert_eq!((s.spans[0].x, s.spans[0].y), (-1, -1));
        assert_eq!(s.spans[0].pixels, [5, 6]);
        let m = decode(&[2, 0, 2, 1, 255], 3, 1, 0, 0, true).unwrap();
        assert!(m.spans[0].pixels.is_empty());
        assert_eq!(m.spans[0].len, 2);
        assert!(decode(&[2, 0, 4, 0, 255], 3, 1, 0, 0, true).is_err());
        assert!(decode(&[0, 0, 3, 0, 255], 3, 1, 0, 0, true).is_err());
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn survey_markers_have_foreground_and_shadow_in_all_terrain_sets() {
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    for set in 0..3 {
        let map = load(&super::read(&root.join(format!("DATA/MAP_{set}_Z.LST"))).unwrap()).unwrap();
        for index in (680..=692).chain([695, 699]) {
            let sign = map[index].as_ref().expect("installed survey marker");
            assert!(!sign.spans.is_empty());
            assert!(sign
                .spans
                .iter()
                .all(|span| span.len > 0 && span.pixels.is_empty() == (index == 699)));
        }
    }
}
