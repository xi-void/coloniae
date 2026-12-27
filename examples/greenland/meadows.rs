//! Original double-density, wraparound landscape studies. All brushes,
//! colours and arrangements live here. Nothing is placed during play.
use std::{fs::File, io::BufWriter};

type Rgb = [u8; 3];
type Point = (i32, i32);

struct Brush {
    width: i32,
    height: i32,
    seed: u32,
    pixels: Vec<Rgb>,
    alpha: Vec<u8>,
}

fn offset(c: Rgb, d: i32) -> Rgb {
    c.map(|x| (i32::from(x) + d).clamp(0, 255) as u8)
}

impl Brush {
    fn roll(&mut self, n: i32) -> i32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.seed >> 8) as i32) % n
    }
    fn index(&self, x: i32, y: i32) -> usize {
        (y.rem_euclid(self.height) * self.width + x.rem_euclid(self.width)) as usize
    }
    fn mark(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for j in y..y + h {
            for i in x..x + w {
                let k = self.index(i, j);
                self.pixels[k] = c;
                self.alpha[k] = 255;
            }
        }
    }

    fn grass(&mut self, kind: &str) {
        let summer = kind == "summer";
        let lush = kind == "lush";
        let base = match kind {
            "summer" => [153, 170, 89],
            "lush" => [115, 153, 87],
            _ => [133, 162, 86],
        };
        // Short overlapping strokes follow the local grain, with breaks
        // between the warm tips, cool undergrowth and low arching leaves.
        self.pixels.fill(base);
        let area = self.width * self.height;
        for (size, contrast) in [(32, 5), (11, 6), (4, 6)] {
            for _ in 0..area * 2 / (size * size) {
                let x = self.roll(self.width);
                let y = self.roll(self.height);
                let bg = self.pixels[self.index(x, y)];
                let light = self.roll(contrast * 2 + 1) - contrast;
                let tint = if light > 0 {
                    [light + 3, light, light / 2]
                } else {
                    [light - 2, light, light / 3]
                };
                let color = std::array::from_fn(|i| {
                    let center = i32::from(base[i]);
                    let v = (i32::from(bg[i]) * 3 + center) / 4 + tint[i];
                    v.clamp(center - 20, center + 22) as u8
                });
                let lean = self.roll(3) - 1;
                for _ in 0..12 {
                    let dx = self.roll(size * 2) - size;
                    let dy = self.roll(size) - size / 2 + lean * dx / 4;
                    let w = 2 + self.roll(size / 2 + 1);
                    let h = 2 + self.roll(size / 3 + 1);
                    self.mark(x + dx, y + dy, w, h, color);
                }
            }
        }
        let count = if lush {
            58
        } else if summer {
            104
        } else {
            78
        };
        for _ in 0..area / count {
            let x = self.roll(self.width);
            let y = self.roll(self.height);
            let bg = self.pixels[self.index(x, y)];
            let tuft = self.roll(9) == 0;
            let n = if tuft {
                3 + self.roll(4)
            } else {
                1 + self.roll(3)
            };
            let wind = self.roll(3) - 1;
            for k in 0..n {
                let u = x + k * 3;
                let v = y + self.roll(5);
                let rise = if tuft {
                    3 + self.roll(4)
                } else {
                    1 + self.roll(3)
                };
                let lean = wind + self.roll(3) - 1;
                let tip = if summer && tuft {
                    [199, 193, 101]
                } else {
                    offset(bg, 9 + self.roll(14))
                };
                let shade = offset(bg, -9 - self.roll(11));
                self.mark(u, v, 3, 2, shade);
                for i in 1..=rise {
                    self.mark(
                        u + lean * i / 2,
                        v - i,
                        2,
                        1,
                        if i > rise / 2 { tip } else { shade },
                    );
                }
            }
        }
        // Match the index of a blade in both variant rows. Broad flicks
        // change underneath it but the variant crossfade never ghosts it.
        let saved = self.seed;
        self.seed = match kind {
            "lush" => 18771,
            "summer" => 903,
            _ => 413,
        };
        self.botany(kind);
        self.seed = saved;
    }

    fn dot(&mut self, x: i32, y: i32, color: Rgb) {
        // A whole gameplay pixel survives the 2:1 area reduction.
        self.mark(x * 2, y * 2, 2, 2, color);
    }

    fn tuft(&mut self, (x, y): Point, gold: bool) {
        // A single previous blade may sit under the root. Sample both
        // sides so the next clump does not compound its shade.
        let left = self.pixels[self.index(2 * x - 4, 2 * y)];
        let right = self.pixels[self.index(2 * x + 4, 2 * y)];
        let bg = std::array::from_fn(|i| left[i].midpoint(right[i]));
        let shade = offset(bg, -22);
        let tip = if gold {
            [211, 199, 103]
        } else {
            offset(bg, 33)
        };
        let mid = offset(bg, 17);
        let wind = self.roll(3) - 1;
        let h = self.roll(4) + 2;
        self.dot(x, y, offset(bg, -14));
        self.dot(x + 1, y, offset(bg, -10));
        for i in 1..=h {
            let u = x + wind * i / 2;
            self.dot(u, y - i, if i == h { tip } else { shade });
            if i >= 2 {
                self.dot(u + 1, y - i + 1, mid);
            }
        }
        let wide = self.roll(2) == 0;
        for dir in [-1, 1] {
            let end = if (dir < 0) == wide { 3 } else { h - 2 };
            for i in 1..=end {
                let u = x + dir * i;
                let v = y - (i + 1) / 2 - if wind == dir { i / 2 } else { 0 };
                self.dot(u, v, shade);
                self.dot(u, v - 1, if i == end { tip } else { mid });
            }
        }
    }

    fn bud(&mut self, (x, y): Point, pink: bool) {
        let (petal, light, base) = if pink {
            ([236, 154, 151], [255, 213, 198], [187, 118, 124])
        } else {
            ([236, 219, 147], [250, 237, 182], [191, 156, 78])
        };
        for j in 1..=3 {
            self.dot(x + j / 3, y - j, [100, 126, 60]);
        }
        self.dot(x, y - 4, petal);
        self.dot(x + 1, y - 4, base);
        self.dot(x + 1, y - 5, light);
        self.dot(x + 2, y - 4, petal);
        if pink {
            self.dot(x, y - 5, light);
            self.dot(x + 2, y - 5, light);
            self.dot(x + 1, y - 6, petal);
            self.dot(x + 1, y - 3, base);
        }
    }

    fn clover(&mut self, (x, y): Point, large: bool) {
        let low = [75, 117, 74];
        let mid = [128, 168, 77];
        let sun = [173, 192, 99];
        let shade = [91, 135, 80];
        for i in -2..=2 {
            self.dot(x + i, y + 1, shade);
        }
        self.dot(x, y, low);
        self.dot(x, y - 1, mid);
        let spread = if large { 3 } else { 2 };
        for (u, v) in [(-spread, -2), (0, -spread - 2), (spread, -2)] {
            let (a, b) = (x + u, y + v);
            self.dot(x + u / 2, y - 2, low);
            self.dot(a, b + 1, low);
            self.dot(a + 1, b + 1, shade);
            self.dot(a, b, mid);
            self.dot(a + 1, b, sun);
            if large {
                self.dot(a - 1, b, mid);
                self.dot(a, b - 1, sun);
                self.dot(a - 1, b + 1, low);
                self.mark(2 * a - 1, 2 * b - 1, 2, 2, [191, 207, 103]);
            }
        }
    }

    fn stalk(&mut self, (x, y): Point, dir: i32, head: bool) {
        let length = 6 + self.roll(5);
        let bend = 3 + self.roll(4);
        for j in 0..length {
            let u = x + dir * bend * j * j / (length * length);
            self.dot(
                u,
                y - j,
                if j < length / 2 {
                    [120, 142, 60]
                } else {
                    [192, 180, 83]
                },
            );
            self.mark(2 * u, 2 * (y - j), 1, 2, [210, 194, 88]);
        }
        if head {
            let u = x + dir * (bend - 1);
            let v = y - length;
            for (dx, dy) in [(0, 1), (1, 0), (2, 0), (3, -1)] {
                self.dot(u + dir * dx, v + dy, [216, 175, 79]);
                self.dot(u + dir * dx, v + dy - 1, [243, 214, 129]);
            }
        }
    }

    fn botany(&mut self, kind: &str) {
        let (w, h) = (self.width / 2, self.height / 2);
        // Scattered families of blades, followed by much rarer landmarks.
        for _ in 0..if kind == "lush" { 83 } else { 59 } {
            let x = self.roll(w);
            let y = self.roll(h);
            for _ in 0..1 + self.roll(4) {
                let u = x + self.roll(32);
                let v = y + self.roll(16);
                let gold = kind == "summer" && self.roll(3) > 0;
                self.tuft((u, v), gold);
            }
        }
        let groups = match kind {
            "summer" => 15,
            "lush" => 21,
            _ => 7,
        };
        for i in 0..groups {
            let (x, y) = if i == 0 {
                (110, 74)
            } else {
                (self.roll(w), self.roll(h))
            };
            match kind {
                "lush" => {
                    for j in 0..2 + self.roll(4) {
                        let u = x + 8 * j + self.roll(5);
                        let v = y + self.roll(8);
                        self.clover((u, v), j == 1 || j == 3);
                    }
                    if i % 4 == 0 {
                        self.bud((x + 10, y), true);
                    }
                }
                "summer" => {
                    let wind = if self.roll(3) == 0 { -1 } else { 1 };
                    self.tuft((x, y), true);
                    for j in 0..2 + self.roll(3) {
                        let u = x + wind * j * 4;
                        let v = y + self.roll(5);
                        self.stalk((u, v), wind, j == 1 || j == 2);
                    }
                }
                _ => {
                    self.tuft((x, y), false);
                    self.bud((x + 1, y - 1), false);
                    if i % 3 == 0 {
                        self.bud((x - 3, y + 1), false);
                    }
                }
            }
        }
    }

    // Pixel clusters for coral, apricot, buttercup, daisy and two violets.
    // Upper petal, lit plane, shaded petal and lower reflected light.
    fn bloom(&mut self, (x, y): Point, hue: usize, big: bool) {
        let [light, mid, dark, under] = [
            [
                [255, 205, 202],
                [255, 143, 161],
                [231, 98, 133],
                [174, 80, 109],
            ],
            [
                [255, 227, 170],
                [255, 175, 121],
                [244, 127, 99],
                [183, 90, 73],
            ],
            [
                [255, 244, 161],
                [255, 207, 75],
                [242, 163, 62],
                [181, 125, 55],
            ],
            [
                [255, 255, 243],
                [255, 245, 219],
                [232, 209, 187],
                [165, 144, 122],
            ],
            [
                [232, 213, 255],
                [199, 157, 236],
                [154, 115, 203],
                [113, 88, 146],
            ],
            [
                [253, 209, 240],
                [227, 152, 209],
                [189, 106, 170],
                [140, 81, 135],
            ],
        ][hue];
        let r = if big { 3 } else { 2 };
        self.mark(x - 1, y + 1, 3, r, under);
        self.mark(x - r - 1, y, 2 * r + 3, 2, dark);
        self.mark(x - 1, y - r, 3, r * 2 + 1, mid);
        self.mark(x - r - 1, y - 1, r + 1, 2, light);
        self.mark(x + 1, y - 1, r + 1, 2, mid);
        self.mark(x - 1, y - r, 2, 2, light);
        self.mark(x, y + 1, 2, r - 1, dark);
        self.mark(x, y, 2, 2, [206, 122, 53]);
        self.mark(x - 1, y - 1, 2, 2, [255, 228, 86]);
        self.mark(x, y - 1, 1, 1, [255, 251, 188]);
    }

    fn plant(&mut self, (x, y): Point, hue: usize, shape: usize) {
        let height = [6, 10, 14, 19][shape];
        let lean = self.roll(5) - 2;
        // The soft footprint darkens the local material even on a slope.
        for j in -1..=1 {
            for i in -2..4 + shape as i32 * 2 {
                let k = self.index(x + i, y + j);
                if self.alpha[k] == 0 {
                    self.pixels[k] = [59, 53, 92];
                    self.alpha[k] = if j == 0 { 92 } else { 51 };
                }
            }
        }
        let stems: &[Point] = match shape {
            0 | 1 => &[(0, 0)],
            2 => &[(-6, 4), (1, 0), (6, 6)],
            _ => &[(-6, 6), (6, 5), (0, 0)],
        };
        for &(dx, dy) in stems {
            let top = height - dy;
            for k in 1..=top {
                let u = x + (dx + lean) * k / top;
                self.mark(u, y - k, 2, 1, [76, 110, 51]);
                self.mark(u - 1, y - k, 1, 1, [167, 184, 68]);
            }
        }
        if shape > 0 {
            for (dx, dy) in [(-4, -5), (2, -3), (-2, -2)] {
                self.mark(x + dx, y + dy, 3, 3, [81, 120, 51]);
                self.mark(x + dx, y + dy, 3, 1, [182, 199, 78]);
                self.mark(x + dx - 1, y + dy - 1, 2, 2, [157, 183, 74]);
            }
        }
        for &(dx, dy) in stems {
            let (u, v) = (x + dx + lean, y - height + dy);
            if shape == 3 {
                for i in 0..4 {
                    let p = u + 2 * (i % 2) - 1;
                    self.mark(p - 1, v - 2 * i, 4, 4, [127, 85, 157]);
                    self.mark(p - 2, v - 2 * i, 3, 3, [199, 137, 211]);
                    self.mark(p - 2, v - 2 * i, 2, 1, [245, 206, 244]);
                }
            } else {
                self.bloom((u, v), hue, shape != 0);
            }
        }
    }

    fn bouquet(&mut self, (x, y): Point, style: usize) {
        // Asymmetric groups, in back-to-front order. Keep tall lupines
        // together with daisies, warm poppies and stray small blooms.
        let groups: &[&[(i32, i32, usize, usize)]] = &[
            &[
                (-7, -14, 0, 1),
                (12, -11, 3, 0),
                (-19, -3, 1, 2),
                (4, 2, 0, 2),
                (15, 5, 5, 1),
                (-6, 12, 2, 0),
            ],
            &[
                (7, -10, 4, 3),
                (-9, -7, 3, 1),
                (-20, 1, 2, 0),
                (15, 4, 5, 0),
                (-3, 6, 3, 2),
            ],
            &[
                (-16, -9, 4, 0),
                (1, -4, 1, 2),
                (20, -2, 2, 1),
                (-9, 6, 0, 1),
                (10, 11, 3, 0),
            ],
            &[
                (-10, -5, 2, 1),
                (14, -2, 4, 1),
                (0, 5, 0, 2),
                (-21, 10, 3, 0),
            ],
            &[(8, -6, 5, 1), (-13, -3, 0, 1), (0, 4, 4, 1)],
            &[(-6, 0, 3, 1), (7, 4, 2, 0)],
            &[(0, 0, 0, 1)],
            &[(-7, -12, 3, 0), (7, -4, 4, 1), (-1, 5, 4, 2), (22, 7, 5, 0)],
            &[
                (-16, -11, 2, 0),
                (-5, 0, 0, 2),
                (8, 7, 3, 0),
                (17, 11, 0, 1),
                (30, 14, 2, 0),
            ],
            &[(-16, 0, 3, 1), (-8, 8, 2, 1), (5, 5, 1, 1), (18, -4, 2, 2)],
            &[
                (-2, -12, 4, 3),
                (10, -5, 1, 0),
                (-12, 3, 5, 2),
                (6, 3, 0, 1),
                (-25, 7, 4, 0),
                (13, 14, 3, 1),
            ],
            &[(-8, -3, 1, 1), (0, 4, 0, 0), (10, 2, 0, 1)],
            &[(0, 0, 3, 0)],
            &[(-18, 1, 2, 0), (0, -2, 3, 2), (16, 7, 3, 0)],
            &[(0, 0, 4, 3), (9, 2, 4, 1)],
        ];
        let sign = if self.roll(2) == 0 { -1 } else { 1 };
        let spread = 8 + self.roll(7);
        let lean = self.roll(7) - 3;
        let palette = match self.roll(6) {
            0 => [1, 2, 0, 3, 5, 4],
            1 => [5, 0, 3, 4, 4, 0],
            2 => [2, 1, 3, 0, 5, 3],
            _ => [0, 1, 2, 3, 4, 5],
        };
        for &(dx, dy, hue, shape) in groups[style] {
            let u = x + sign * (dx * spread + dy * lean) / 10 + self.roll(5) - 2;
            let v = y + dy + dx * lean / 9 + self.roll(5) - 2;
            let color = palette[hue];
            self.plant((u, v), color, shape);
        }
    }

    fn flowers(&mut self) {
        // A few hand-positioned groups set the rhythm. Fill the remaining
        // space in loose drifts with variable gaps, including across seams.
        let mut groups = vec![
            (116, 190, 0),
            (170, 175, 1),
            (145, 221, 2),
            (92, 220, 4),
            (1680, 286, 0),
            (1717, 311, 1),
            (1745, 344, 3),
            (1670, 312, 5),
            (287, 35, 3),
            (327, 62, 1),
            (370, 40, 0),
            (346, 94, 4),
            (439, 567, 2),
            (403, 608, 0),
            (497, 589, 3),
        ];
        for _ in 0..5000 {
            if groups.len() >= 185 {
                break;
            }
            let x = self.roll(self.width);
            let y = self.roll(self.height);
            let gap = 39 + self.roll(71);
            // Leave broad swathes of open grass among the smaller gaps.
            let (u, v) = (
                x as f64 * std::f64::consts::TAU / self.width as f64,
                y as f64 * std::f64::consts::TAU / self.height as f64,
            );
            if (u * 6. + v).sin() + (v * 4. - u * 3.).cos() > 0.79 {
                continue;
            }
            if groups.iter().all(|&(u, v, _)| {
                let dist = |a: i32, n: i32| a.abs().min(n - a.abs());
                let dx = dist(x - u, self.width);
                let dy = dist(y - v, self.height);
                dx * dx + dy * dy * 2 > gap * gap
            }) {
                groups.push((x, y, self.roll(15) as usize));
            }
        }
        groups.sort_by_key(|&(_, y, _)| y);
        for (x, y, style) in groups {
            self.bouquet((x, y), style);
        }
    }
}

pub(super) fn write(file: File, kind: &str) -> Result<(), Box<dyn std::error::Error>> {
    let (width, height, rows) = if kind == "flowers" {
        (1792, 896, 1)
    } else {
        (896, 448, 2)
    };
    let mut image = Brush {
        width,
        height,
        seed: 173,
        pixels: vec![[0; 3]; (width * height) as usize],
        alpha: vec![0; (width * height) as usize],
    };
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(BufWriter::new(file), width as u32, (height * rows) as u32);
    if kind == "flowers" {
        image.flowers();
        for ([r, g, b], a) in image.pixels.into_iter().zip(image.alpha) {
            bytes.extend_from_slice(&[r, g, b, a]);
        }
        encoder.set_color(png::ColorType::Rgba);
    } else {
        for _ in 0..rows {
            image.grass(kind);
            bytes.extend_from_slice(image.pixels.as_flattened());
        }
        encoder.set_color(png::ColorType::Rgb);
    }
    encoder.write_header()?.write_image_data(&bytes)?;
    Ok(())
}
