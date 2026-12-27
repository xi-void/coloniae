//! Offline sprite-sheet compiler for the independent M017.1 sakura master.
//! Takes a 1254-square transparent PNG and a new sheet directory. No game inputs.
use std::{
    env,
    fs::{self, File},
    io::{BufReader, BufWriter},
    path::Path,
};

const D: usize = 4;
type Pixel = [u8; 4];

struct Pose {
    scale: f64,
    tilt: f64,
    variant: usize,
    phase: usize,
    mature: bool,
}

fn composite(p: Pixel, q: Pixel) -> Pixel {
    let a = u32::from(p[3]) * 255;
    let b = u32::from(q[3]) * (255 - u32::from(p[3]));
    if a + b == 0 {
        return [0; 4];
    }
    let mut color = [0; 4];
    for i in 0..3 {
        color[i] = ((a * u32::from(p[i]) + b * u32::from(q[i]) + (a + b) / 2) / (a + b)) as u8;
    }
    color[3] = ((a + b + 127) / 255) as u8;
    color
}

impl Pose {
    fn sample(&self, master: &[Pixel], x: f64, y: f64) -> Pixel {
        let t = self.phase as f64 * std::f64::consts::TAU / 8.;
        let (sin, cos) = self.tilt.sin_cos();
        // Hinged at the trunk. As the crown falls, depth is foreshortened.
        let (mut u, mut v) = (x / self.scale, y / (self.scale * (1. - 0.62 * sin)));
        (u, v) = (u * cos + v * sin, v * cos - u * sin);
        if self.variant == 1 {
            u = -u / 0.93;
            v = v / 0.95 + (u * 0.22).sin() * 1.75 * ((-v - 16.) / 16.).clamp(0., 1.);
        }
        // Branches pivot independently about their forks. The lower bole
        // and roots stay fixed. Shorter upper boughs lead the heavy ones.
        if self.mature && v < -15. {
            let outer = (u.abs() / 23.).min(1.);
            let lift = ((-v - 15.) / 22.).clamp(0., 1.);
            let bough = if u < -7. {
                1.8
            } else if u > 8. {
                -1.2
            } else {
                0.
            };
            u -= (t + bough + v * 0.08).sin() * lift * (0.38 + outer * 0.48);
            v -= (t + bough + u * 0.12).cos() * outer * lift * 0.79;
        }
        let (px, py) = ((u + 25.) * 1254. / 54., (v + 53.) * 1254. / 57.);
        if !(0.0..1254.).contains(&px) || !(0.0..1254.).contains(&py) {
            return [0; 4];
        }
        let mut p = master[py as usize * 1254 + px as usize];
        if p[0] > 180 && p[2] > 85 && v < -13. {
            // Compress the peach-white cap to the old rose highlights.
            let light = (f64::from(p[1]) - 120.).max(0.);
            p[0] = p[0].min(251);
            p[1] = (120. + light * 0.60).min(f64::from(p[1])) as u8;
            p[2] = (f64::from(p[2]) + light * 0.11 + 5.).min(183.) as u8;
        }
        p
    }

    fn ground(&self, x: f64, y: f64) -> Pixel {
        let (u, v) = (x / self.scale, y / self.scale);
        let edge = ((u - 5. - 17. * self.tilt.sin()) / 22.).powi(2) + ((v + 1.) / 6.4).powi(2);
        let root = (u / 10.).powi(2) + (v / 3.3).powi(2);
        let shade = (1. - edge).max(0.) * 94. + (1. - root).max(0.) * 91.;
        let mut c = [60, 43, 91, shade as u8];
        if self.mature {
            // Broken groups on the soil, plus one drifting petal.
            for (i, (mut a, mut b)) in [
                (-18., -1.),
                (-16., 0.),
                (-15., -2.),
                (-12., 4.),
                (-10., 4.7),
                (-8., 3.),
                (-4., 5.),
                (2., 4.),
                (12., 2.),
                (13., 3.),
                (15., 2.),
                (17., -3.),
                (20., -2.),
                (23., 0.),
                (-20., -12.),
            ]
            .into_iter()
            .enumerate()
            {
                if self.variant == 1 {
                    a = -a;
                }
                if i == 14 {
                    let step = self.phase as f64;
                    a += (step * 0.85).sin() * 2.2;
                    b += step * 1.14;
                }
                if (u - a).abs() + 1.3 * (v - b).abs() < 0.94 {
                    let mut petal = if i % 3 == 0 {
                        [250, 171, 174, 225]
                    } else {
                        [231, 108, 144, 210]
                    };
                    if i == 14 {
                        petal[3] = [0, 128, 203, 213, 218, 191, 126, 37][self.phase];
                    }
                    c = composite(petal, c);
                }
            }
        }
        c
    }

    fn pixel(&self, master: &[Pixel], x: usize, y: usize) -> Pixel {
        let d = D as f64;
        let (x, y) = (x as f64 / d - 31., y as f64 / d - 55.);
        let mut sum = [0u32; 4];
        // Supersample coverage in source space, no intermediate palette.
        for j in 0..4 {
            for i in 0..4 {
                let p = self.sample(
                    master,
                    x + (f64::from(i) + 0.5) / (4. * d),
                    y + (f64::from(j) + 0.5) / (4. * d),
                );
                for k in 0..3 {
                    sum[k] += u32::from(p[k]) * u32::from(p[3]);
                }
                sum[3] += u32::from(p[3]);
            }
        }
        let mut p = [0; 4];
        for k in 0..3 {
            p[k] = ((sum[k] + sum[3] / 2) / sum[3].max(1)) as u8;
        }
        p[3] = ((sum[3] + 8) / 16) as u8;
        composite(p, self.ground(x + 0.125, y + 0.125))
    }
}

fn sheet(dir: &Path, master: &[Pixel], name: &str, width: usize, count: usize, variants: usize) {
    let (w, h) = (width * D, 72 * D);
    let mut pixels = vec![[0u8; 4]; w * h * count * variants];
    for variant in 0..variants {
        for phase in 0..count {
            let pose = Pose {
                scale: if count == 3 {
                    [0.31, 0.51, 0.74][phase]
                } else {
                    1.
                },
                tilt: if count == 4 {
                    [0.14, 0.48, 0.97, 1.48][phase]
                } else {
                    0.
                },
                phase,
                variant,
                mature: count == 8,
            };
            for y in 0..h {
                for x in 0..w {
                    pixels[(variant * h + y) * w * count + phase * w + x] =
                        pose.pixel(master, x, y);
                }
            }
        }
    }
    let file = File::create_new(dir.join(name)).unwrap();
    let mut enc = png::Encoder::new(
        BufWriter::new(file),
        (w * count) as u32,
        (h * variants) as u32,
    );
    enc.set_color(png::ColorType::Rgba);
    enc.write_header()
        .unwrap()
        .write_image_data(pixels.as_flattened())
        .unwrap();
}

fn main() {
    let mut args = env::args_os().skip(1);
    let file = File::open(args.next().expect("master PNG")).unwrap();
    let dir = args.next().expect("new output directory");
    let dir = Path::new(&dir);
    let mut reader = png::Decoder::new(BufReader::new(file)).read_info().unwrap();
    assert_eq!((reader.info().width, reader.info().height), (1254, 1254));
    assert_eq!(
        reader.output_color_type(),
        (png::ColorType::Rgba, png::BitDepth::Eight)
    );
    let mut master = vec![[0u8; 4]; 1254 * 1254];
    reader.next_frame(master.as_flattened_mut()).unwrap();
    reader.finish().unwrap();
    fs::create_dir(dir).unwrap();
    sheet(dir, &master, "blossom.png", 64, 8, 2);
    sheet(dir, &master, "sapling.png", 64, 3, 1);
    sheet(dir, &master, "felling.png", 96, 4, 2);
}
