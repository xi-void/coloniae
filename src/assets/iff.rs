//! IFF PBM subset used by the installed palette and terrain pages.
use super::{invalid, Reader, Result};

fn chunk<'a>(data: &'a [u8], name: &[u8; 4]) -> Result<&'a [u8]> {
    let mut r = Reader(data);
    if r.take(4)? != b"FORM" {
        return Err(invalid("expected IFF FORM"));
    }
    let size = u32::from_be_bytes(r.take(4)?.try_into().unwrap()) as usize;
    let mut chunks = Reader(r.take(size)?);
    if chunks.take(4)? != b"PBM " {
        return Err(invalid("expected PBM bitmap"));
    }
    while !chunks.0.is_empty() {
        let kind = chunks.take(4)?;
        let n = u32::from_be_bytes(chunks.take(4)?.try_into().unwrap()) as usize;
        let payload = chunks.take(n)?;
        chunks.take(n & 1)?;
        if kind == name {
            return Ok(payload);
        }
    }
    Err(invalid(format!(
        "missing {} chunk",
        String::from_utf8_lossy(name)
    )))
}

pub(super) fn palette(data: &[u8]) -> Result<[[u8; 3]; 256]> {
    let colors = chunk(data, b"CMAP")?;
    if colors.len() != 768 {
        return Err(invalid("expected 256 RGB entries"));
    }
    Ok(std::array::from_fn(|i| {
        colors[3 * i..3 * i + 3].try_into().unwrap()
    }))
}

pub(super) fn texture(data: &[u8]) -> Result<Vec<u8>> {
    let header = chunk(data, b"BMHD")?;
    if header.len() < 20 || header[..4] != [1, 0, 1, 0] || header[8..10] != [8, 0] {
        return Err(invalid("expected a 256 by 256 indexed page"));
    }
    let body = chunk(data, b"BODY")?;
    match header[10] {
        0 if body.len() == 65536 => Ok(body.to_vec()),
        1 => unpack(body, 256, 256),
        _ => Err(invalid("unsupported bitmap encoding or length")),
    }
}

fn unpack(body: &[u8], width: usize, height: usize) -> Result<Vec<u8>> {
    let mut src = Reader(body);
    let mut out = Vec::with_capacity(width * height);
    for y in 1..=height {
        let end = y * width;
        while out.len() < end {
            match src.byte()? {
                n @ 0..=127 => out.extend_from_slice(src.take(usize::from(n) + 1)?),
                128 => continue,
                n => out.resize(out.len() + 257 - usize::from(n), src.byte()?),
            }
        }
        if out.len() != end {
            return Err(invalid("PBM run exceeds row"));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn byte_runs_literals_and_noop() {
        assert_eq!(
            unpack(&[128, 1, 1, 2, 255, 9, 253, 5], 4, 2).unwrap(),
            [1, 2, 9, 9, 5, 5, 5, 5]
        );
        assert!(unpack(&[252, 1], 4, 1).is_err());
        assert!(unpack(&[3, 1], 4, 1).is_err());
        assert!(unpack(&[128], 1, 1).is_err());
    }
    #[test]
    fn respects_chunk_padding_and_form_boundary() {
        let mut form = b"FORM\0\0\0\x18PBM JUNK\0\0\0\x01a\0BODY\0\0\0\x02bc".to_vec();
        assert_eq!(chunk(&form, b"BODY").unwrap(), b"bc");
        form[7] = 23;
        assert!(chunk(&form, b"BODY").is_err());
    }
}
