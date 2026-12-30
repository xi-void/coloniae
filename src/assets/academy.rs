//! Roman gateway supplied with the Academy design. Keep the artwork in
//! sRGB and bind it to the installed terrain palette at load time.
use super::{invalid, Result, Shape, Span};

pub(crate) const PICTURE: usize = 70; // first slot past all national lists

pub(super) enum View {
    Icon,
    Window,
    Map,
    Frame,
}

pub(super) fn sprite(palette: &[u32; 256], view: View) -> Result<Shape> {
    // Both map layers use native-size artwork aligned on the SE gate.
    // Only the small icon samples the workshop portrait at a reduced size.
    let (source, sw, sh): (&[u8], usize, usize) = match view {
        View::Map => (include_bytes!("academy-map.png"), 120, 100),
        View::Frame => (include_bytes!("academy-frame.png"), 120, 100),
        View::Icon | View::Window => (include_bytes!("academy.png"), 96, 80),
    };
    let mut decoder = png::Decoder::new(std::io::Cursor::new(source));
    decoder.set_limits(png::Limits { bytes: 1024 * 1024 });
    let mut reader = decoder.read_info().map_err(|e| invalid(e.to_string()))?;
    let mut rgba = vec![0; sw * sh * 4];
    let info = reader
        .next_frame(&mut rgba)
        .map_err(|e| invalid(e.to_string()))?;
    if (info.width, info.height) != (sw as u32, sh as u32)
        || info.color_type != png::ColorType::Rgba
        || info.bit_depth != png::BitDepth::Eight
    {
        return Err(invalid("unexpected academy image"));
    }
    let (width, height, hx, hy) = match view {
        View::Icon => (32, 27, 16, 14),
        View::Window => (sw, sh, 61, 69),
        View::Map | View::Frame => (sw, sh, 77, 87),
    };
    let mut spans = Vec::new();
    let mut colors = std::collections::BTreeMap::new();
    for y in 0..height {
        let mut pixels = Vec::new();
        for x in 0..=width {
            let at = (y * sh / height * sw + x * sw / width) * 4;
            if x < width && rgba[at + 3] >= 128 {
                let rgb = [rgba[at], rgba[at + 1], rgba[at + 2]];
                let color = *colors.entry(rgb).or_insert_with(|| {
                    // Avoid the cycling water and lava ranges.
                    (1..=239)
                        .min_by_key(|&i| {
                            let channel = |shift: u32| ((palette[i] >> shift) & 255) as i32;
                            let diff = |j: usize, s| (channel(s) - i32::from(rgb[j])).pow(2);
                            3 * diff(0, 16) + 4 * diff(1, 8) + 2 * diff(2, 0)
                        })
                        .unwrap() as u8
                });
                pixels.push(color);
                continue;
            }
            if !pixels.is_empty() {
                spans.push(Span {
                    x: (x - pixels.len()) as i32 - hx,
                    y: y as i32 - hy,
                    len: pixels.len(),
                    pixels: std::mem::take(&mut pixels),
                });
            }
        }
    }
    Ok(Shape {
        scales: Default::default(),
        height,
        hot_y: hy,
        spans,
    })
}

/// Give the eight-pixel sign one extra row of rise to the right (~7°).
/// Split the indexed runs once at load time. Keep Gold slot 46 untouched.
pub(super) fn stop_sign(source: &Shape) -> Shape {
    let mut spans = Vec::with_capacity(source.spans.len() * 2);
    for row in &source.spans {
        let split = (4 - row.x).clamp(0, row.len as i32) as usize;
        for (start, end, rise) in [(0, split, 0), (split, row.len, 1)] {
            if start < end {
                spans.push(Span {
                    x: row.x + start as i32,
                    y: row.y - rise,
                    len: end - start,
                    pixels: row.pixels[start..end].to_vec(),
                });
            }
        }
    }
    spans.sort_unstable_by_key(|s| (s.y, s.x));
    Shape {
        scales: Default::default(),
        height: source.height + 1,
        hot_y: source.hot_y + 1,
        spans,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_fits_the_larger_house_without_changing_ui_sizes() {
        let palette = [0; 256];
        let house = sprite(&palette, View::Map).unwrap();
        let frame = sprite(&palette, View::Frame).unwrap();
        assert_eq!((house.height, house.hot_y), (100, 87));
        assert_eq!((frame.height, frame.hot_y), (100, 87));
        assert_eq!(sprite(&palette, View::Window).unwrap().height, 80);
        assert_eq!(sprite(&palette, View::Icon).unwrap().height, 27);
        // The base of the closed gate meets the road at the hotspot.
        assert!(house
            .spans
            .iter()
            .any(|s| s.y == 0 && s.x <= 0 && s.x + s.len as i32 > 0));
        let covered = |s: &Shape| s.spans.iter().map(|r| r.len).sum::<usize>();
        assert!(covered(&frame) > 0 && covered(&frame) < covered(&house));
        // During the second half of construction the finished sprite
        // covers the frame from below. No timber may stick out beyond it.
        for beam in &frame.spans {
            assert!(house.spans.iter().any(|wall| wall.y == beam.y
                && wall.x <= beam.x
                && beam.x + beam.len as i32 <= wall.x + wall.len as i32));
        }
    }

    #[test]
    fn sign_keeps_both_halves_and_lifts_the_right_edge() {
        let source = Shape {
            scales: Default::default(),
            height: 1,
            hot_y: 0,
            spans: vec![Span {
                x: 0,
                y: 0,
                len: 8,
                pixels: (0..8).collect(),
            }],
        };
        let sign = stop_sign(&source);
        assert_eq!(sign.spans.len(), 2);
        let right = &sign.spans[0];
        let left = &sign.spans[1];
        assert_eq!((right.x, right.y), (4, -1));
        assert_eq!(right.pixels, [4, 5, 6, 7]);
        assert_eq!((left.x, left.y), (0, 0));
        assert_eq!(left.pixels, [0, 1, 2, 3]);
    }
}
