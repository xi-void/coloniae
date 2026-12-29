//! Roman gateway supplied with the Academy design. Keep the artwork in
//! sRGB and bind it to the installed terrain palette at load time.
use super::{invalid, Result, Shape, Span};

pub(crate) const PICTURE: usize = 70; // first slot past all national lists

pub(super) fn sprite(palette: &[u32; 256], icon: bool, frame: bool) -> Result<Shape> {
    let source = include_bytes!("academy.png");
    let mut decoder = png::Decoder::new(std::io::Cursor::new(source));
    decoder.set_limits(png::Limits { bytes: 1024 * 1024 });
    let mut reader = decoder.read_info().map_err(|e| invalid(e.to_string()))?;
    let mut rgba = vec![0; 96 * 80 * 4];
    let info = reader
        .next_frame(&mut rgba)
        .map_err(|e| invalid(e.to_string()))?;
    if (info.width, info.height, info.color_type, info.bit_depth)
        != (96, 80, png::ColorType::Rgba, png::BitDepth::Eight)
    {
        return Err(invalid("unexpected academy image"));
    }
    // The threshold is the foot of the SE gateway, not the sprite center.
    let (width, height, hx, hy) = if icon {
        (32, 27, 16, 14)
    } else {
        (96, 80, 61, 69)
    };
    let mut spans = Vec::new();
    let mut colors = std::collections::BTreeMap::new();
    for y in 0..height {
        let mut pixels = Vec::new();
        for x in 0..=width {
            let at = (y * 80 / height * 96 + x * 96 / width) * 4;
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
                // The first construction pass exposes rafters and studs.
                let roof = rgb[0].saturating_sub(rgb[1]) > 41 && y < 44;
                if !frame || !roof || x % 7 < 2 || (x + 2 * y) % 13 < 3 {
                    pixels.push(color);
                    continue;
                }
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
