//! Periodic, double-density Greenland studies.
//! Usage: greenland <new-file.png> <study> (see docs/M017_1_COZY_PROFILE.md)
#[path = "greenland/land.rs"]
mod land;
#[path = "greenland/meadows.rs"]
mod meadows;
use std::{env, fs::File, io::BufWriter};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const W: usize = 448;
    const H: usize = 224;
    let kind = env::args().nth(2).ok_or("choose a Greenland material")?;
    let output = env::args_os().nth(1).ok_or("supply a new file path")?;
    let base = match kind.as_str() {
        "spring" | "lush" | "summer" | "flowers" => {
            return meadows::write(File::create_new(output)?, &kind)
        }
        "grass" => [135., 155., 92.],
        "margin" => [165., 168., 100.],
        "sand" => [227., 171., 127.],
        _ => return land::write(output.as_ref(), &kind),
    };
    let mut seed = 173u32;
    let mut roll = |n: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((seed >> 8) as usize) % n
    };
    let mut pixels = vec![[0u8; 3]; W * H * 2];
    let sand = kind == "sand";
    for (row, tile) in pixels.as_chunks_mut::<{ W * H }>().0.iter_mut().enumerate() {
        for y in 0..H {
            for x in 0..W {
                let u = x as f64 * std::f64::consts::TAU / W as f64 + row as f64 * 1.6;
                let v = y as f64 * std::f64::consts::TAU / H as f64;
                let broad = (2. * u + v).sin() * 6.
                    + (u - 3. * v).cos() * 4.
                    + (4. * u + 3. * v).cos() * 3.;
                let flecks = (13. * u + 8. * v).cos() * 1.7 + (8. * u - 11. * v).sin() * 1.8;
                let grain = roll(13) as f64 - 6.;
                let sun = (broad + flecks + grain).round() * (if sand { 0.6 } else { 1. });
                let warmth = (u - v).cos() * 3. + grain * 0.16;
                tile[y * W + x] = [
                    (base[0] + sun * 1.2 + warmth) as u8,
                    (base[1] + sun) as u8,
                    (base[2] + sun * 0.58 - warmth) as u8,
                ];
            }
        }
        for i in 0..2450 {
            let (x, y) = (roll(W), roll(H));
            let original = tile[y * W + x];
            let mut mark = |dx: usize, dy: usize, shift: i16| {
                tile[(y + dy) % H * W + (x + dx) % W] =
                    original.map(|c| (i16::from(c) + shift).clamp(0, 255) as u8);
            };
            let bright = roll(18) as i16 + 8;
            let dark = -((roll(16) + 8) as i16);
            if i % 11 == 0 && !sand {
                for j in 0..5 {
                    mark(j, 4, dark);
                }
                for (u, v) in [(0, 2), (1, 3), (2, 1), (3, 2), (4, 1), (5, 0)] {
                    mark(u, v, bright);
                }
                mark(1, 2, dark);
                mark(3, 3, dark);
            } else {
                let c = if roll(2) == 0 { dark } else { bright };
                for j in 0..roll(5) + 1 {
                    mark(j, 0, c);
                    if j % 2 == 0 {
                        mark(j, 1, c / 2);
                    }
                }
            }
        }
    }
    let file = File::create_new(output)?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), W as u32, (H * 2) as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder
        .write_header()?
        .write_image_data(pixels.as_flattened())?;
    Ok(())
}
