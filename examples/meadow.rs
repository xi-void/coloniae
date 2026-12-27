//! Draw an independent, periodic 224 × 112 pixel-art template.
//! Run with an unused output path. Never opens an existing image.
use std::{env, fs::File, io::BufWriter};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const W: usize = 224;
    const H: usize = 112;
    let file = File::create_new(env::args_os().nth(1).ok_or("supply a new .png path")?)?;
    let mut tile = [[0usize; W]; H];
    let colors: [u32; 7] = if env::args_os().nth(2).as_deref() == Some(std::ffi::OsStr::new("dry"))
    {
        [
            0x7d965d, 0x93a863, 0xa6b46d, 0xbabc73, 0xd5bf86, 0xd5bf86, 0x859e60,
        ]
    } else {
        [
            0x758e59, 0x7d965d, 0x859e60, 0x93a863, 0xa6b46d, 0xbabc73, 0x69855a,
        ]
    };
    // Broad horizontal pools of sun. Every wave completes a whole number
    // of turns. Small broken strokes straddle the seams like any other row.
    let mut seed = 43u32;
    let mut roll = |n| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize % n
    };
    for (y, row) in tile.iter_mut().enumerate() {
        for (x, p) in row.iter_mut().enumerate() {
            let a = std::f64::consts::TAU * x as f64 / W as f64;
            let b = std::f64::consts::TAU * y as f64 / H as f64;
            let shade = (a * 2.0 + b).sin() * 0.64
                + (b * 3.0 - a).cos() * 0.53
                + (3.0 * a - 4.0 * b).sin() * 0.35
                + (5.0 * a + 3.0 * b).cos() * 0.22
                + (a * 10.0 - b * 9.0).cos() * 0.15;
            *p = (2.5 + shade + roll(3) as f64 * 0.12 - 0.12) as usize;
        }
    }
    for i in 0..560 {
        let (x, y) = (roll(W), roll(H));
        let base = tile[y][x];
        let bright = (base + 1).min(4);
        let dim = base.saturating_sub(1);
        let mut dab = |dx: usize, dy: usize, c| tile[(y + dy) % H][(x + dx) % W] = c;
        if i % 10 == 0 {
            dab(0, 2, dim);
            dab(1, 2, 6);
            dab(2, 2, dim);
            dab(1, 1, bright);
            dab(2, 0, bright);
            dab(3, 1, 5);
            if i % 3 == 0 {
                dab(5, 2, bright);
                dab(6, 2, bright);
            }
        } else {
            let c = if roll(2) == 0 { dim } else { bright };
            for j in 0..(1 + roll(4)) {
                dab(j, 0, c)
            }
        }
    }
    let pixels: Vec<_> = tile
        .iter()
        .flatten()
        .flat_map(|&i| colors[i].to_be_bytes().into_iter().skip(1))
        .collect();
    let mut encoder = png::Encoder::new(BufWriter::new(file), W as u32, H as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.write_header()?.write_image_data(&pixels)?;
    Ok(())
}
