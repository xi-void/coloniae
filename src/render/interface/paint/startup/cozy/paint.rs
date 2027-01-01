use super::*;
use crate::assets::visual::Directory;
mod panels;
use crate::assets::visual::{over, scale};
use fontdue::Font;
pub(super) use panels::Grid;
use std::sync::Arc;

// All anchors are measured in the prototype's 480-line design space.
pub(super) struct Layout {
    s: f32,
    center: i32,
    first: i32,
    pitch: i32,
    half: i32,
    height: i32,
    count: usize,
}
impl Layout {
    pub fn new((width, height): (usize, usize), count: usize) -> Self {
        let s = height as f32 / 480.;
        let unit = |n: f32| (n * s).round() as i32;
        let pitch = unit(37.).min(unit(276.) / count as i32);
        Self {
            s,
            center: ((width * 207 / 1000) as i32).max(unit(139.)),
            first: unit(286.) - pitch * count as i32 / 2,
            pitch,
            half: unit(99.5),
            height: pitch - unit(5.),
            count,
        }
    }
    fn extent(&self, y: i32) -> i32 {
        self.half - ((6. * self.s).round() as i32 - y.min(self.height - 1 - y)).max(0)
    }
    pub fn hit(&self, (x, y): Point) -> Option<usize> {
        let dy = y - self.first;
        let line = dy.rem_euclid(self.pitch);
        let row = dy.div_euclid(self.pitch) as usize;
        (row < self.count && line < self.height && (x - self.center).abs() <= self.extent(line))
            .then_some(row)
    }
}

pub(super) struct Painter {
    title: Font,
    text: Font,
    pub pixels: Arc<Vec<u32>>,
    spans: Vec<(usize, usize)>,
}

impl Painter {
    pub fn load(root: &Directory) -> io::Result<Self> {
        let font = |name| {
            let bytes = visual::read(root, name, 512 * 1024)?;
            Font::from_bytes(bytes, fontdue::FontSettings::default()).map_err(io::Error::other)
        };
        Ok(Self {
            title: font("menu/eczar.ttf")?,
            text: font("menu/lora.ttf")?,
            pixels: Arc::default(),
            spans: Vec::new(),
        })
    }

    pub fn prepare(
        &mut self,
        size: (usize, usize),
        heading: &str,
        rows: &[(String, bool)],
        state: State,
        error: Option<&str>,
    ) {
        let layout = Layout::new(size, rows.len());
        let Layout {
            center,
            first,
            pitch,
            height,
            half,
            s,
            ..
        } = layout;
        let unit = |n: f32| (n * s).round() as i32;
        let mut ink = Ink {
            stride: size.0,
            pixels: Arc::make_mut(&mut self.pixels),
        };
        ink.pixels.resize(size.0 * size.1, 0);
        ink.pixels.fill(0);
        let title = first - unit(45.);
        ink.crest(center, title - unit(38.), s);
        ink.type_line(
            &self.title,
            heading,
            (center, title),
            40. * s,
            unit(246.),
            Face::Title,
        );
        if state.page == Page::Main {
            ink.type_line(
                &self.text,
                crate::SUBTITLE,
                (center, title + unit(27.)),
                14. * s,
                unit(199.),
                Face::Normal,
            );
        } else {
            ink.rule(center, title + unit(26.), 92, s);
        }
        for (i, (label, mark)) in rows.iter().enumerate() {
            let focus = i == state.selected;
            let y = first + i as i32 * pitch + if focus && state.pressed { unit(1.) } else { 0 };
            ink.button(&layout, y, focus);
            let cy = y + height / 2;
            if *mark {
                for j in -5..=5i32 {
                    let dy = 2 - (j + 2).abs();
                    for k in 0..2 {
                        ink.cell(
                            (center, cy),
                            (j - 78, dy + k),
                            s,
                            if focus { 0x5c3626 } else { 0xfada91 },
                        );
                    }
                }
            }
            ink.type_line(
                &self.text,
                label,
                (center, cy),
                15.8 * s.min(height as f32 / 30.),
                2 * half - unit(if *mark { 54. } else { 34. }),
                if focus { Face::Selected } else { Face::Normal },
            );
        }
        let bottom = first + pitch * rows.len() as i32;
        ink.rule(center, bottom + unit(10.), 54, s);
        if let Some(message) = error {
            ink.type_line(
                &self.text,
                message,
                (center, bottom + unit(30.)),
                15. * s,
                unit(234.),
                Face::Normal,
            );
        }
        Self::scan(&mut self.spans, &ink);
    }
    fn scan(spans: &mut Vec<(usize, usize)>, ink: &Ink) {
        spans.clear();
        for (y, row) in ink.pixels.chunks_exact(ink.stride).enumerate() {
            if let Some(start) = row.iter().position(|&p| p != 0) {
                let end = row.iter().rposition(|&p| p != 0).unwrap() + 1;
                spans.push((y * ink.stride + start, y * ink.stride + end));
            }
        }
    }

    pub fn overlay(&self, dst: &mut [u32]) {
        for &(start, end) in &self.spans {
            for (p, &c) in dst[start..end].iter_mut().zip(&self.pixels[start..end]) {
                *p = if c >> 24 == 255 { c } else { over(c, *p) };
            }
        }
    }
}

struct Ink<'a> {
    pixels: &'a mut Vec<u32>,
    stride: usize,
}

#[derive(PartialEq)]
enum Face {
    Title,
    Normal,
    Selected,
}

fn gradient(top: u32, bottom: u32, t: f32) -> u32 {
    let weight = (t.clamp(0., 1.) * 255.) as u32;
    scale(top, 255 - weight) + scale(bottom, weight)
}

impl Ink<'_> {
    fn put(&mut self, x: i32, y: i32, rgb: u32, alpha: u32) {
        if x >= 0 && x < self.stride as i32 && y >= 0 {
            if let Some(p) = self.pixels.get_mut(y as usize * self.stride + x as usize) {
                *p = over(scale(0xff000000 | rgb, alpha), *p);
            }
        }
    }

    fn cell(&mut self, (cx, cy): Point, (u, v): Point, s: f32, color: u32) {
        let edge = |n: i32| (n as f32 * s).round() as i32;
        for y in edge(v)..edge(v + 1) {
            for x in edge(u)..edge(u + 1) {
                self.put(cx + x, cy + y, color, 255)
            }
        }
    }

    fn jewel(&mut self, center: Point, r: i32, s: f32, dark: bool) {
        for y in -r..=r {
            let width = r - y.abs();
            for x in -width..=width {
                let edge = x.abs() == width;
                let c = match (dark, edge) {
                    (true, true) => 0x834724,
                    (true, false) => 0xc9883d,
                    (_, true) => 0x9e5933,
                    _ if y <= 0 => 0xffedb5,
                    _ => 0xf2bb6e,
                };
                self.cell(center, (x, y), s, c);
            }
        }
    }

    fn rule(&mut self, x: i32, y: i32, r: i32, s: f32) {
        for sign in [-1, 1] {
            for i in 12..r {
                self.cell((x, y), (sign * i, 1), s, 0x231e35);
                self.cell(
                    (x, y),
                    (sign * i, 0),
                    s,
                    gradient(0xffcd85, 0x98603f, i as f32 / r as f32),
                );
            }
            for n in [8, r] {
                self.jewel((x + sign * (n as f32 * s) as i32, y), 1, s, false)
            }
        }
        self.jewel((x, y), 3, s, false);
    }

    fn crest(&mut self, x: i32, y: i32, s: f32) {
        for side in [-1, 1] {
            for i in 9..49 {
                let v = 5 - (i - 9) * (i - 9) / 110;
                self.cell((x, y), (side * i, v + 1), s, 0x693f3f);
                self.cell((x, y), (side * i, v), s, 0xffcf88);
                if (i - 12) % 6 == 0 {
                    let dir = if i % 12 == 0 { -1 } else { 1 };
                    for u in 1..=8 {
                        let h = (u.min(9 - u) + 1) / 2;
                        for j in 0..=h {
                            self.cell(
                                (x, y),
                                (side * (i + u), v + dir * (u / 2 + j) - u / 4),
                                s,
                                if j == 0 { 0xba7442 } else { 0xffda8b },
                            );
                        }
                    }
                }
            }
            self.jewel(
                (x + side * (54. * s) as i32, y - (10. * s) as i32),
                1,
                s,
                false,
            );
        }
        self.blossom(x, y, s);
    }
    fn blossom(&mut self, x: i32, y: i32, s: f32) {
        // Five notched petals, with a bright heart and a darker lower rim.
        for j in -11..=10 {
            for i in -11..=11 {
                let (u, v) = (i as f32, j as f32);
                let d = u.hypot(v);
                let a = (u.atan2(-v) * 5.).cos();
                let radius = 7.6 + 3.3 * a - 1.6 * ((a - 0.8) * 5.).max(0.);
                let color = if d < 1.6 {
                    0xfff3ad
                } else if d < 3. {
                    if (i + j) % 2 == 0 {
                        0xf5aa39
                    } else {
                        0xc45554
                    }
                } else if d > radius {
                    continue;
                } else if d > radius - 1.3 {
                    if j < -1 {
                        0xffead7
                    } else {
                        0xb34463
                    }
                } else if d < 5.4 {
                    0xf57b88
                } else {
                    0xffb7b2
                };
                self.cell((x, y), (i, j), s, color);
            }
        }
    }

    fn button(&mut self, l: &Layout, top: i32, focus: bool) {
        let k = (l.s.round() as i32).max(1);
        for y in 0..l.height {
            let limit = l.extent(y);
            let t = y as f32 / l.height as f32;
            let lacquer = if focus {
                gradient(0xffedb5, 0xe6a558, t)
            } else {
                gradient(0x3c476c, 0x1d2545, t)
            };
            for x in -limit..=limit {
                let edge = (limit - x.abs()).min(y).min(l.height - 1 - y);
                let color = match edge / k {
                    0 => 0x171526,
                    1 if t < 0.5 => 0xffde9d,
                    1 => 0xb27746,
                    2 if focus => 0xb56a32,
                    2 => 0x26223e,
                    3 if focus => 0xffe6a9,
                    3 => 0x7d6142,
                    _ => lacquer,
                };
                self.put(l.center + x, top + y + 2 * k, 0x0d1020, 150);
                self.put(l.center + x, top + y, color, 255);
            }
        }
        for sign in [-1, 1] {
            let center = (
                l.center + sign * (l.half - (11. * l.s) as i32),
                top + l.height / 2,
            );
            self.jewel(center, if focus { 3 } else { 2 }, l.s, focus);
        }
    }

    fn type_line(
        &mut self,
        font: &Font,
        text: &str,
        (cx, cy): Point,
        max: f32,
        width: i32,
        face: Face,
    ) {
        let title = face == Face::Title;
        let track = if title { 0.003 } else { 0.008 };
        let measure = |px| {
            text.chars()
                .map(|ch| font.metrics(ch, px).advance_width + px * track)
                .sum::<f32>()
        };
        let px = max * (width as f32 / measure(max).max(1.)).min(1.);
        let cap = font.metrics('H', px).height.max(1) as i32;
        let baseline = cy + cap / 2;
        let mut pen = cx as f32 - measure(px) * 0.5;
        let mut glyphs = Vec::new();
        for ch in text.chars() {
            let (m, alpha) = font.rasterize(ch, px);
            glyphs.push((
                pen.round() as i32 + m.xmin,
                baseline - m.height as i32 - m.ymin,
                m.width,
                alpha,
            ));
            pen += m.advance_width + track * px;
        }
        let unit = ((px / if title { 32. } else { 16. }).round() as i32).max(1);
        for pass in (0..if title { 3 } else { 2 }).rev() {
            for (left, top, stride, mask) in &glyphs {
                for (i, &a) in mask.iter().enumerate() {
                    if a == 0 {
                        continue;
                    }
                    let x = left + (i % stride) as i32;
                    let y = top + (i / stride) as i32;
                    let (dx, dy, color) = match (&face, pass) {
                        (Face::Title, 2) => (unit, 3 * unit, 0x101328),
                        (Face::Title, 1) => (0, 2 * unit, 0x854326),
                        (Face::Title, _) => (
                            0,
                            0,
                            gradient(0xffffdf, 0xffbd63, (y - baseline + cap) as f32 / cap as f32),
                        ),
                        (Face::Selected, 1) => (0, unit, 0xffeabc),
                        (Face::Selected, _) => (0, 0, 0x402631),
                        (Face::Normal, 1) => (0, unit, 0x0d1328),
                        (Face::Normal, _) => (0, 0, 0xffe9bd),
                    };
                    self.put(x + dx, y + dy, color, u32::from(a));
                }
            }
        }
    }
}
