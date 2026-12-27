//! Offline sprite packing for the two supplied M017.4b sheets.
//! Coordinates refer only to those specific studies, never to installed art.
use std::{
    env,
    fs::{self, File},
    io::{BufReader, BufWriter},
    path::Path,
};

type Pixel = [u8; 4];
const W: usize = 192;
const H: usize = 160;
const AX: i32 = 84;
const AY: i32 = 134;

struct Source {
    w: usize,
    pixels: Vec<Pixel>,
}

impl Source {
    fn open(path: &Path, w: u32, h: u32, color: png::ColorType) -> Self {
        let mut reader = png::Decoder::new(BufReader::new(File::open(path).unwrap()))
            .read_info()
            .unwrap();
        assert_eq!((reader.info().width, reader.info().height), (w, h));
        assert_eq!(reader.output_color_type(), (color, png::BitDepth::Eight));
        let mut data = vec![0; reader.output_buffer_size().unwrap()];
        reader.next_frame(&mut data).unwrap();
        reader.finish().unwrap();
        let pixels = data
            .chunks_exact(color.samples())
            .map(|p| [p[0], p[1], p[2], p.get(3).copied().unwrap_or(255)])
            .collect();
        Self {
            w: w as usize,
            pixels,
        }
    }

    fn pixel(&self, x: usize, y: usize) -> Pixel {
        let [r, g, b, a] = self.pixels[y * self.w + x];
        if self.w == 2172 {
            // Suppress only the faint matte outside the transparent sheet.
            return [r, g, b, if a < 48 { 0 } else { a }];
        }
        // 02 is opaque. Keep the warm faces, blue fissures and petals.
        // On the moss ledges retain yellow greens as well. Limit the dark
        // turf to the contact line to avoid carrying a patch of meadow.
        let ledge = matches!(
            (x, y),
            (158..=242, 584..=662)
                | (283..=373, 656..=716)
                | (746..=844, 528..=615)
                | (824..=947, 629..=713)
                | (1372..=1496, 484..=566)
                | (1529..=1625, 565..=638)
                | (1390..=1498, 662..=720)
        );
        let [red, green, blue] = [r, g, b].map(i32::from);
        let rock = (red - green).max(blue - green);
        let moss = ledge && (!(116..=166).contains(&green) || red > green - 8);
        let alpha = if moss || green < 81 {
            255
        } else {
            ((rock + 10) * 19).clamp(0, 255) as u8
        };
        [r, g, b, alpha]
    }
}

// Bounds on 03, then on 02. The center and the base are registered by
// hand instead of centering each shrinking silhouette independently.
const BOUNDS: [[usize; 4]; 19] = [
    [90, 176, 213, 258],
    [365, 156, 536, 253],
    [672, 144, 905, 250],
    [1032, 118, 1309, 258],
    [1405, 89, 1727, 257],
    [1793, 70, 2159, 263],
    [104, 584, 211, 651],
    [363, 555, 539, 661],
    [670, 498, 907, 660],
    [1028, 428, 1308, 661],
    [1398, 361, 1727, 667],
    [1792, 326, 2144, 672],
    [88, 95, 524, 295],
    [637, 92, 1107, 322],
    [1210, 96, 1645, 301],
    [42, 438, 524, 822],
    [598, 409, 1121, 834],
    [1186, 337, 1694, 837],
    [103, 161, 185, 231],
];

// Each entry adds one layer BEHIND the surviving foreground. Tuples
// specify source, horizontal offset, baseline, width and height in
// logical pixels. The two final summits share one depletion transition.
type Piece = (usize, i32, i32, i32, i32);
const SINGLE: [[Piece; 6]; 4] = [
    [
        (0, -2, 7, 21, 14),
        (18, 9, 3, 14, 11),
        (1, -7, 3, 33, 18),
        (3, 5, 2, 43, 21),
        (13, 0, 1, 65, 32),
        (15, 0, -1, 76, 61),
    ],
    [
        (18, 2, 4, 17, 13),
        (0, -9, 4, 22, 14),
        (7, 8, 4, 28, 17),
        (2, -9, 2, 39, 19),
        (14, 0, 0, 68, 31),
        (10, 4, -1, 67, 61),
    ],
    [
        (0, 1, 6, 18, 14),
        (1, -5, 4, 29, 17),
        (18, 12, 4, 16, 12),
        (3, 7, 2, 44, 21),
        (5, 0, 1, 68, 34),
        (17, -3, 0, 67, 65),
    ],
    [
        (6, -1, 7, 22, 13),
        (7, 5, 4, 30, 17),
        (18, -13, 3, 16, 11),
        (4, -4, 2, 50, 24),
        (12, 1, 0, 69, 32),
        (11, -6, -2, 66, 62),
    ],
];
const TWIN: [&[Piece]; 4] = [
    &[
        (18, 1, 4, 16, 11),
        (0, 10, 5, 19, 14),
        (2, -6, 4, 36, 17),
        (3, 8, 1, 42, 21),
        (12, -1, 0, 70, 30),
        (16, 0, 0, 79, 64),
    ],
    &[
        (0, -1, 7, 20, 15),
        (7, -5, 5, 30, 18),
        (18, 14, 4, 13, 10),
        (4, 6, 2, 48, 23),
        (14, -1, 1, 73, 33),
        (9, 14, -3, 42, 43),
        (15, -5, -2, 68, 57),
    ],
    &[
        (6, -2, 6, 19, 13),
        (1, 8, 5, 29, 16),
        (7, -11, 3, 28, 16),
        (3, -5, 2, 43, 21),
        (13, 0, 1, 71, 33),
        (10, -12, -2, 46, 45),
        (11, 6, 0, 67, 66),
    ],
    &[
        (18, 2, 5, 18, 12),
        (6, -10, 5, 20, 12),
        (1, 9, 4, 33, 17),
        (8, -4, 2, 43, 23),
        (5, 1, 1, 71, 33),
        (9, -14, -2, 46, 44),
        (17, 0, 0, 68, 65),
    ],
];

fn over(dst: &mut Pixel, src: Pixel) {
    let a = u32::from(src[3]) * 255;
    let b = u32::from(dst[3]) * (255 - u32::from(src[3]));
    if a == 0 {
        return;
    }
    for k in 0..3 {
        dst[k] = ((a * u32::from(src[k]) + b * u32::from(dst[k]) + (a + b) / 2) / (a + b)) as u8;
    }
    dst[3] = ((a + b + 127) / 255) as u8;
}

fn place(cell: &mut [Pixel], sources: &[Source; 2], piece: Piece) {
    let (id, dx, base, w, h) = piece;
    let source = &sources[usize::from(id >= 12)];
    let [l, t, r, b] = BOUNDS[id];
    let (left, top) = (AX + dx * 2 - w, AY + (base - h) * 2);
    assert!(left >= 0 && top >= 0 && left + 2 * w <= W as i32 && top + 2 * h <= H as i32);
    for v in 0..2 * h {
        for u in 0..2 * w {
            let mut sum = [0u32; 4];
            for j in 0..4 {
                for i in 0..4 {
                    let x = l + ((8 * u + 2 * i + 1) as usize * (r - l)) / (16 * w as usize);
                    let y = t + ((8 * v + 2 * j + 1) as usize * (b - t)) / (16 * h as usize);
                    let p = source.pixel(x, y);
                    let a = u32::from(p[3]);
                    for k in 0..3 {
                        sum[k] += u32::from(p[k]) * a;
                    }
                    sum[3] += a;
                }
            }
            if sum[3] > 0 {
                let rgb = |k: usize| ((sum[k] + sum[3] / 2) / sum[3]) as u8;
                let pixel = [rgb(0), rgb(1), rgb(2), ((sum[3] + 8) / 16) as u8];
                over(
                    &mut cell[(top + v) as usize * W + (left + u) as usize],
                    pixel,
                );
            }
        }
    }
}

fn shadow(cell: &mut [Pixel]) {
    // Project the actual remaining silhouette onto the ground. Horizontal
    // penumbra grows away from the contact line. Never shade the face.
    let mut mask = vec![0u8; W * H];
    let mut foot = [0; W];
    for (i, p) in cell.iter().enumerate() {
        if p[3] >= 100 {
            foot[i % W] = (i / W) as i32;
        }
    }
    for (i, p) in cell.iter().enumerate() {
        if p[3] < 100 {
            continue;
        }
        let y = (i / W) as i32;
        let x = (i % W) as i32;
        let base = foot[i % W];
        let rise = base - y;
        let cx = x + rise * 45 / 100;
        let cy = base - rise * 3 / 10;
        let radius = 4 + rise / 24;
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let dist = dx * dx + dy * dy;
                if dist >= radius * radius {
                    continue;
                }
                assert!(
                    (0..W as i32).contains(&(cx + dx)) && (0..H as i32).contains(&(cy + dy)),
                    "({x},{y}) projected to ({cx},{cy})"
                );
                let index = (cy + dy) as usize * W + (cx + dx) as usize;
                let opacity =
                    (105 - rise.min(112) / 2) * (radius * radius - dist) / (radius * radius);
                mask[index] = mask[index].max(opacity as u8);
            }
        }
    }
    for (p, a) in cell.iter_mut().zip(mask) {
        if a == 0 {
            continue;
        }
        let mut ink = [55, 38, 78, a];
        over(&mut ink, *p);
        *p = ink;
    }
}

fn main() {
    let dir = std::path::PathBuf::from(env::args_os().nth(1).expect("extracted ZIP directory"));
    let out = std::path::PathBuf::from(env::args_os().nth(2).expect("unused output directory"));
    let sources = [
        Source::open(
            &dir.join("03-Granite-Remaining-1-to-6.png"),
            2172,
            724,
            png::ColorType::Rgba,
        ),
        Source::open(
            &dir.join("02-Granite-Variants.png"),
            1717,
            916,
            png::ColorType::Rgb,
        ),
    ];
    fs::create_dir(&out).unwrap();
    for family in ["single", "spire"] {
        let mut pixels = vec![[0; 4]; W * 6 * H * 4];
        for row in 0..4 {
            let layers: &[Piece] = if family == "single" {
                &SINGLE[row]
            } else {
                TWIN[row]
            };
            for amount in 1..=6 {
                let mut cell = vec![[0; 4]; W * H];
                let end = if amount == 6 { layers.len() } else { amount };
                for &piece in layers[..end].iter().rev() {
                    place(&mut cell, &sources, piece);
                }
                shadow(&mut cell);
                for (y, line) in cell.as_chunks::<W>().0.iter().enumerate() {
                    let start = ((row * H + y) * 6 + amount - 1) * W;
                    pixels[start..start + W].copy_from_slice(line);
                }
            }
        }
        let file = File::create_new(out.join(format!("{family}.png"))).unwrap();
        let mut enc = png::Encoder::new(BufWriter::new(file), (W * 6) as u32, (H * 4) as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.write_header()
            .unwrap()
            .write_image_data(pixels.as_flattened())
            .unwrap();
    }
}
