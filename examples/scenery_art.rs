//! Offline M017.4b.1 packer. Read the supplied atlas, never installed pixels.
//! Arguments: extracted source directory, new output directory. The generated
//! TOML fragment goes to stdout. Only the scenery/ subdirectory ships.
use serde::Deserialize;
use settlers2_rs::world::scenery::{decode, Group, DECOR};
use std::{
    collections::BTreeMap,
    env,
    fs::{self, File},
    io::BufReader,
    path::Path,
};

type Pixel = [u8; 4];
const D: usize = 4;
const PAD: usize = 2;
const TINT: [u8; 3] = [55, 38, 78];

#[derive(Deserialize)]
struct Atlas {
    sheets: Vec<Sheet>,
}
#[derive(Deserialize)]
struct Sheet {
    file: String,
    width: usize,
    height: usize,
    frames: Vec<Frame>,
}
#[derive(Deserialize)]
struct Frame {
    key: String,
    rect: Rect,
}
#[derive(Deserialize)]
struct Rect {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
}

struct Cut {
    pixels: Vec<Pixel>,
    w: usize,
    h: usize,
}

fn sources(dir: &Path) -> BTreeMap<String, Cut> {
    let atlas: Atlas = serde_json::from_slice(&fs::read(dir.join("atlas.json")).unwrap()).unwrap();
    let mut cuts = BTreeMap::new();
    for sheet in atlas.sheets {
        assert!(matches!(
            sheet.file.as_str(),
            "Art/01-Kiesel.png" | "Art/02-Steine.png" | "Art/03-Gerippe.png"
        ));
        let mut reader =
            png::Decoder::new(BufReader::new(File::open(dir.join(sheet.file)).unwrap()))
                .read_info()
                .unwrap();
        let (w, h) = (sheet.width, sheet.height);
        assert_eq!((w, h), (1774, 887));
        assert_eq!(
            (reader.info().width as usize, reader.info().height as usize),
            (w, h)
        );
        assert_eq!(
            reader.output_color_type(),
            (png::ColorType::Rgba, png::BitDepth::Eight)
        );
        let mut pixels = vec![[0u8; 4]; w * h];
        reader.next_frame(pixels.as_flattened_mut()).unwrap();
        reader.finish().unwrap();
        // Suppress low-opacity matte noise, including the red fringe. Leave
        // all other source RGB and coverage intact, including internal holes.
        for p in &mut pixels {
            if p[3] <= 16 {
                *p = [0; 4];
            }
        }
        for f in sheet.frames {
            let r = f.rect;
            assert!(r.x < w && r.y < h && r.w <= w - r.x && r.h <= h - r.y);
            let mut left = w;
            let mut right = 0;
            let mut top = h;
            let mut bottom = 0;
            for y in r.y..r.y + r.h {
                for x in r.x..r.x + r.w {
                    if pixels[y * w + x][3] != 0 {
                        left = left.min(x);
                        right = right.max(x + 1);
                        top = top.min(y);
                        bottom = bottom.max(y + 1);
                    }
                }
            }
            assert!(left < right && top < bottom);
            let cut = Cut {
                pixels: (top..bottom)
                    .flat_map(|y| pixels[y * w + left..y * w + right].iter().copied())
                    .collect(),
                w: right - left,
                h: bottom - top,
            };
            assert!(cuts.insert(f.key, cut).is_none());
        }
    }
    cuts
}

impl Cut {
    // Exact overlap of each source pixel with the destination cell.
    // Accumulate in premultiplied form, unpremultiply once for the PNG.
    fn sample(&self, x: usize, y: usize, w: usize, h: usize) -> Pixel {
        let mut sum = [0u64; 4];
        for sy in y * self.h / h..((y + 1) * self.h).div_ceil(h) {
            let dy = ((sy + 1) * h).min((y + 1) * self.h) - (sy * h).max(y * self.h);
            for sx in x * self.w / w..((x + 1) * self.w).div_ceil(w) {
                let dx = ((sx + 1) * w).min((x + 1) * self.w) - (sx * w).max(x * self.w);
                let p = self.pixels[sy * self.w + sx];
                let weight = (dx * dy) as u64 * u64::from(p[3]);
                sum[3] += weight;
                for k in 0..3 {
                    sum[k] += weight * u64::from(p[k]);
                }
            }
        }
        let area = (self.w * self.h) as u64;
        let a = ((sum[3] + area / 2) / area) as u8;
        if a == 0 {
            return [0; 4];
        }
        let channel = |k: usize| ((sum[k] + sum[3] / 2) / sum[3]) as u8;
        [channel(0), channel(1), channel(2), a]
    }

    fn fit(&self, stride: usize, height: usize, bounds: [usize; 2], group: Group) -> Vec<Pixel> {
        let [bw, bh] = bounds.map(|n| n * D);
        let w = bw.min((bh * self.w + self.h / 2) / self.h);
        let h = bh.min((bw * self.h + self.w / 2) / self.w);
        let x0 = PAD * D + (bw - w) / 2;
        let y0 = PAD * D
            + if group == Group::Pebbles {
                (bh - h) / 2
            } else {
                bh - h
            };
        let mut cell = vec![[0; 4]; stride * height];
        for y in 0..h {
            for x in 0..w {
                cell[(y + y0) * stride + x + x0] = self.sample(x, y, w, h);
            }
        }
        cell
    }
}

// Cast each connected vertical run onto its own foot. A pebble behind
// another one must not bridge the gap. Keep low bones close to the ground.
fn project(art: &[Pixel], w: usize, group: Group) -> Vec<Pixel> {
    let mut shadow = vec![[0; 4]; art.len()];
    let mut feet = vec![0; w];
    for (i, p) in art.iter().enumerate().rev() {
        let (x, y) = (i % w, i / w);
        if p[3] < 32 {
            feet[x] = 0;
            continue;
        }
        if feet[x] == 0 {
            feet[x] = y;
        }
        let rise = feet[x] - y;
        let (dx, depth) = match group {
            Group::Skeletons => (1, rise * 4 / 5),
            Group::Pebbles => (2 + rise / 3, rise / 3),
            Group::Stones => (3 + rise / 3, rise / 4),
        };
        let j = (feet[x] + 3 - depth) * w + x + dx;
        assert!(j < art.len() && x + dx < w);
        let a = (u16::from(p[3]) * 114 / 255) as u8;
        let [r, g, b] = TINT;
        shadow[j] = [r, g, b, shadow[j][3].max(a)];
    }
    // A quarter-pixel feather removes projection pinholes on rock.
    // Keep the rib gaps clear even in the smaller skeletons.
    if group != Group::Skeletons {
        let mask = shadow.clone();
        let [r, g, b] = TINT;
        for i in w + 1..shadow.len() - w - 1 {
            let mut sum = 0u16;
            for center in [i - w, i, i + w] {
                for p in &mask[center - 1..=center + 1] {
                    sum += u16::from(p[3]);
                }
            }
            if sum > 4 {
                shadow[i] = [r, g, b, ((sum + 4) / 9) as u8];
            }
        }
    }
    shadow
}

fn composite(p: Pixel, shadow: Pixel) -> Pixel {
    let a = u32::from(p[3]) * 255;
    let b = u32::from(shadow[3]) * (255 - u32::from(p[3]));
    if a + b == 0 {
        return [0; 4];
    }
    let channel =
        |k: usize| ((u32::from(p[k]) * a + u32::from(shadow[k]) * b + (a + b) / 2) / (a + b)) as u8;
    [
        channel(0),
        channel(1),
        channel(2),
        ((a + b + 127) / 255) as u8,
    ]
}

fn save(path: &Path, w: usize, pixels: &[Pixel]) {
    let mut encoder = png::Encoder::new(
        File::create_new(path).unwrap(),
        w as u32,
        (pixels.len() / w) as u32,
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(pixels.as_flattened())
        .unwrap();
}

fn main() {
    let mut args = env::args_os().skip(1);
    let mut cuts = sources(Path::new(&args.next().expect("extracted source")));
    let out = std::path::PathBuf::from(args.next().expect("new output directory"));
    fs::create_dir(&out).unwrap();
    for dir in ["scenery", "shadows"] {
        fs::create_dir(out.join(dir)).unwrap();
    }
    // Measured Greenland picture envelopes and signed hotspots. Atlas
    // preview widths and candidate IDs do not control registration.
    let bindings: [(u16, [usize; 4], &[&str]); 11] = [
        (0xc825, [30, 14, 14, 8], &["K1", "K4"]),
        (0xc826, [20, 11, 9, 5], &["K2", "K5"]),
        (0xc827, [16, 8, 8, 4], &["K3", "K6"]),
        (0xc802, [8, 4, 3, 1], &["S1"]),
        (0xc803, [13, 7, 4, 4], &["S2"]),
        (0xc804, [18, 10, 7, 7], &["S3"]),
        (0xc823, [14, 6, 6, 4], &["S4"]),
        (0xc824, [19, 13, 9, 7], &["S5"]),
        (0xc80b, [67, 34, 31, 21], &["S6"]),
        (0xc807, [73, 21, 51, 18], &["G1", "G2"]),
        (0xc808, [30, 15, 7, 12], &["G3", "G4"]),
    ];
    assert_eq!(bindings.len(), DECOR.len());
    println!("\n# Greenland small scenery. One fixed stone.chips cell also covers misses.");
    for (word, [bw, bh, ax, ay], keys) in bindings {
        let decor = decode(word).unwrap();
        let role = decor.role;
        let name = role.replace('.', "-");
        let (w, h) = ((bw + 2 * PAD + bh / 3 + 1) * D, (bh + 2 * PAD) * D);
        let mut strip = Vec::new();
        let mut shadows = Vec::new();
        for key in keys {
            let art = cuts.remove(*key).unwrap().fit(w, h, [bw, bh], decor.group);
            let shadow = project(&art, w, decor.group);
            strip.extend(art.into_iter().zip(&shadow).map(|(p, &s)| composite(p, s)));
            shadows.extend(shadow);
        }
        save(&out.join(format!("scenery/{name}.png")), w, &strip);
        save(&out.join(format!("shadows/{name}.png")), w, &shadows);
        println!(
            r#"[[resource]]
id = "greenland.{role}"
image = "scenery/{name}.png"
origin = "independent"
anchor = [{}, {}]
density = {D}
variants = {}
embedded_shadow = true
"#,
            ax + PAD,
            ay + PAD,
            keys.len()
        );
    }
    assert!(cuts.is_empty());
}
