//! Original, native-grid terrain brushes. All marks wrap, including the
//! footprints of objects whose centers land at the edge of the canvas.
use std::{fs::File, io::BufWriter};

type Color = [u8; 3];
fn mix(a: Color, b: Color, t: f64) -> Color {
    std::array::from_fn(|i| {
        (f64::from(a[i]) + (f64::from(b[i]) - f64::from(a[i])) * t.clamp(0., 1.)).round() as u8
    })
}
fn ramp(colors: &[Color], t: f64) -> Color {
    let t = t.clamp(0., 1.) * (colors.len() - 1) as f64;
    let i = (t as usize).min(colors.len() - 2);
    mix(colors[i], colors[i + 1], t - i as f64)
}
struct Brush {
    width: i32,
    height: i32,
    seed: u32,
    field: Vec<f64>,
    paint: Vec<Color>,
}
impl Brush {
    fn roll(&mut self, n: i32) -> i32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.seed >> 8) as i32) % n
    }
    fn at(&self, x: i32, y: i32) -> usize {
        (x.rem_euclid(self.width) + self.width * y.rem_euclid(self.height)) as usize
    }
    fn mark(&mut self, x: i32, y: i32, c: Color, a: f64) {
        let i = self.at(x, y);
        self.paint[i] = mix(self.paint[i], c, a);
    }
    // Wrapped, low-frequency washes. A stretched grid for horizontal ripples.
    fn wash(&self, x: i32, y: i32, w: i32, h: i32) -> f64 {
        let col = x.div_euclid(w) * w;
        let row = y.div_euclid(h) * h;
        let f = |i, j| self.field[self.at(i, j)];
        let line = |r| f(col, r) + (f(col + w, r) - f(col, r)) * f64::from(x - col) / f64::from(w);
        line(row) + (line(row + h) - line(row)) * f64::from(y - row) / f64::from(h)
    }
    // The drift direction need not divide the width. Blend the two
    // phases over the final cell so the next repeat begins continuously.
    fn slant(&self, x: i32, y: i32, pitch: i32, h: i32) -> f64 {
        let drift = |u: i32| self.wash(x, y + u.div_euclid(pitch), 28, h);
        let fade = f64::from((x + 28 - self.width).max(0)) / 28.;
        drift(x) * (1. - fade) + drift(x - self.width) * fade
    }
    fn stone(&mut self, x: i32, y: i32, r: i32, snow: bool) {
        let lip = self.roll(3);
        for j in -r..=2 {
            for i in -r - 2..=r + 3 {
                let d = i * i + 2 * j * j;
                if d <= r * r + r + 1 && j <= 0 {
                    let cap = j * 2 + i / 2 <= -r + lip;
                    let light = if cap {
                        0.8
                    } else if i + j < 0 {
                        0.48
                    } else {
                        0.2
                    };
                    let mut col = ramp(
                        &[[101, 81, 104], [180, 138, 130], [255, 222, 179]],
                        light + f64::from(self.roll(15)) / 100.,
                    );
                    if snow && cap {
                        col = if i < 0 {
                            [255, 242, 219]
                        } else {
                            [218, 218, 238]
                        };
                    }
                    self.mark(x + i, y + j, col, 0.88);
                } else if (i - 1).pow(2) + 3 * (j - 1).pow(2) <= r * r + 2 {
                    self.mark(x + i, y + j, [88, 70, 100], 0.38);
                }
            }
        }
    }
    fn tuft(&mut self, x: i32, y: i32, h: i32, reed: bool) {
        for i in -4..=4 {
            self.mark(x + i, y, [67, 62, 81], 0.35);
        }
        for side in [-1, 1, 0] {
            let len = h - self.roll(h / 2 + 1);
            for j in 0..len {
                let u = x + side * (1 + 3 * j * j / (len * len));
                self.mark(u + 1, y - j, [72, 83, 56], 0.9);
                self.mark(
                    u,
                    y - j,
                    mix(
                        [107, 120, 56],
                        [246, 222, 108],
                        f64::from(j + 1) / f64::from(len),
                    ),
                    1.,
                );
            }
        }
        if reed {
            for j in 1..=h + 2 {
                self.mark(x - 1, y - j, [110, 90, 54], 1.);
            }
            for j in h..h + 3 {
                self.mark(x - 1, y - j, [157, 79, 51], 1.);
                self.mark(x - 2, y - j, [230, 145, 78], 1.);
            }
        }
    }
    fn flower(&mut self, x: i32, y: i32, rose: bool) {
        let tip = if rose {
            [255, 182, 156]
        } else {
            [255, 231, 141]
        };
        for (i, j) in [(-1, 0), (1, 0), (0, 1), (0, -1)] {
            self.mark(x + i, y + j, tip, 1.);
        }
        self.mark(x, y, [255, 248, 213], 1.);
    }

    fn marsh(&mut self) {
        let mut pools = Vec::new();
        let mut banks = Vec::new();
        for y in 0..self.height {
            for x in 0..self.width {
                let n = |w, h| self.wash(x, y, w, h);
                let d = n(56, 32)
                    + 0.58 * n(28, 16)
                    + 0.24 * n(14, 8)
                    + 0.14 * n(4, 4)
                    + 0.045 * n(1, 1);
                let turf =
                    0.52 + 0.18 * n(28, 16) + 0.19 * n(7, 4) + 0.13 * n(2, 2) + 0.08 * n(1, 1);
                let ripples = 0.48 + 0.15 * n(14, 2) + 0.07 * n(7, 1) + 0.14 * n(56, 16);
                let c = if d < -0.37 {
                    if d < -0.63 {
                        pools.push((x, y));
                    }
                    let water = ramp(&[[52, 95, 96], [75, 139, 130], [143, 186, 141]], ripples);
                    mix(water, [56, 80, 80], ((d + 0.54) * 3.).max(0.))
                } else if d < -0.25 {
                    ramp(&[[83, 75, 78], [141, 106, 82], [158, 151, 87]], turf)
                } else {
                    if d < 0.03 {
                        banks.push((x, y));
                    }
                    ramp(
                        &[
                            [78, 102, 64],
                            [122, 144, 72],
                            [164, 179, 82],
                            [209, 206, 117],
                        ],
                        turf,
                    )
                };
                self.mark(x, y, c, 1.);
            }
        }
        for i in 0..1450 {
            let (x, y) = banks[self.roll(banks.len() as i32) as usize];
            if i < 215 {
                let h = 6 + self.roll(7);
                self.tuft(x, y, h, i % 4 == 0);
                if i % 5 == 1 {
                    self.flower(x + 4, y - 4, true);
                }
            } else {
                for _ in 0..6 {
                    let u = x + self.roll(8) - 4;
                    let v = y + self.roll(4) - 2;
                    self.mark(u, v + 1, [63, 88, 60], 0.58);
                    for j in 0..=1 {
                        self.mark(u + j, v, [211, 211, 91], 0.66);
                    }
                }
            }
        }
        for i in 0..850 {
            let (x, y) = pools[self.roll(pools.len() as i32) as usize];
            if i % 6 == 0 {
                for k in 0..2 {
                    for j in -1..=1 {
                        for u in -2..=2 {
                            if u * u + 2 * j * j > 4 || (u < 0 && j == 0) {
                                continue;
                            }
                            self.mark(x + u + 4 * k, y + j + 2 - k, [42, 83, 76], 0.6);
                            self.mark(
                                x + u + 4 * k,
                                y + j - k,
                                if j < 0 {
                                    [202, 205, 87]
                                } else {
                                    [151, 178, 65]
                                },
                                1.,
                            );
                        }
                    }
                }
                if i % 18 == 0 {
                    self.flower(x + 1, y - 3, true);
                }
            } else {
                let l = 2 + self.roll(6);
                for j in 0..l {
                    self.mark(
                        x + j,
                        y,
                        [255, 227, 144],
                        if i % 3 == 0 { 0.72 } else { 0.28 },
                    );
                }
            }
        }
    }
    fn drifts(&mut self, snow: bool) {
        let colors = if snow {
            [
                [159, 165, 204],
                [196, 200, 226],
                [229, 222, 230],
                [254, 240, 215],
            ]
        } else {
            [
                [199, 132, 110],
                [225, 156, 117],
                [242, 181, 137],
                [255, 213, 163],
            ]
        };
        for y in 0..self.height {
            for x in 0..self.width {
                let n = |w, h| self.wash(x, y, w, h);
                let t = y + (n(56, 16) * 6. + n(14, 8) * 1.5) as i32;
                let wave = self.slant(x, t, 4, 8);
                let crest = (1. - (wave - 0.31).abs() * 5.).max(0.);
                let value = 0.54
                    + wave * 0.21
                    + n(56, 32) * 0.14
                    + n(4, 2) * 0.048
                    + n(2, 1) * 0.046
                    + crest * 0.175;
                self.mark(x, y, ramp(&colors, (value * 24.).round() / 24.), 1.);
            }
        }
        for i in 0..if snow { 9 } else { 19 } {
            let (x, y) = (self.roll(self.width), self.roll(self.height));
            let size = 2 + self.roll(4);
            self.stone(x, y, size, snow);
            if i % 3 != 0 {
                let neighbor = 1 + self.roll(size - 1);
                self.stone(x + size + neighbor, y + 1, neighbor, snow);
            }
            if i % 5 == 1 {
                self.stone(x - size - 2, y - 1, 2, snow);
            }
            if !snow && i % 4 == 0 {
                self.tuft(x - 6, y - 1, 5, false);
            }
        }
    }
    fn rock(&mut self, kind: &str) {
        // Cross bedding, scattered scree, low broken ledges and an alpine
        // pasture. The cool side of a ledge occupies only two or three rows.
        let (colors, pitch, count) = match kind {
            "bedrock" => (
                [
                    [120, 100, 116],
                    [169, 134, 133],
                    [202, 163, 145],
                    [247, 210, 167],
                ],
                3,
                95,
            ),
            "scree" => (
                [
                    [109, 96, 114],
                    [149, 124, 123],
                    [193, 157, 127],
                    [230, 194, 158],
                ],
                5,
                165,
            ),
            "slate" => (
                [
                    [92, 86, 111],
                    [138, 124, 138],
                    [173, 155, 150],
                    [217, 193, 166],
                ],
                2,
                132,
            ),
            "terrace" => (
                [
                    [106, 90, 107],
                    [161, 120, 110],
                    [197, 145, 111],
                    [246, 202, 144],
                ],
                4,
                85,
            ),
            "upland" => (
                [
                    [101, 104, 89],
                    [142, 140, 99],
                    [172, 163, 112],
                    [220, 197, 143],
                ],
                3,
                66,
            ),
            _ => unreachable!(),
        };
        for y in 0..self.height {
            for x in 0..self.width {
                let n = |w, h| self.wash(x, y, w, h);
                let t = y + (3. * n(28, 16)) as i32;
                let band = self.slant(x, t, pitch, 4);
                let stone = 0.5
                    + 0.16 * band
                    + 0.13 * n(28, 16)
                    + 0.10 * n(7, 4)
                    + 0.09 * n(2, 2)
                    + 0.054 * n(1, 1);
                let mut c = ramp(&colors, (stone * 22.).round() / 22.);
                if kind == "upland" {
                    c = mix(c, [122, 157, 82], 0.49 + n(28, 16) * 0.53 + n(7, 4) * 0.23);
                }
                self.mark(x, y, c, 1.);
            }
        }
        for i in 0..count {
            let (x, mut y) = (self.roll(self.width), self.roll(self.height));
            let len = if kind == "scree" {
                5 + self.roll(12)
            } else {
                10 + self.roll(38)
            };
            let ledge = i % 4 == 0;
            let h = if ledge { 2 + self.roll(4) } else { 1 };
            for j in 0..len {
                let v = self.roll(14);
                y -= if v < 4 {
                    v % 3 - 1
                } else {
                    i32::from(j % pitch == 0)
                };
                let z = (len - j).min(j).min(7) as f64 / 7.;
                let a = if ledge { 0.83 } else { 0.50 } * z;
                let level = 1 + self.roll(3);
                for k in 0..h {
                    self.mark(
                        x + j,
                        y + k,
                        mix(colors[0], colors[1], f64::from(level) * 0.14),
                        a,
                    );
                }
                for k in 1..=level {
                    self.mark(x + j, y - k, colors[3], a * if k == 1 { 1. } else { 0.51 });
                }
                if ledge && j % 9 == 4 {
                    for k in -2..h {
                        self.mark(x + j, y + k, colors[0], 0.35 * z);
                    }
                }
                if i % 3 == 0 && v < 5 {
                    self.mark(x + j, y + h, [166, 172, 78], 0.73);
                }
            }
        }
        for i in 0..if kind == "scree" { 510 } else { 110 } {
            let (x, y) = (self.roll(self.width), self.roll(self.height));
            let r = 1 + self.roll(3);
            self.stone(x, y, r, false);
            if i < if kind == "upland" { 85 } else { 13 } {
                self.tuft(x + 4, y, 5, false);
                if i % 2 == 0 {
                    self.flower(x + 8, y - 2, false);
                }
            }
        }
    }
    fn caldera(&mut self, kind: &str) {
        let (hue, amount, step) = match kind {
            "lava" => ([255, 186, 98], 0.48, 16),
            "basalt" => ([213, 122, 84], 0.12, 16),
            "cinder" => ([233, 152, 100], 0.29, 8),
            "magma" => ([252, 203, 129], 0.61, 8),
            "void" => ([126, 111, 145], 0.18, 16),
            _ => unreachable!(),
        };
        for y in 0..self.height {
            for x in 0..self.width {
                // Offset the flow before sampling to keep the surface from
                // following the wash grid. Leave rafts of cooling crust.
                let u = x + (self.wash(x, y, 28, 8) * 8.).round() as i32;
                let v = y + (self.wash(x, y, 14, 8) * 4.).round() as i32;
                let eddy = self.wash(u, v, 28, step)
                    + 0.29 * self.wash(u, v, 7, 4)
                    + 0.08 * self.wash(x, y, 2, 2);
                let heat = amount - eddy.abs() * 0.85 + 0.085 * self.wash(x, y, 7, 1);
                let t = (heat * 20.).round() / 20.;
                let cold = mix([77, 66, 86], [134, 97, 99], 0.5 + eddy * 0.43);
                let fire = mix([177, 88, 72], hue, t * 1.8);
                self.mark(x, y, mix(cold, fire, (t + 0.13) * 3.2), 1.);
            }
        }
    }
}
pub(super) fn write(path: &std::path::Path, kind: &str) -> Result<(), Box<dyn std::error::Error>> {
    let span = match kind {
        "marsh" => 4,
        "snow" | "desert" | "bedrock" | "scree" | "slate" | "terrace" | "upland" | "lava" => 2,
        "basalt" | "cinder" | "magma" | "void" => 1,
        _ => return Err("unknown study".into()),
    };
    let file = File::create_new(path)?;
    let (width, height) = (224 * span, 112 * span);
    let len = (width * height) as usize;
    let mut b = Brush {
        width,
        height,
        seed: crc32fast::hash(kind.as_bytes()),
        field: vec![],
        paint: vec![[0; 3]; len],
    };
    b.field = (0..len)
        .map(|_| f64::from(b.roll(2001)) / 1000. - 1.)
        .collect();
    match kind {
        "marsh" => b.marsh(),
        "snow" | "desert" => b.drifts(kind == "snow"),
        "bedrock" | "scree" | "slate" | "terrace" | "upland" => b.rock(kind),
        _ => b.caldera(kind),
    }
    let mut png = png::Encoder::new(BufWriter::new(file), width as u32, height as u32);
    png.set_color(png::ColorType::Rgb);
    let mut writer = png.write_header()?;
    writer.write_image_data(b.paint.as_flattened())?;
    writer.finish()?;
    Ok(())
}
