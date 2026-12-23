//! Gold map list subset. Preserve slot numbers, decode only landscape shapes.
use super::{invalid, Reader, Result};

pub(crate) struct Span {
    pub x: i32,
    pub y: i32,
    pub len: usize,
    /// Empty for a shadow, which remaps the destination instead.
    pub pixels: Vec<u8>,
}

pub(crate) struct Shape {
    pub spans: Vec<Span>,
}

pub(super) fn load(data: &[u8]) -> Result<Vec<Option<Shape>>> {
    let mut r = Reader(data);
    r.tag(20000)?;
    let count = r.length()?;
    if count != 3200 {
        return Err(invalid("unexpected Gold map shape count"));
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
                        if (200..680).contains(&slot) && kind != 4 {
                            Some(decode(data, w, h, hx, hy, kind == 7)?)
                        } else {
                            None
                        }
                    }
                }
                _ => {
                    return Err(invalid(format!(
                        "unsupported map shape type {kind} in slot {slot}"
                    )))
                }
            }
        };
        slots.push(shape);
    }
    if !r.0.is_empty() {
        return Err(invalid("extra map shape records"));
    }
    Ok(slots)
}

// The selected sprite and shadow rows are contiguous in the German Z lists.
// Check the offset table so malformed rows cannot cause unbounded re-decoding.
fn decode(data: &[u8], w: usize, h: usize, hx: i32, hy: i32, shadow: bool) -> Result<Shape> {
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
    Ok(Shape { spans })
}

#[cfg(test)]
mod tests {
    use super::*;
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
