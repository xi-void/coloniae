//! Shared two-column desktop. Coordinates refer to the 1280 x 720 study.
//! Generate hit rectangles while painting the cached foreground, so text,
//! widgets, popups and picking all use exactly the same transform.
use super::super::browser::{self, Choice, Target, View, BIOMES, NATIONS, NUMERALS};
use super::*;
use crate::assets::visual::Image;
use std::time::{SystemTime, UNIX_EPOCH};
use Target::*;

const CREAM: u32 = 0xffefc9;
const GOLD: u32 = 0xf5cb86;
const DIM: u32 = 0xc1c3d6;
const MUTED: u32 = 0x969fb9;
const INK: u32 = 0x422337;
const BROWN: u32 = 0x744126;
const HONEY: u32 = 0xffcd6f;
#[derive(Clone, Copy)]
pub(in super::super) struct Grid {
    scale: f32,
    x: i32,
    y: i32,
}
impl Grid {
    pub fn new(m: &Startup) -> Self {
        let (w, h) = m.size();
        let base = h as f32 / 720.;
        let s = match m.scale {
            UiScale::Smaller => base * 0.75,
            UiScale::Original => 2. / 3.,
            UiScale::Large => base * 1.25,
            UiScale::Largest => base * 1.5,
            _ => base,
        }
        .clamp(0.58, (w as f32 / 1060.).min(h as f32 / 708.));
        Self {
            scale: s,
            x: (w as f32 / 2. - 640. * s).round() as i32,
            y: (h as f32 / 2. - 360. * s).round() as i32,
        }
    }
    fn u(self, x: i32) -> i32 {
        (x as f32 * self.scale).round() as i32
    }
    fn point(self, x: i32, y: i32) -> Point {
        (self.x + self.u(x), self.y + self.u(y))
    }
    fn area(self, Rect(x, y, w, h): Rect) -> Rect {
        let (l, t) = self.point(x, y);
        Rect(l, t, self.u(x + w) - self.u(x), self.u(y + h) - self.u(y))
    }
    pub fn local(self, (x, y): Point) -> Point {
        let inv = |n: i32| ((n as f32 + 0.5) / self.scale).floor() as i32;
        (inv(x - self.x), inv(y - self.y))
    }
}

struct PanelInk<'a> {
    ink: Ink<'a>,
    g: Grid,
    title: &'a Font,
    body: &'a Font,
    m: &'a Startup,
    b: &'a Browser,
    hits: Vec<(Rect, Target)>,
}
impl Painter {
    pub(in super::super) fn browser(&mut self, m: &Startup, b: &mut Browser) {
        let (w, h) = m.size();
        let pixels = Arc::make_mut(&mut self.pixels);
        pixels.resize(w * h, 0);
        for (y, line) in pixels.chunks_exact_mut(w).enumerate() {
            let edge = (1. - (y.min(h - 1 - y) as f32 / (h as f32 * 0.23))).max(0.);
            line.fill(scale(0xff0b132b, 62 + (edge * 99.) as u32));
        }
        let mut p = PanelInk {
            ink: Ink { pixels, stride: w },
            g: Grid::new(m),
            body: &self.text,
            title: &self.title,
            m,
            b,
            hits: Vec::new(),
        };
        p.draw();
        Self::scan(&mut self.spans, &p.ink);
        b.hits = p.hits;
    }
}

impl PanelInk<'_> {
    fn hot(&self, id: Target) -> bool {
        self.b.hover == Some(id) || self.b.focus == Some(id)
    }
    fn hit(&mut self, r: Rect, id: Target) -> bool {
        self.hits.push((r, id));
        self.hot(id)
    }
    fn plate(&mut self, r: Rect, cut: i32, top: u32, bottom: u32) {
        let Rect(x, y, w, h) = self.g.area(r);
        let cut = self.g.u(cut);
        for j in 0..h {
            let pad = (cut - j.min(h - 1 - j)).max(0);
            let col = gradient(top, bottom, j as f32 / h as f32) | 0xff000000;
            let l = (x + pad).max(0);
            let end = (x + w - pad).min(self.ink.stride as i32);
            if l < end && y + j >= 0 {
                let base = (y + j) as usize * self.ink.stride;
                if let Some(row) = self
                    .ink
                    .pixels
                    .get_mut(base + l as usize..base + end as usize)
                {
                    row.fill(col)
                }
            }
        }
    }
    fn flat(&mut self, r: Rect, cut: i32, c: u32) {
        self.plate(r, cut, c, c)
    }
    fn line(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let Rect(x, y, ww, hh) = self.g.area(Rect(x, y, w, h));
        for v in y..y + hh.max(1) {
            for u in x..x + ww.max(1) {
                self.ink.put(u, v, c, 255)
            }
        }
    }
    fn diamond(&mut self, x: i32, y: i32, r: i32) {
        self.ink.jewel(self.g.point(x, y), r, self.g.scale, false)
    }
    fn frame(&mut self, r: Rect) {
        self.flat(inset(r, -4), 0, 0x0c1022);
        self.flat(inset(r, -2), 0, 0xf5bc6b)
    }
    fn panel(&mut self, r: Rect) {
        let Rect(x, y, w, h) = r;
        self.flat(Rect(x - 2, y + 5, w + 4, h + 1), 18, 0x100e23);
        for (d, a, b) in [
            (0, 0x100d21, 0x100d21),
            (3, 0xffdf96, 0xd89a54),
            (5, 0x482a29, 0x482a29),
            (7, 0xcb8a45, 0xcb8a45),
            (8, 0x293659, 0x131d35),
            (12, 0x745539, 0x745539),
            (13, 0x212e50, 0x161e38),
        ] {
            self.plate(inset(r, d), 19 - d * 2 / 3, a, b)
        }
        for u in [x + 14, x + w - 14] {
            for v in [y + 14, y + h - 14] {
                self.diamond(u, v, 7);
                self.diamond(u, v, 4)
            }
        }
    }
    fn separator(&mut self, x: i32, y: i32, w: i32) {
        self.line(x, y, w, 1, 0x796044)
    }
    fn rule(&mut self, x: i32, y: i32, w: i32) {
        for side in [-1, 1] {
            let a = if side == -1 { x - w } else { x + 20 };
            self.line(a, y, w - 20, 2, 0xbc7544);
            self.line(a, y, w - 20, 1, GOLD);
            self.diamond(x + w * side, y, 2)
        }
        let (x, y) = self.g.point(x, y);
        self.ink.blossom(x, y, self.g.scale)
    }
    fn heading(&mut self, name: &str) {
        let (x, y) = self.g.point(640, 57);
        let s = self.g.scale;
        self.ink.type_line(
            self.title,
            name,
            (x, y),
            54. * s,
            self.g.u(700),
            Face::Title,
        );
        let half = (measure(self.title, name, 54.).min(700.) / 2.).round() as i32;
        for side in [-1, 1] {
            let (x, y) = self.g.point(640 + side * (half + 39), 61);
            self.ink.blossom(x, y, 1.48 * s);
            for i in 0..94 {
                let v = 6 - i * i / 490;
                self.ink.cell((x, y), (side * (i + 21), v), s, 0xffc971);
                self.ink.cell((x, y), (side * (i + 21), v + 1), s, 0x855040);
                if i % 13 == 3 {
                    let dy = if i % 2 == 0 { 1 } else { -1 };
                    for u in 1..16 {
                        for j in 0..=u.min(16 - u) / 3 {
                            self.ink.cell(
                                (x, y),
                                (side * (i + u + 21), v + dy * (u / 2 + j) - u / 5),
                                s,
                                if j == 0 { 0xc6823d } else { 0xffda8b },
                            )
                        }
                    }
                }
            }
        }
    }
    fn label(&mut self, t: &str, x: i32, y: i32, w: i32, px: i32, color: u32) {
        self.print(t, Rect(x, y, w, px), color, false, false)
    }
    fn center(&mut self, t: &str, x: i32, y: i32, w: i32, px: i32, color: u32) {
        self.print(t, Rect(x - w / 2, y, w, px), color, true, false)
    }
    fn end(&mut self, t: &str, x: i32, y: i32, w: i32, px: i32, color: u32) {
        let wide = measure(self.body, t, px as f32).ceil() as i32;
        self.label(t, x - wide.min(w), y, w, px, color)
    }
    fn subtitle(&mut self, t: &str) {
        self.print(t, Rect(659, 151, 446, 31), CREAM, true, true)
    }
    fn print(&mut self, t: &str, Rect(x, y, w, px): Rect, color: u32, center: bool, display: bool) {
        let font = if display { self.title } else { self.body };
        let (x, y) = self.g.point(x, y);
        let max = self.g.u(w) as f32;
        let size = px as f32 * self.g.scale;
        let size = size * (max / measure(font, t, size).max(1.)).clamp(0.72, 1.);
        let cap = font.metrics('H', size).height as i32;
        let width = measure(font, t, size);
        let mut pen = if center {
            x as f32 + (max - width.min(max)) / 2.
        } else {
            x as f32
        };
        let ellipsis = font.metrics('…', size).advance_width;
        for ch in t.chars() {
            let shorten = width > max + 0.5
                && pen + font.metrics(ch, size).advance_width + ellipsis > x as f32 + max;
            let (met, mask) = font.rasterize(if shorten { '…' } else { ch }, size);
            let left = pen.round() as i32 + met.xmin;
            let top = y + cap / 2 - met.height as i32 - met.ymin;
            for (i, &a) in mask.iter().enumerate() {
                if a == 0 {
                    continue;
                }
                let u = left + (i % met.width) as i32;
                let v = top + (i / met.width) as i32;
                if display {
                    self.ink.put(u, v + 1, 0x080c1a, a as u32)
                }
                self.ink.put(u, v, color, a as u32)
            }
            if shorten {
                break;
            }
            pen += met.advance_width
        }
    }
    fn paragraph(&mut self, text: &str, rect: Rect, px: i32) {
        let Rect(x, y, w, h) = rect;
        let dy = px + 8;
        let mut words = text.split_whitespace().peekable();
        for j in 0..h / dy {
            let mut line = String::new();
            while let Some(&next) = words.peek() {
                let test = if line.is_empty() {
                    next.into()
                } else {
                    format!("{line} {next}")
                };
                if !line.is_empty() && measure(self.body, &test, px as f32) > w as f32 {
                    break;
                }
                line = test;
                words.next();
            }
            if j + 1 == h / dy && words.peek().is_some() {
                line.push('…')
            }
            self.label(&line, x, y + j * dy, w, px, CREAM)
        }
    }
    fn boxed(&mut self, r: Rect, active: bool) {
        self.flat(r, 6, if active { HONEY } else { 0x94714f });
        self.flat(inset(r, 1), 5, 0x0d1325);
        self.flat(inset(r, 3), 4, if active { 0x314066 } else { 0x141b34 })
    }
    fn button(&mut self, r: Rect, t: &str, id: Target, enabled: bool) {
        let hot = enabled && self.hit(r, id);
        let Rect(x, y, w, h) = self.g.area(r);
        let layout = Layout {
            s: self.g.scale * 1.45,
            center: x + w / 2,
            first: y,
            pitch: h,
            half: w / 2,
            height: h,
            count: 1,
        };
        let y = y + if self.b.held == Some(id) && hot { 2 } else { 0 };
        let primary = enabled && (hot || id == Next);
        self.ink.button(&layout, y, primary);
        if hot && primary {
            self.line(r.0 + 10, r.1 + 4, r.2 - 20, 2, 0xfff9d8)
        }
        if enabled {
            self.ink.type_line(
                self.body,
                t,
                (x + w / 2, y + h / 2),
                23. * self.g.scale,
                self.g.u(r.2 - 48),
                if primary {
                    Face::Selected
                } else {
                    Face::Normal
                },
            )
        } else {
            self.center(t, r.center().0, r.center().1, r.2 - 44, 22, MUTED)
        }
    }
    fn arrow(&mut self, x: i32, y: i32, dir: i32) {
        for i in 0..6 {
            self.line(x - 6 + i, y + dir * (i - 2), 13 - 2 * i, 1, GOLD)
        }
    }
    fn dropdown(&mut self, r: Rect, id: Choice, px: i32, custom: Option<&str>) {
        let (x, y) = r.center();
        let hot = self.hit(r, Drop(id));
        self.boxed(r, hot);
        let label;
        let s = if let Some(s) = custom {
            s
        } else {
            let (options, key) = self.b.choices(self.m, id);
            label = options.into_iter().find(|(i, _)| *i == key).unwrap().1;
            &label
        };
        let y = y + i32::from(self.b.held == Some(Drop(id)));
        self.label(
            s,
            r.0 + 13,
            y,
            r.2 - 40,
            px,
            if hot { 0xffffff } else { CREAM },
        );
        self.arrow(x + r.2 / 2 - 18, y, 1)
    }
    fn row(&mut self, r: Rect, id: Target, selected: bool, enabled: bool) -> u32 {
        let hot = enabled && self.hit(r, id);
        if selected {
            self.flat(r, 6, 0xb06938);
            self.flat(inset(r, 1), 5, 0xffefb8);
            self.plate(
                inset(r, 3),
                4,
                if hot { 0xfff7ce } else { 0xffedb9 },
                if self.b.held == Some(id) {
                    0xd49554
                } else {
                    0xe4ac68
                },
            );
            INK
        } else {
            if hot {
                self.flat(
                    r,
                    6,
                    if self.b.held == Some(id) {
                        0x43567f
                    } else {
                        0x303f63
                    },
                )
            } else {
                self.line(r.0 + 6, r.1 + r.3, r.2 - 12, 1, 0x51536a)
            }
            if enabled {
                CREAM
            } else {
                MUTED
            }
        }
    }
    fn scroll(&mut self, y: i32, h: i32, total: usize, rows: usize, top: usize) {
        let hot = total > rows && self.hit(Rect(567, y, 24, h), Thumb);
        self.flat(Rect(575, y, 7, h), 0, 0x0b1025);
        let len = browser::thumb_height(h, rows, total);
        let t = y + (h - len) * top as i32 / (total.saturating_sub(rows).max(1) as i32);
        self.flat(Rect(574, t, 9, len), 2, 0x996543);
        self.flat(
            Rect(576, t + 1, 5, len - 2),
            1,
            if hot { HONEY } else { 0xdbac6b },
        )
    }
    fn tick(&mut self, x: i32, y: i32, c: u32) {
        for i in 0..17 {
            self.line(x - 8 + i, y + 3 - (i - 5i32).abs(), 2, 3, c)
        }
    }
    fn glass(&mut self, x: i32, y: i32) {
        for i in -8..=8 {
            for j in -8..=8 {
                if (39..=74).contains(&(i * i + j * j)) {
                    self.line(x + i, y + j, 1, 1, GOLD)
                }
            }
        }
        for i in 5..14 {
            self.line(x + i, y + i, 3, 3, GOLD)
        }
    }
    fn star(&mut self, x: i32, y: i32, filled: bool, selected: bool, hot: bool) {
        let c = match (filled, selected, hot) {
            (_, _, true) => 0xffda75,
            (true, true, _) => 0xbd6326,
            (false, true, _) => BROWN,
            (true, _, _) => HONEY,
            _ => 0x8390b0,
        };
        let (x, y) = self.g.point(x, y);
        let r = self.g.u(if hot { 15 } else { 13 });
        for v in -r..=r {
            for u in -r..=r {
                let a = ((u as f32).atan2(-v as f32).abs() + std::f32::consts::PI / 5.)
                    % (std::f32::consts::TAU / 5.)
                    - std::f32::consts::PI / 5.;
                let d = (u as f32).hypot(v as f32) * (a.cos() + 1.38 * a.sin().abs());
                if d <= r as f32 && (filled || d > r as f32 * 0.73) {
                    self.ink.put(x + u, y + v, c, 255)
                }
            }
        }
    }
    fn people(&mut self, x: i32, y: i32, c: u32) {
        for (dx, dy) in [(7, -3), (-3, 1)] {
            self.flat(Rect(x + dx - 4, y + dy - 8, 8, 8), 2, c);
            self.flat(Rect(x + dx - 7, y + dy + 1, 14, 7), 2, c)
        }
    }
    fn flag(&mut self, x: i32, y: i32, i: usize, human: bool) {
        self.line(x, y - 30, 3, 33, 0x34243c);
        self.line(x, y - 30, 2, 32, 0xc09458);
        for j in 0..23 {
            let w = 24 + (j - 11i32).abs() / 2;
            self.line(
                x + 2,
                y - 29 + j,
                w,
                1,
                if human { HONEY } else { 0xffedcd },
            );
            if (2..21).contains(&j) {
                self.line(
                    x + 3,
                    y - 29 + j,
                    w - 4,
                    1,
                    self.m.gfx.palette[129 + 4 * i] & 0xffffff,
                )
            }
        }
        self.diamond(x, y - 30, if human { 5 } else { 3 });
        self.center(&(i + 1).to_string(), x + 14, y - 18, 19, 15, 0xfff7df)
    }
    fn raster(&mut self, r: Rect, w: usize, h: usize, sample: impl Fn(usize, usize) -> u32) {
        let Rect(x, y, dw, dh) = self.g.area(r);
        for j in 0..dh {
            let v = (2 * j + 1) as usize * h / (2 * dh as usize);
            let pos = (y + j) as usize * self.ink.stride + x as usize;
            for (i, p) in self.ink.pixels[pos..pos + dw as usize]
                .iter_mut()
                .enumerate()
            {
                *p = sample((2 * i + 1) * w / (2 * dw as usize), v) | 0xff000000
            }
        }
    }
    fn picture(&mut self, r: Rect, image: &Image, tile: Option<usize>) {
        let (w, h) = if tile.is_some() {
            (image.w / 2, image.h / 2)
        } else {
            (image.w, image.h)
        };
        if w == 0 || h == 0 {
            return;
        }
        let tile = tile.unwrap_or_default();
        let base = (tile / 2) * h * image.w + (tile % 2) * w;
        self.raster(r, w, h, |x, y| {
            let [r, g, b, _] = image.rgba[base + y * image.w + x];
            u32::from_be_bytes([255, r, g, b])
        })
    }
}
fn measure(f: &Font, t: &str, px: f32) -> f32 {
    t.chars().map(|ch| f.metrics(ch, px).advance_width).sum()
}
fn inset(Rect(x, y, w, h): Rect, d: i32) -> Rect {
    Rect(x + d, y + d, w - d * 2, h - d * 2)
}
impl PanelInk<'_> {
    fn draw(&mut self) {
        let b = self.b;
        let view = b.view.unwrap();
        let tr = |s: &str| self.m.ui.art.catalog.utf8(s);
        self.heading(tr(view.title()));
        self.panel(Rect(125, 103, 1030, 509));
        self.line(611, 134, 1, 446, 0x9b7955);
        for y in [134, 357, 580] {
            self.diamond(611, y, 3)
        }
        match view {
            View::Chapters => self.chapters(),
            View::Maps => {
                self.maps();
                self.map_detail(false)
            }
            View::Players => {
                self.players();
                self.map_detail(true)
            }
            View::Saves => self.saves(),
        }
        self.button(Rect(126, 634, 202, 52), tr("common.back"), Back, true);
        if let Some(key) = self.m.message {
            self.center(tr(key), 610, 660, 534, 20, HONEY)
        } else {
            self.rule(640, 662, 95)
        }
        let action = match view {
            View::Maps => "browser.setup",
            View::Chapters => "browser.mission",
            View::Players => "browser.start",
            View::Saves => "startup.load",
        };
        self.button(Rect(895, 634, 258, 52), tr(action), Next, b.allowed(self.m));
        if b.zoom {
            self.hits.clear();
            self.flat(Rect(114, 12, 1052, 695), 15, 0x0b1021);
            self.panel(Rect(151, 21, 978, 678));
            self.terrain(Rect(178, 49, 924, 572), view == View::Players);
            self.hit(Rect(151, 21, 978, 678), Zoom);
            let e = &b.maps.entries[b.maps.selected.unwrap()];
            self.center(
                &format!(
                    "{}  ·  {}  ·  {}",
                    e.name,
                    e.dimensions(),
                    tr("common.back")
                ),
                640,
                657,
                900,
                20,
                CREAM,
            )
        }
        if b.rules {
            self.hits.clear();
            for pixel in self.ink.pixels.iter_mut() {
                *pixel = over(scale(0xff081127, 142), *pixel)
            }
            self.panel(Rect(304, 142, 672, 432));
            self.center(tr("browser.rules"), 640, 194, 440, 28, CREAM);
            self.rule(640, 224, 110);
            for (i, (key, c)) in [
                ("browser.teams", Choice::Teams(None)),
                ("browser.goal", Choice::Goal),
                ("browser.visibility", Choice::Explore),
                ("browser.starts", Choice::Positions),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 249 + 58 * i as i32;
                self.label(tr(key), 350, y + 21, 245, 20, CREAM);
                self.dropdown(Rect(604, y, 322, 42), c, 19, None);
            }
            self.button(Rect(534, 490, 212, 51), tr("common.back"), Rules, true)
        }
        if let Some(p) = &b.popup {
            self.hits.clear();
            let Rect(x, y, w, h) = p.rect;
            let w = p
                .labels
                .iter()
                .map(|(_, s)| measure(self.body, s, 18.) as i32 + 38)
                .max()
                .unwrap_or(w)
                .clamp(w, 452);
            let x = x.min(1140 - w);
            let height = 8 + 38 * p.labels.len().min(9) as i32;
            let y = if y + h + height < 697 {
                y + h + 2
            } else {
                (y - height - 2).max(23)
            };
            self.boxed(Rect(x, y, w, height), true);
            for (j, (i, (_, s))) in p.labels.iter().enumerate().skip(p.top).take(9).enumerate() {
                let r = Rect(x + 4, y + 4 + j as i32 * 38, w - 8, 36);
                let col = self.row(r, Pick(i), p.cursor == i, true);
                self.label(s, x + 14, r.center().1, w - 30, 18, col);
            }
            if p.labels.len() > 9 {
                let h = height - 12;
                let len = browser::thumb_height(h, 9, p.labels.len());
                self.line(
                    x + w - 7,
                    y + 6 + (h - len) * p.top as i32 / (p.labels.len() - 9) as i32,
                    4,
                    len,
                    HONEY,
                )
            }
        }
    }

    fn chapter_name(&self, world: bool, i: usize) -> String {
        if world {
            return self
                .m
                .ui
                .art
                .catalog
                .utf8(&format!("browser.world{}", i + 1))
                .into();
        }
        let name = library::decode(&self.m.ui.art.labels[&(400 + i)]);
        name.split_once(" - ")
            .map_or(name.clone(), |(_, s)| s.into())
    }
    fn chapters(&mut self) {
        let b = self.b;
        let m = self.m;
        let tr = |s: &str| m.ui.art.catalog.utf8(s);
        let done = if b.world {
            m.world_completed
        } else {
            b.roman_completed
        };
        self.dropdown(Rect(159, 134, 422, 51), Choice::Campaign, 22, None);
        self.label(tr("browser.missions"), 163, 211, 167, 18, GOLD);
        let progress = tr("browser.progress")
            .replace("{count}", &done.count_ones().to_string())
            .replace("{total}", &b.total().to_string());
        self.end(&progress, 579, 211, 240, 16, DIM);
        let step = 422 / b.total() as i32;
        for i in 0..b.total() {
            self.flat(
                Rect(160 + i as i32 * step, 232, step - 4, 6),
                2,
                if done & (1 << i) != 0 {
                    HONEY
                } else {
                    0x0d152b
                },
            )
        }
        let current = b.chapter(m) as usize - 1;
        let top = b.chapter_top[b.world as usize];
        for (j, i) in (top..b.total()).take(6).enumerate() {
            let y = 255 + j as i32 * 55;
            let enabled = b.selectable(m) & (1 << i) != 0;
            let on = i == current;
            let col = self.row(Rect(158, y, 408, 52), Row(i), on, enabled);
            self.center(
                NUMERALS[i],
                190,
                y + 25,
                52,
                19,
                if !enabled {
                    MUTED
                } else if on {
                    BROWN
                } else {
                    GOLD
                },
            );
            self.line(218, y + 12, 1, 26, if on { 0xae7a42 } else { 0x56576a });
            self.label(&self.chapter_name(b.world, i), 236, y + 24, 274, 20, col);
            if !enabled {
                self.line(534, y + 15, 10, 10, MUTED);
                self.line(536, y + 17, 6, 6, 0x1b2440);
                self.flat(Rect(531, y + 22, 16, 12), 2, MUTED);
                self.line(538, y + 25, 3, 6, 0x202c42)
            } else if done & (1 << i) != 0 {
                self.tick(539, y + 25, if on { 0x427d49 } else { 0x99de9c })
            } else if on {
                self.ink
                    .jewel(self.g.point(539, y + 25), 5, self.g.scale, true)
            }
        }
        self.scroll(255, 324, b.total(), 6, top);
        self.subtitle(&format!(
            "{}  ·  {}",
            NUMERALS[current],
            self.chapter_name(b.world, current)
        ));
        let r = Rect(646, 189, 472, 264);
        self.frame(r);
        if let Some((_, Some(image))) = &b.artwork {
            self.picture(r, image, None)
        } else if b.world {
            // The very same registration mask used by Gold doubles as
            // a silhouette. Never approximate unlocked areas by boxes.
            self.raster(r, 512, 340, |x, y| {
                let get = |u: i32, v: i32| m.atlas.hit((64 + u, 30 + v), 511);
                let (x, y) = (x as i32, y as i32);
                if let Some(id) = get(x, y) {
                    if get(x - 1, y) != Some(id) || get(x, y - 1) != Some(id) {
                        return 0xfdd284;
                    }
                    if id == m.world {
                        0xebad5b
                    } else if b.selectable(m) & (1 << (id - 1)) != 0 {
                        0x7db797
                    } else {
                        0x4c6176
                    }
                } else {
                    gradient(0x295072, 0x102943, y as f32 / 340.)
                }
            })
        } else if let Some(image) = &b.sheet {
            let tile = match current {
                0 | 6 => 1,
                3 | 7 => 0,
                8 => 3,
                _ => 2,
            };
            self.picture(r, image, Some(tile));
        } else {
            self.center(tr("browser.missing"), 882, 315, 440, 21, DIM)
        }
        if b.world {
            self.hit(r, Atlas);
            for (i, area) in m.atlas.regions.iter().enumerate() {
                let (x, y) = area.selected;
                let x = r.0 + (x - 64) * r.2 / 512;
                let y = r.1 + (y - 30) * r.3 / 340;
                if done & (1 << i) != 0 {
                    self.tick(x, y, 0xb6f8a5)
                } else if i == current {
                    self.diamond(x, y, 8)
                }
            }
        }
        self.rule(882, 479, 100);
        let description = if b.world {
            tr("browser.atlas")
        } else {
            tr(&format!("browser.roman{}", current + 1))
        };
        self.paragraph(description, Rect(647, 510, 471, 81), 19)
    }
    fn maps(&mut self) {
        let b = self.b;
        let l = &b.maps;
        let tr = |s: &str| self.m.ui.art.catalog.utf8(s);
        let f = &l.filters;
        let rect = Rect(159, 134, 366, 41);
        let active = self.hit(rect, Search);
        self.boxed(rect, active);
        self.glass(179, 152);
        let typing = b.focus == Some(Search);
        if !typing && f.query.is_empty() {
            self.label(tr("browser.search"), 205, 154, 285, 18, DIM)
        } else {
            let mut query = f.query.as_str();
            while measure(self.body, query, 18.) > 267. {
                query = &query[query.chars().next().unwrap().len_utf8()..]
            }
            self.label(query, 205, 154, 273, 18, CREAM);
            if typing {
                self.line(
                    207 + measure(self.body, query, 18.) as i32,
                    144,
                    2,
                    20,
                    HONEY,
                )
            }
            if !query.is_empty() {
                let hi = self.hit(Rect(489, 136, 35, 37), Clear);
                self.center("×", 504, 154, 31, 23, if hi { CREAM } else { GOLD })
            }
        }
        let rect = Rect(536, 134, 46, 41);
        let hot = self.hit(rect, Only);
        self.boxed(rect, hot || f.only);
        self.star(559, 155, f.only, false, hot);
        for (x, w, c) in [
            (159, 163, Choice::Landscape),
            (332, 125, Choice::Players),
            (467, 115, Choice::Size),
        ] {
            self.dropdown(Rect(x, 186, w, 38), c, 17, None)
        }
        let sort = self.hit(Rect(158, 232, 164, 31), Sort);
        self.label(
            tr("browser.map_name"),
            164,
            248,
            112,
            16,
            if sort { CREAM } else { GOLD },
        );
        self.arrow(
            172 + measure(self.body, tr("browser.map_name"), 16.).min(112.) as i32,
            249,
            if f.descending { 1 } else { -1 },
        );
        let count = l.visible.len();
        self.end(
            &tr(if count == 1 {
                "browser.map"
            } else {
                "browser.maps"
            })
            .replace("{count}", &count.to_string()),
            579,
            248,
            180,
            16,
            DIM,
        );
        for (j, &i) in l.visible.iter().skip(l.top).take(5).enumerate() {
            let y = 268 + 63 * j as i32;
            let e = &l.entries[i];
            let on = l.selected == Some(i);
            let col = self.row(Rect(158, y, 408, 60), Row(i), on, true);
            let r = Rect(170, y + 10, 64, 40);
            self.frame(r);
            if let Some(p) = l.preview(i) {
                self.raster(r, p.width, p.pixels.len() / p.width, |x, y| {
                    p.pixels[y * p.width + x]
                })
            }
            self.label(&e.name, 251, y + 19, 214, 19, col);
            self.label(
                &format!("{}  ·  {}", tr(BIOMES[e.biome]), e.dimensions()),
                251,
                y + 42,
                212,
                15,
                if on { BROWN } else { DIM },
            );
            self.people(477, y + 29, if on { BROWN } else { GOLD });
            self.label(&e.players.to_string(), 495, y + 29, 21, 17, col);
            let hi = self.hit(Rect(518, y + 4, 46, 51), Star(i));
            self.star(540, y + 28, l.favorites.contains(&e.path), on, hi)
        }
        self.scroll(267, 311, count, 5, l.top)
    }
    fn terrain(&mut self, r: Rect, setup: bool) {
        let b = self.b;
        let l = &b.maps;
        let Some(i) = l.selected else { return };
        let e = &l.entries[i];
        self.frame(r);
        let Some(p) = l.preview(i) else {
            self.center(
                self.m.ui.art.catalog.utf8("browser.bad"),
                r.center().0,
                r.center().1,
                420,
                23,
                MUTED,
            );
            return;
        };
        self.raster(r, p.width, p.pixels.len() / p.width, |x, y| {
            p.pixels[y * p.width + x]
        });
        if !b.starts {
            return;
        }
        let mut roster = b.setup.roster();
        for (j, &(x, y)) in e.starts.iter().enumerate() {
            if j >= e.players as usize && !(setup && b.setup.randomized()) {
                break;
            }
            let x = r.0 + (2 * x + 1) * r.2 / (2 * e.dims.0 as i32);
            let y = r.1 + (2 * y + 1) * r.3 / (2 * e.dims.1 as i32);
            if x >= r.0 + r.2 || y >= r.1 + r.3 {
                continue;
            }
            let (x, y) = (x.min(r.0 + r.2 - 33), y.max(r.1 + 34));
            if setup && b.setup.randomized() {
                self.boxed(Rect(x, y - 25, 24, 26), false);
                self.center("?", x + 12, y - 12, 20, 16, GOLD);
            } else if !setup {
                self.flag(x, y, j, false)
            } else if let Some((slot, _)) = roster.next() {
                self.flag(x, y, slot as usize, j == 0 && b.setup.human.is_some())
            }
        }
    }
    fn map_detail(&mut self, setup: bool) {
        let b = self.b;
        let l = &b.maps;
        let cat = &self.m.ui.art.catalog;
        let tr = |s: &str| cat.utf8(s);
        let Some(i) = l.selected else {
            self.subtitle(tr("browser.none"));
            self.button(Rect(750, 313, 264, 50), tr("browser.reset"), Reset, true);
            return;
        };
        let e = &l.entries[i];
        let desc = l.preview(i).map_or("", |p| p.description.as_str());
        let meta = !e.author.is_empty() || !desc.is_empty();
        self.subtitle(&e.name);
        let r = Rect(646, 190, 472, if meta { 273 } else { 295 });
        self.terrain(r, setup);
        if l.preview(i).is_some() {
            let hi = self.hit(r, Zoom);
            // Keep the zoom affordance off the starts, even on maps
            // with a headquarters right against the north-east coast.
            let (x, y) = [
                (1075, 198),
                (654, 198),
                (1075, r.1 + r.3 - 40),
                (654, r.1 + r.3 - 40),
            ]
            .into_iter()
            .find(|&(x, y)| {
                !b.starts
                    || e.starts.iter().all(|&(u, v)| {
                        let sx = r.0 + (2 * u + 1) * r.2 / (2 * e.dims.0 as i32);
                        let sy = r.1 + (2 * v + 1) * r.3 / (2 * e.dims.1 as i32);
                        sx + 34 < x || sx > x + 36 || sy < y || sy > y + 68
                    })
            })
            .unwrap_or((1075, 198));
            self.boxed(Rect(x, y, 34, 32), hi);
            self.glass(x + 14, y + 14);
            self.line(x + 10, y + 14, 9, 1, GOLD);
            self.line(x + 14, y + 10, 1, 9, GOLD)
        }
        let y = if meta { 490 } else { 520 };
        self.label(tr(BIOMES[e.biome]), 646, y, 145, 19, GOLD);
        self.diamond(798, y, 3);
        self.center(&e.dimensions(), 873, y, 128, 18, CREAM);
        self.diamond(945, y, 3);
        self.people(980, y, GOLD);
        self.label(
            &browser::player_count(cat, e.players as usize),
            1001,
            y,
            117,
            18,
            CREAM,
        );
        if meta {
            let mut author = if e.author.is_empty() {
                String::new()
            } else {
                tr("browser.author").replace("{author}", &e.author)
            };
            if !desc.is_empty() {
                if !author.is_empty() {
                    author.push_str("   ·   ")
                }
                author.extend(desc.chars().take(78))
            }
            self.center(&author, 882, 523, 466, 16, DIM)
        }
        self.separator(646, 544, 472);
        let hi = self.hit(Rect(642, 550, 275, 35), Starts);
        self.boxed(Rect(646, 557, 21, 21), hi);
        if b.starts {
            self.tick(656, 567, HONEY)
        }
        self.label(
            tr("browser.starts"),
            677,
            567,
            239,
            16,
            if hi { CREAM } else { DIM },
        );
        let fav = l.favorites.contains(&e.path);
        let hi = self.hit(Rect(937, 550, 187, 35), DetailStar(i));
        self.end(
            tr(if fav {
                "browser.favourite"
            } else {
                "browser.add"
            }),
            1081,
            567,
            155,
            16,
            if hi { CREAM } else { DIM },
        );
        self.star(1104, 566, fav, false, hi)
    }
}
impl PanelInk<'_> {
    fn players(&mut self) {
        let b = self.b;
        let s = &b.setup;
        let tr = |s: &str| self.m.ui.art.catalog.utf8(s);
        let count = b.maps.entries[b.maps.selected.unwrap()].players;
        self.print(
            tr("browser.players"),
            Rect(160, 153, 206, 26),
            CREAM,
            false,
            true,
        );
        let slots = tr("browser.slots")
            .replace("{count}", &s.players().to_string())
            .replace("{total}", &count.to_string());
        self.end(&slots, 581, 153, 201, 16, DIM);
        self.separator(160, 177, 422);
        for (x, k) in [
            (202, "browser.control"),
            (334, "browser.faction"),
            (462, "browser.team"),
        ] {
            self.label(tr(k), x, 203, 119, 16, GOLD)
        }
        let step = 59.min(282 / i32::from(count));
        for i in 0..count {
            let y = 221 + i32::from(i) * step;
            let slot = if s.human == Some(1) && i < 2 {
                1 - i
            } else {
                i
            };
            self.flag(165, y + 35, slot as usize, s.human == Some(i));
            self.dropdown(Rect(201, y, 123, 37), Choice::Control(i), 16, None);
            if s.active & (1 << i) == 0 {
                self.label(tr("browser.closed"), 347, y + 19, 200, 16, MUTED);
                continue;
            }
            let leader = s.leaders[i as usize];
            let nation = tr(NATIONS[b.nations[leader as usize] as usize]);
            self.dropdown(Rect(334, y, 119, 37), Choice::Leader(i), 16, Some(nation));
            let team = match s.alliances {
                1 if s.human != Some(i) => tr("browser.computer"),
                2 => nation,
                _ => tr("browser.solo"),
            };
            self.dropdown(
                Rect(463, y, 118, 37),
                Choice::Teams(Some(i)),
                16,
                Some(team),
            )
        }
        self.separator(160, 505, 422);
        self.label(tr("browser.supplies"), 160, 549, 194, 17, CREAM);
        self.dropdown(Rect(349, 528, 108, 42), Choice::Stock, 17, None);
        let r = Rect(466, 528, 115, 42);
        let hi = self.hit(r, Rules);
        self.boxed(r, hi);
        self.center(tr("browser.rules"), 523, 549, 103, 16, GOLD);
    }
    fn save_image(&mut self, r: Rect, s: &CozySave) {
        self.frame(r);
        if let Some(rgb) = s.image.as_ref().filter(|v| v.len() == 640 * 360) {
            self.raster(r, 640, 360, |x, y| rgb[y * 640 + x])
        } else {
            self.plate(r, 0, 0x324469, 0x141d39);
            let (x, y) = r.center();
            if r.2 > 100 {
                self.rule(x, y - 20, 94);
                self.center(
                    self.m.ui.art.catalog.utf8("browser.missing"),
                    x,
                    y + 27,
                    396,
                    21,
                    DIM,
                )
            } else {
                self.rule(x, y, 31)
            }
        }
    }
    fn save_name(&self, s: &CozySave) -> String {
        let tr = |s: &str| self.m.ui.art.catalog.utf8(s);
        if s.map.is_none() {
            return format!("{}  ·  {}", tr("browser.damaged"), s.slot + 1);
        }
        let title = library::decode(&s.title);
        if s.slot == crate::render::AUTO_SLOT {
            format!("{}  ·  {title}", tr("browser.auto"))
        } else {
            format!("{title}  ·  #{}", s.serial)
        }
    }
    fn saves(&mut self) {
        let b = self.b;
        let l = &b.saves;
        let tr = |s: &str| self.m.ui.art.catalog.utf8(s);
        self.dropdown(Rect(159, 134, 212, 44), Choice::Category, 18, None);
        self.dropdown(Rect(383, 134, 198, 44), Choice::Order, 18, None);
        for (j, &i) in l.visible.iter().skip(l.top).take(5).enumerate() {
            let y = 196 + 78 * j as i32;
            let s = &l.data[i];
            let on = l.selected == Some(i);
            let col = self.row(Rect(158, y, 408, 74), Row(i), on, true);
            self.save_image(Rect(172, y + 11, 87, 49), s);
            self.label(&self.save_name(s), 276, y + 22, 273, 20, col);
            if let Some(t) = s.modified {
                self.label(
                    &timestamp(t),
                    276,
                    y + 48,
                    273,
                    16,
                    if on { BROWN } else { DIM },
                )
            }
        }
        self.scroll(196, 384, l.visible.len(), 5, l.top);
        let Some(i) = l.selected else {
            self.subtitle(tr("browser.empty"));
            return;
        };
        let s = &l.data[i];
        self.subtitle(&self.save_name(s));
        self.save_image(Rect(646, 189, 472, 264), s);
        if s.map.is_none() {
            return;
        }
        let detail = match s.mission {
            Some((world, n)) if n > 0 && n <= if world { 9 } else { 10 } => {
                let i = n as usize - 1;
                format!(
                    "{} {}  ·  {}",
                    tr(if world {
                        "startup.world"
                    } else {
                        "startup.roman"
                    }),
                    NUMERALS[i],
                    self.chapter_name(world, i)
                )
            }
            _ => format!("{}  ·  {}", tr("startup.free"), library::decode(&s.title)),
        };
        self.center(&detail, 882, 490, 465, 22, CREAM);
        self.separator(647, 519, 470);
        if let Some(n) = s.cast.and_then(|id| b.nations.get(id as usize)) {
            self.label(tr("browser.faction"), 647, 550, 86, 16, DIM);
            self.label(tr(NATIONS[*n as usize]), 738, 550, 152, 18, GOLD);
        }
        self.label(tr("browser.duration"), 902, 550, 95, 16, DIM);
        let minutes = s.tick / 480;
        let time = tr("browser.elapsed")
            .replace("{hours}", &(minutes / 60).to_string())
            .replace("{minutes}", &format!("{:02}", minutes % 60));
        self.end(&time, 1117, 550, 122, 18, GOLD)
    }
}

// Civil date in UTC. Keep display ordering independent of locale and DST.
fn timestamp(time: SystemTime) -> String {
    let secs = time
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let mut days = secs / 86400;
    let mut year = 1970 + days / 146097 * 400;
    days %= 146097;
    let leap = |year: u64| {
        year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
    };
    loop {
        let n = 365 + u64::from(leap(year));
        if days < n {
            break;
        }
        days -= n;
        year += 1;
    }
    let mut month = 1;
    for n in [
        31,
        28 + u64::from(leap(year)),
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ] {
        if days < n {
            break;
        }
        days -= n;
        month += 1;
    }
    format!(
        "{year}-{month:02}-{:02}   ·   {:02}:{:02} UTC",
        days + 1,
        secs / 3600 % 24,
        secs / 60 % 60
    )
}
