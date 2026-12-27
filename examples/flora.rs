//! Offline M017.4 authoring tool. Inputs are the two independent transparent
//! atlases described in the review, never a game archive or reference sheet.
//! Writes new sheets and a manifest fragment into a fresh directory.
use settlers2_rs::world::vegetation::{DECOR, TREES};
use std::{
    env,
    fs::{self, File},
    io::{BufReader, BufWriter},
    path::Path,
};

type Pixel = [u8; 4];
struct Atlas {
    width: usize,
    data: Vec<Pixel>,
}
impl Atlas {
    fn open(path: &Path, w: u32, h: u32) -> Self {
        let mut reader = png::Decoder::new(BufReader::new(File::open(path).unwrap()))
            .read_info()
            .unwrap();
        assert_eq!((reader.info().width, reader.info().height), (w, h));
        assert_eq!(
            reader.output_color_type(),
            (png::ColorType::Rgba, png::BitDepth::Eight)
        );
        let mut data = vec![[0; 4]; (w * h) as usize];
        reader.next_frame(data.as_flattened_mut()).unwrap();
        reader.finish().unwrap();
        Self {
            width: w as usize,
            data,
        }
    }
    // A small box filter with a crisp coverage ramp for half-pixel leaf edges.
    fn sample(&self, rect: [i32; 4], pos: [f64; 2], size: [f64; 2]) -> Pixel {
        let [left, top, right, bottom] = rect;
        let [x, y] = pos;
        let [w, h] = size;
        if x < 0. || x >= w || y < 0. || y >= h {
            return [0; 4];
        }
        let mut sum = [0.; 4];
        for i in 0..4 {
            for j in 0..4 {
                let px = left + ((x + (i as f64 - 1.5) * 0.135) * (right - left) as f64 / w) as i32;
                let py = top + ((y + (j as f64 - 1.5) * 0.135) * (bottom - top) as f64 / h) as i32;
                if px < left || py < top || px >= right || py >= bottom {
                    continue;
                }
                let p = self.data[py as usize * self.width + px as usize];
                let a = ((p[3] as f64 - 62.) * 1.50).clamp(0., 255.);
                for k in 0..3 {
                    sum[k] += p[k] as f64 * a
                }
                sum[3] += a;
            }
        }
        let color = |k: usize| ((sum[k] / sum[3].max(1.) - 100.) * 1.03 + 102.) as u8;
        [
            color(0),
            color(1),
            color(2),
            ((sum[3] / 16. - 39.) * 1.44) as u8,
        ]
    }
}

fn shade(mut p: Pixel, x: f64, y: f64, width: f64, offset: f64) -> Pixel {
    let edge = ((x - offset) / width).powi(2) + (y / (width * 0.19 + 1.6)).powi(2);
    let contact = (x / (width * 0.5)).powi(2) + (y / (width * 0.095 + 0.9)).powi(2);
    let alpha = (1. - edge).max(0.) * 97. + (1. - contact).max(0.) * 96.;
    let shadow = alpha * (255. - p[3] as f64) / 255.;
    let a = p[3] as f64 + shadow;
    for (c, b) in p[..3].iter_mut().zip([62., 42., 92.]) {
        *c = ((*c as f64 * (a - shadow) + b * shadow) / a.max(1.)).round() as u8;
    }
    p[3] = a.round() as u8;
    p
}

struct Sheet<'a> {
    dir: &'a Path,
    role: String,
    size: [usize; 2],
    anchor: [usize; 2],
    frames: usize,
    variants: usize,
}
impl Sheet<'_> {
    fn write(&self, paint: impl Fn(f64, f64, usize, usize) -> Pixel) {
        let [cw, ch] = self.size;
        let [ax, ay] = self.anchor;
        let (w, h) = (cw * self.frames * 2, ch * self.variants * 2);
        let mut pixels = vec![[0; 4]; w * h];
        for (i, p) in pixels.iter_mut().enumerate() {
            let (x, y) = (i % w, i / w);
            let u = (x % (cw * 2)) as f64 / 2. + 0.25 - ax as f64;
            let v = (y % (ch * 2)) as f64 / 2. + 0.25 - ay as f64;
            *p = paint(u, v, x / (cw * 2), y / (ch * 2));
        }
        let name = self.role.replace('.', "-");
        let file = File::create_new(self.dir.join(format!("{name}.png"))).unwrap();
        let mut enc = png::Encoder::new(BufWriter::new(file), w as u32, h as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.write_header()
            .unwrap()
            .write_image_data(pixels.as_flattened())
            .unwrap();
        println!("\n[[resource]]\nid = \"greenland.{}\"\norigin = \"independent\"\nimage = \"vegetation/{name}.png\"\nanchor = [{ax}, {ay}]\ndensity = 2\nframes = {}\nvariants = {}\nembedded_shadow = true",self.role,self.frames,self.variants);
    }
}

fn trees(dir: &Path, atlas: &Atlas) {
    // Crop, botanical proportions at 100%, root x within the drawing.
    for (kind, rect, width, height, root) in [
        (0, [7, 54, 397, 462], 52., 59., 24.),
        (1, [399, 17, 725, 469], 39., 61., 19.),
        (2, [725, 8, 1205, 465], 57., 58., 28.),
        (3, [1197, 8, 1536, 473], 46., 57., 17.),
        (4, [10, 529, 371, 978], 44., 49., 22.),
        (5, [371, 539, 769, 981], 37., 35., 19.),
        (6, [849, 487, 1020, 993], 23., 61., 12.),
        (8, [1115, 493, 1510, 978], 47., 66., 24.),
    ] {
        for (part, frames, w) in [("mature", 8, 68), ("growing", 3, 68), ("falling", 4, 96)] {
            if kind == 5 && frames != 8 {
                continue;
            }
            let falling = frames == 4;
            let anchor = if falling { [29, 70] } else { [33, 70] };
            Sheet {
                dir,
                role: format!("{}.{part}", TREES[kind].name),
                size: [w, 86],
                anchor,
                frames,
                variants: 2,
            }
            .write(|x, y, i, row| {
                let scale = if frames == 3 {
                    [0.26, 0.47, 0.72][i]
                } else {
                    1.
                };
                let angle: f64 = if falling {
                    [0.13, 0.47, 0.96, 1.48][i]
                } else {
                    0.
                };
                let (s, c) = angle.sin_cos();
                let (u, v) = (x / scale, y / scale / (1. - 0.59 * s));
                let (mut u, mut v) = (u * c + v * s, v * c - u * s);
                let lift = ((-v / height - 0.18) * 1.8).clamp(0., 1.);
                let palm = matches!(kind, 3 | 4);
                if row == 1 {
                    u = if palm {
                        u * 1.09 + lift * 3.
                    } else {
                        -u * 1.07
                    };
                    v = v * 1.075 + lift * (u * 0.22).sin() * 1.75;
                }
                if frames == 8 {
                    let outer = (u.abs() / width * 2.).min(1.);
                    let beat = i as f64 * std::f64::consts::TAU / 8. + v * 0.076;
                    let branch = beat
                        + if u < -6. {
                            1.3
                        } else if u > 7. {
                            -1.4
                        } else {
                            0.
                        };
                    // Upper tips lead the long side boughs. Palm tips droop
                    // further, with a second shorter wave along the leaf.
                    u -= lift * (0.54 * beat.sin() + 0.55 * outer * branch.sin());
                    v -= lift
                        * outer
                        * ((branch + u * 0.1).cos() * if palm { 1.48 } else { 0.78 }
                            + if palm {
                                0.38 * (2. * branch + u * 0.25).sin()
                            } else {
                                0.
                            });
                }
                // These two adjacent crowns overlap in x but not y on the master.
                let mut p =
                    if (kind == 3 && v > -34. && u < -14.) || (kind == 2 && v < -30. && u > 27.) {
                        [0; 4]
                    } else {
                        atlas.sample(rect, [u + root, v + height - 3.], [width, height])
                    };
                if p[1] > p[0] && (row == 1 || kind == 0) {
                    p[0] = p[0].saturating_sub(13);
                    p[2] = p[2].saturating_add(if kind == 0 { 21 } else { 12 });
                }
                shade(
                    p,
                    x,
                    y,
                    scale * (width * 0.43 + s * 5.),
                    scale * (4. + s * height * 0.38),
                )
            });
        }
    }
}

fn undergrowth(dir: &Path, atlas: &Atlas) {
    let boxes = [
        [25, 40, 300, 306],
        [341, 40, 590, 299],
        [650, 49, 894, 296],
        [955, 23, 1228, 305],
        [12, 363, 302, 602],
        [328, 313, 617, 630],
        [625, 380, 933, 605],
        [956, 347, 1245, 597],
        [37, 626, 280, 927],
        [316, 650, 614, 926],
        [625, 641, 940, 911],
        [944, 640, 1247, 910],
        [2, 962, 309, 1213],
        [314, 958, 625, 1217],
        [651, 934, 915, 1227],
        [940, 940, 1243, 1225],
    ];
    // Installed decoration identity, independent study, visible extent.
    for (id, source, w, h) in [
        (0, 0, 10, 9),
        (1, 1, 13, 11),
        (5, 4, 36, 19),
        (6, 5, 39, 45),
        (9, 3, 20, 16),
        (10, 10, 35, 25),
        (12, 8, 27, 42),
        (13, 9, 29, 31),
        (14, 14, 24, 24),
        (15, 13, 23, 17),
        (16, 11, 30, 22),
        (17, 12, 25, 17),
        (18, 10, 16, 12),
        (19, 14, 17, 19),
        (20, 14, 12, 15),
        (31, 5, 46, 53),
        (32, 7, 37, 35),
        (34, 2, 11, 8),
        (40, 15, 22, 14),
        (41, 3, 19, 11),
        (42, 15, 18, 10),
        (255, 6, 23, 15),
    ] {
        let name = if id == 255 {
            "stump"
        } else {
            DECOR.iter().find(|p| p.base as u8 == id).unwrap().name
        };
        let ax = w / 2 + 6;
        Sheet {
            dir,
            role: name.into(),
            size: [w + 14, h + 10],
            anchor: [ax, h + 1],
            frames: 1,
            variants: 1,
        }
        .write(|x, y, _, _| {
            let (w, h) = (w as f64, h as f64);
            let flip = matches!(id, 18 | 19 | 31 | 41 | 42);
            let mut u = if flip { -x } else { x };
            if id == 31 {
                u += 3. * (y * 0.2).sin()
            }
            let mut p = atlas.sample(boxes[source], [u + w / 2., y + h - 2.], [w, h]);
            if id == 41 && p[0] > p[2] && p[0] > p[1] {
                p = [p[2].saturating_add(38), p[1].saturating_add(36), p[0], p[3]];
            }
            if matches!(id, 18 | 40) {
                p[0] = p[0].saturating_sub(34);
                p[2] = p[2].saturating_add(23);
            }
            shade(p, x, y, w * 0.52, 1.75)
        });
    }
}

// Sow the same tufts in each stage. Draw the back furrows first so that
// the green blades, then heavy heads, progressively cover the dark soil.
fn grain(kind: usize, stage: usize) -> Vec<Pixel> {
    let mut field = vec![[0; 4]; 76 * 50];
    let mut dot = |x: i32, y: i32, rgb: u32| {
        let [_, r, g, b] = rgb.to_be_bytes();
        field[((y + 33) * 76 + x + 38) as usize] = [r, g, b, 255];
    };
    let mut state = 8263 + kind as u32 * 153;
    let mut rand = |n: i32| {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        ((state >> 16) as i32) % n
    };
    let [base, mid, tip, lit] = [
        [0x495335, 0x82923c, 0xabbc4a, 0xe1df65],
        [0x375837, 0x638d37, 0x99b442, 0xd1d95a],
        [0x414a31, 0x74822c, 0xa59c37, 0xe7d562],
        [0x743733, 0x9d542c, 0xd98936, 0xffdb72],
        [0x714939, 0x9f6136, 0xc18744, 0xf4bf6c],
    ][stage];
    for row in (-5i32..=5).step_by(2) {
        let extent = 31 - row * row / 2;
        for col in (-extent..=extent - 3).step_by(4) {
            let x = col + rand(3) + 1;
            let y = 2 * row + rand(2);
            let extra = rand(4);
            let lean = if kind == 1 { -1 } else { 1 };
            let glint = if (col / 9 + row) % 3 == 0 { tip } else { lit };
            for j in -2..=2 {
                dot(x + j, y, if j < 1 { 0x754533 } else { 0x925935 });
            }
            for blade in -1..=1 {
                let variation = extra + rand(3);
                let height = [2, 6, 9, 12, 2][stage]
                    + if matches!(stage, 0 | 4) {
                        variation / 2
                    } else {
                        variation
                    }
                    - blade * blade;
                let drift = if stage == 4 { 0 } else { blade * 2 + lean };
                for k in 0..height {
                    let u = x + blade + drift * k * k / (height * height);
                    let color = if k < height / 3 {
                        base
                    } else if k < height - 2 {
                        mid
                    } else {
                        tip
                    };
                    dot(u, y - k, color);
                    if k > height / 2 && blade < 1 {
                        dot(u - 1, y - k, tip)
                    }
                }
                let a = x + blade + drift;
                if (2..=3).contains(&stage) && blade == 0 {
                    for j in 0..5 {
                        let u = a + j * lean / 2;
                        dot(u + 1, y - height - j, mid);
                        dot(u, y - height - j, if j < 2 { tip } else { glint });
                        if j % 2 == 1 {
                            dot(u - 1, y - height - j, glint)
                        }
                    }
                } else if stage == 4 || blade <= 0 {
                    dot(
                        a - lean,
                        y - height + 1,
                        if stage == 4 || blade == 0 { glint } else { tip },
                    );
                }
            }
        }
    }
    field
}

fn main() {
    let mut args = env::args_os().skip(1);
    let source = args
        .next()
        .expect("directory with trees.png and plants.png");
    let source = Path::new(&source);
    let dir = args.next().expect("new output directory");
    let dir = Path::new(&dir);
    fs::create_dir(dir).unwrap();
    trees(dir, &Atlas::open(&source.join("trees.png"), 1536, 1024));
    undergrowth(dir, &Atlas::open(&source.join("plants.png"), 1254, 1254));
    for kind in 1..=2 {
        let stages: Vec<_> = (0..5).map(|stage| grain(kind, stage)).collect();
        for (prefix, frames, start) in [("grain", 4, 0), ("stubble", 1, 4)] {
            Sheet {
                dir,
                role: format!("{prefix}{kind}"),
                size: [76, 50],
                anchor: [38, 33],
                frames,
                variants: 1,
            }
            .write(|x, y, i, _| {
                let p = stages[start + i][(y + 33.) as usize * 76 + (x + 38.) as usize];
                shade(p, x, y * 0.68, 34., 1.)
            });
        }
    }
}
