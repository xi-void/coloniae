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
    page(data, 256, 256)
}

/// Dimensions are chosen by the caller for each known Gold page. Never
/// allocate an image from untrusted header dimensions.
pub(super) fn page(data: &[u8], width: u16, height: u16) -> Result<Vec<u8>> {
    let header = chunk(data, b"BMHD")?;
    if header.len() < 20
        || header[..2] != width.to_be_bytes()
        || header[2..4] != height.to_be_bytes()
        || header[8..10] != [8, 0]
    {
        return Err(invalid("unexpected indexed page dimensions or depth"));
    }
    let body = chunk(data, b"BODY")?;
    let (w, h) = (usize::from(width), usize::from(height));
    match header[10] {
        0 if body.len() == w * h => Ok(body.to_vec()),
        1 => unpack(body, w, h),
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
    fn setup_reader_requires_exact_dimensions_and_depth_before_unpacking() {
        let mut bytes = b"FORM".to_vec();
        bytes.extend(44u32.to_be_bytes());
        bytes.extend(b"PBM BMHD");
        bytes.extend(20u32.to_be_bytes());
        let mut header = [0; 20];
        header[1] = 2;
        header[3] = 2;
        header[8] = 8;
        bytes.extend(header);
        bytes.extend(b"BODY");
        bytes.extend(4u32.to_be_bytes());
        bytes.extend([1, 2, 3, 4]);
        assert_eq!(page(&bytes, 2, 2).unwrap(), [1, 2, 3, 4]);
        assert!(page(&bytes, 640, 480).is_err());
        bytes[28] = 4;
        assert!(page(&bytes, 2, 2).is_err());
    }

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
