//! Sakura uses the same rectangles, stack and capture as the indexed desk.
//! Cache only resampled sources and type. Live panels are never snapshots.
use super::*;
use crate::assets::visual::{hud::Role, over, scale, Image, Level};
use crate::logistics::{Policy, StockItem};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

pub(super) const IVORY: u32 = 0xffffedbf;
const GOLD: u32 = 0xffffcd64;
pub(super) const INK: u32 = 0xff351603;

#[cfg(test)]
mod baseline;
mod reading;

type Cache<K> = RefCell<BTreeMap<K, Rc<Level>>>;
#[derive(Default)]
pub(in crate::render::interface) struct Skin {
    images: Cache<(Role, i32, i32)>,
    labels: Cache<(String, i32, i32, i32, u32)>,
    reading: RefCell<reading::Lines>,
    map_labels: RefCell<reading::Lines>,
    details: RefCell<Vec<Detail>>,
    cells: Cache<(Role, usize, usize, bool)>,
}

struct Detail {
    role: Role,
    image: Rc<Level>,
    at: Point,
    overlays: Vec<(Rect, Overlay)>,
    dim: bool,
}

#[derive(Clone, Copy)]
enum Overlay {
    Cover,
    Tint([u8; 4]),
}

impl Skin {
    // Apply later draws only where they intersect a queued picture.
    // A front window's disabled button can overlap part of a lower icon.
    fn overlay(&self, r: Rect, effect: Overlay) {
        self.details.borrow_mut().retain_mut(|d| {
            let (x, y) = d.at;
            let right = x + d.image.w as i32;
            let bottom = y + (d.image.pixels.len() / d.image.w) as i32;
            // An opaque shell hides the whole picture, including prior
            // tints. Drop it before finish allocates a scratch bitmap.
            if matches!(effect, Overlay::Cover)
                && x >= r.0
                && y >= r.1
                && right <= r.0 + r.2
                && bottom <= r.1 + r.3
            {
                return false;
            }
            if x < r.0 + r.2 && y < r.1 + r.3 && right > r.0 && bottom > r.1 {
                d.overlays.push((r, effect));
            }
            true
        });
    }

    pub(super) fn tint(&self, area: Rect, tint: [u8; 4]) {
        self.overlay(area, Overlay::Tint(tint));
    }

    pub(super) fn dim(&self) {
        for d in self.details.borrow_mut().iter_mut() {
            d.dim = true;
        }
    }

    pub(super) fn finish(&self, dst: &mut Surface) {
        for d in self.details.borrow_mut().drain(..) {
            if d.overlays.is_empty() && !d.dim {
                sakura::draw(dst, d.role, &d.image, d.at);
                continue;
            }
            let w = d.image.w;
            let mut pixels = d.image.pixels.clone();
            for (i, c) in pixels.iter_mut().enumerate() {
                let p = (d.at.0 + (i % w) as i32, d.at.1 + (i / w) as i32);
                for &(r, effect) in &d.overlays {
                    if r.contains(p) {
                        match effect {
                            Overlay::Cover => {
                                *c = 0;
                                break;
                            }
                            Overlay::Tint(tint) => *c = crate::assets::visual::shade(*c, tint),
                        }
                    }
                }
                if d.dim {
                    *c = crate::assets::visual::shade(*c, dst.shadow);
                }
            }
            sakura::draw(
                dst,
                d.role,
                &Level {
                    w,
                    pixels,
                    mask: vec![],
                    anchor: [0; 2],
                },
                d.at,
            );
        }
    }
}

pub(super) fn stock_index(item: StockItem) -> usize {
    match item {
        StockItem::Ware(m) => m as usize,
        StockItem::Worker(j) => 32 + j as usize,
    }
}

// Filter each slice independently so neither a long row nor a short fold
// stretches the mitred corners. The middle retains the woven lacquer.
fn slices(src: &Image, w: usize, h: usize, shell: bool) -> Level {
    let (inset, cut, edge) = if shell { (3, 30, 7) } else { (4, 35, 5) };
    let axes = |length: usize, out: usize| {
        let edge = edge.min(out / 2);
        [
            (inset, cut, 0, edge),
            (
                inset + cut,
                length - 2 * (cut + inset),
                edge,
                out - 2 * edge,
            ),
            (length - inset - cut, cut, out - edge, edge),
        ]
    };
    let mut pixels = vec![0; w * h];
    for (x, sw, dx, dw) in axes(src.w, w) {
        for (y, sh, dy, dh) in axes(src.h, h) {
            if dw == 0 || dh == 0 {
                continue;
            }
            let l = src.level([x, y, sw, sh], [dw, dh], [0; 2], None);
            for (row, line) in l.pixels.chunks_exact(dw).enumerate() {
                let start = (dy + row) * w + dx;
                pixels[start..start + dw].copy_from_slice(line);
            }
        }
    }
    Level {
        w,
        pixels,
        mask: vec![],
        anchor: [0; 2],
    }
}

// Center the capital band as before, allowing for the rasterizer's
// rounded lower bearing. Reserve a descender for every caption, including
// short tip strips where a centered capital would leave too little room.
fn line_baseline(font: &fontdue::Font, px: f32, height: i32) -> i32 {
    let cap = font.metrics('H', px);
    let center = height / 2 + cap.height.div_ceil(2) as i32 + cap.ymin;
    // The capital tail can extend one pixel farther than the lowercase one.
    let tail = font.metrics('g', px).ymin.min(font.metrics('Q', px).ymin);
    center.min(height + tail)
}

fn raster_text(
    font: &fontdue::Font,
    text: &str,
    width: i32,
    px: i32,
    color: u32,
    padding: i32,
    line_height: Option<i32>,
) -> Level {
    let measure = |px| {
        text.chars()
            .map(|ch| font.metrics(ch, px).advance_width)
            .sum::<f32>()
    };
    // Width fitting must not change the baseline of a long label.
    let nominal = px as f32;
    let px = nominal * ((width - padding).max(1) as f32 / measure(nominal).max(1.)).min(1.);
    let mut pen = 0_f32;
    let mut top = 0;
    let mut bottom = 0;
    let mut glyphs = Vec::new();
    for ch in text.chars() {
        let (m, alpha) = font.rasterize(ch, px);
        let y = -m.ymin - m.height as i32;
        top = top.min(y);
        bottom = bottom.max(-m.ymin);
        glyphs.push((pen.round() as i32 + m.xmin, y, m.width, alpha));
        pen += m.advance_width;
    }
    // If the glyphs are too tall, return their full height so the
    // existing size-fitting loop can retry. Never crop an accent or tail.
    if let Some(h) = line_height.filter(|&h| h >= bottom - top) {
        let baseline = line_baseline(font, nominal, h).clamp(-top, h - bottom);
        top = -baseline;
        bottom = h - baseline;
    }
    let w = (pen.ceil() as usize + 2).min(width as usize);
    let mut pixels = vec![0; w * (bottom - top).max(1) as usize];
    for (x, y, stride, alpha) in glyphs {
        for (i, a) in alpha.into_iter().enumerate() {
            let col = x + 1 + (i % stride) as i32;
            if (0..w as i32).contains(&col) {
                let dst = &mut pixels[((y - top) as usize + i / stride) * w + col as usize];
                *dst = over(scale(color, u32::from(a)), *dst);
            }
        }
    }
    Level {
        w,
        pixels,
        mask: vec![],
        anchor: [0; 2],
    }
}

impl<'a> Desk<'a> {
    pub(super) fn skin(&self) -> Option<&'a Skin> {
        self.ui.sakura.as_ref()?.windows.as_ref()
    }

    fn image(&self, role: Role, w: i32, h: i32) -> Rc<Level> {
        let mut images = self.skin().unwrap().images.borrow_mut();
        images
            .entry((role, w, h))
            .or_insert_with(|| {
                let src = self.ui.art.theme.hud.as_ref().unwrap().image(role);
                let (w, h) = (w as usize, h as usize);
                Rc::new(match role {
                    Role::Shell | Role::Face | Role::Amber => {
                        slices(src, w, h, role == Role::Shell)
                    }
                    _ => src.level([0, 0, src.w, src.h], [w, h], [0; 2], None),
                })
            })
            .clone()
    }

    pub(super) fn detail(&mut self, role: Role, image: Rc<Level>, area: Rect) {
        let (x, y) = area.center();
        let at = (
            x - image.w as i32 / 2,
            y - (image.pixels.len() / image.w) as i32 / 2,
        );
        if self.ui.size == self.ui.layout.world {
            sakura::draw(self.dst, role, &image, at);
        } else {
            self.skin().unwrap().details.borrow_mut().push(Detail {
                role,
                image,
                at,
                overlays: vec![],
                dim: false,
            });
        }
    }

    // The installed order determines the worker key. Atlas cell 31 is empty.
    pub(super) fn stock_icon(&mut self, item: StockItem, pos: Point) {
        if self.stock_art() {
            self.stock_cell(stock_index(item), pos, false);
        } else {
            self.installed_stock(item, pos);
        }
    }

    pub(super) fn installed_stock(&mut self, item: StockItem, pos: Point) {
        let art = &self.ui.art;
        let slot = match item {
            StockItem::Ware(m) => art.wares[m as usize],
            StockItem::Worker(j) => art.jobs.iter().find(|&&(k, _)| k == j as usize).unwrap().1,
        };
        self.slot(slot, pos);
    }

    pub(super) fn stock_size(&self) -> usize {
        (24 * self.ui.layout.world.h / self.ui.size.h) as usize
    }

    pub(super) fn stock_art(&self) -> bool {
        self.skin().is_some()
            && self
                .ui
                .art
                .theme
                .hud
                .as_ref()
                .is_some_and(|h| h.stock(self.stock_size()).is_some())
    }

    pub(super) fn stock_badge(&mut self, policy: Policy, pos: Point) -> bool {
        if !self.stock_art() {
            return false;
        }
        let cell = match policy {
            Policy::Stop => 62,
            Policy::Export => 63,
        };
        self.stock_cell(cell, pos, false);
        true
    }

    pub(super) fn stock_cell(&mut self, cell: usize, pos: Point, dim: bool) {
        let size = self.stock_size();
        let hud = self.ui.art.theme.hud.as_ref().unwrap();
        let role = hud.stock(size).unwrap();
        let (side, out) = if cell >= 62 {
            (12, size / 2)
        } else {
            (24, size)
        };
        let image = self.atlas_cell(role, cell, side, out, dim);
        let mut r = self
            .ui
            .layout
            .physical(Rect(pos.0 - 12, pos.1 - 12, 24, 24));
        if cell >= 62 {
            let half = (size / 2) as i32;
            r = r.offset(
                r.2 - half,
                if cell == 62 { 0 } else { r.3 - half },
                half,
                half,
            );
        }
        self.detail(role, image, r);
    }

    // The atlases have fixed crops per cell. Filter each padded cell on
    // its own so a neighbour cannot bleed into a small step button.
    pub(super) fn atlas_cell(
        &self,
        role: Role,
        cell: usize,
        side: usize,
        out: usize,
        dim: bool,
    ) -> Rc<Level> {
        let mut cache = self.skin().unwrap().cells.borrow_mut();
        let image = cache
            .entry((role, cell, out, false))
            .or_insert_with(|| {
                if let Role::Activity(key, density) = role {
                    let src = &self.ui.construction().unwrap().controls[density - 1];
                    return Rc::new(key.cell(src, out));
                }
                let src = self.ui.art.theme.hud.as_ref().unwrap().image(role);
                let step = src.w / 8;
                let edge = side * step / 24;
                let margin = (step - edge) / 2;
                let rect = [
                    cell % 8 * step + margin,
                    cell / 8 * step + margin,
                    edge,
                    edge,
                ];
                Rc::new(src.level(rect, [out; 2], [0; 2], None))
            })
            .clone();
        if !dim {
            return image;
        }
        cache
            .entry((role, cell, out, true))
            .or_insert_with(|| {
                Rc::new(Level {
                    w: image.w,
                    pixels: image.pixels.iter().map(|&c| scale(c, 72)).collect(),
                    mask: vec![],
                    anchor: [0; 2],
                })
            })
            .clone()
    }

    pub(super) fn illustration(&mut self, role: Role, r: Rect) {
        let area = self.ui.layout.physical(r);
        let src = self.ui.art.theme.hud.as_ref().unwrap().image(role);
        let (sw, sh) = (src.w as i32, src.h as i32);
        let (w, h) = (
            area.2.min(area.3 * sw / sh).max(1),
            area.3.min(area.2 * sh / sw).max(1),
        );
        self.detail(role, self.image(role, w, h), area);
    }

    pub(super) fn lettering(&mut self, text: &[u8], r: Rect, px: i32, color: u32) {
        let area = self.ui.layout.physical(r);
        let label = crate::assets::locale::decode(text);
        if label.is_empty() || area.2 < 2 {
            return;
        }
        let size = (px * self.ui.layout.world.h + self.ui.size.h / 2) / self.ui.size.h;
        let mut labels = self.skin().unwrap().labels.borrow_mut();
        // User-entered names and message numbers are not a finite catalogue.
        if labels.len() >= 192 {
            labels.clear();
        }
        let image = labels
            .entry((label, area.2, area.3, size, color))
            .or_insert_with_key(|(text, width, height, px, color)| {
                let font = &self.ui.art.theme.hud.as_ref().unwrap().font;
                Rc::new(raster_text(
                    font,
                    text,
                    *width,
                    *px,
                    *color,
                    0,
                    Some(*height),
                ))
            })
            .clone();
        drop(labels);
        self.detail(Role::Text, image, area);
    }

    pub(super) fn fill(&mut self, Rect(x, y, w, h): Rect, color: u32) {
        for row in y.max(0)..(y + h).min(self.dst.size.h) {
            let start = row as usize * self.dst.stride();
            let left = x.clamp(0, self.dst.size.w) as usize;
            let right = (x + w).clamp(left as i32, self.dst.size.w) as usize;
            let line = &mut self.dst.ink[start + left..start + right];
            if color >> 24 == 255 {
                line.fill(color);
            } else {
                let src = scale(color | 0xff000000, color >> 24);
                for c in line {
                    *c = over(src, *c);
                }
            }
        }
    }

    pub(super) fn outline(&mut self, Rect(x, y, w, h): Rect, color: u32) {
        for edge in [
            Rect(x + 1, y, w - 2, 1),
            Rect(x + 1, y + h - 1, w - 2, 1),
            Rect(x, y + 1, 1, h - 2),
            Rect(x + w - 1, y + 1, 1, h - 2),
        ] {
            self.fill(edge, color);
        }
    }

    pub(super) fn shell(&mut self, r: Rect) {
        self.skin()
            .unwrap()
            .overlay(self.ui.layout.physical(r), Overlay::Cover);
        self.black(r);
        let image = self.image(Role::Shell, r.2, r.3);
        sakura::draw(self.dst, Role::Shell, &image, (r.0, r.1));
    }

    pub(super) fn title(&mut self, text: &[u8], r: Rect, state: P) {
        if self.skin().is_none() {
            self.tile(state, r);
            self.label(text, r, false);
            return;
        }
        let strip = r.offset(-18, 3, r.2 + 36, 16);
        let (bg, line, fg) = match state {
            P::InactiveTitle => (0x98162139, 0xff796249, 0xffb7bfcd),
            P::SelectedTitle => (0xca633517, GOLD, IVORY),
            _ => (0x80324a78, 0xffbc8438, IVORY),
        };
        self.fill(strip, bg);
        self.fill(strip.offset(-13, 16, strip.2 + 26, 1), line);
        for x in [-15, r.2 + 3] {
            self.illustration(Role::Blossom, r.offset(x, 4, 12, 12));
        }
        // Leave a pixel above the title rule for the lowest descender.
        self.lettering(text, r.offset(0, 1, r.2, 17), 15, fg);
    }

    pub(super) fn face(&mut self, r: Rect, down: bool, hover: bool) {
        let role = if down { Role::Amber } else { Role::Face };
        let image = self.image(role, r.2, r.3);
        sakura::draw(self.dst, role, &image, (r.0, r.1));
        if hover {
            self.fill(r.offset(2, 2, r.2 - 4, r.3 - 4), 0x38ffda82);
            self.outline(r.offset(1, 1, r.2 - 2, r.3 - 2), 0xffffed92);
        }
    }

    pub(super) fn corner(&mut self, r: Rect, role: P) {
        let held = matches!(role, P::ClosePressed | P::RollPressed);
        let hover = matches!(role, P::CloseHover | P::RollHover);
        self.face(r, held, hover);
        let c = if held { INK } else { GOLD };
        let shift = i32::from(held);
        if matches!(role, P::Roll | P::RollHover | P::RollPressed) {
            self.fill(r.offset(4, 7 + shift, 8, 2), c);
        } else {
            for i in 0..7 {
                for x in [4 + i, 10 - i] {
                    self.fill(r.offset(x, 4 + i + shift, 2, 1), c);
                }
            }
        }
    }

    // Center the small directional controls inside the bevel. Draw an
    // end stop for First/Last and a second chevron for Previous/Next.
    fn pager(&mut self, r: Rect, index: u8, down: bool) {
        let (x, y) = r.center();
        let dir = if index < 2 { -1 } else { 1 };
        let c = if down { INK } else { GOLD };
        let y = y + i32::from(down);
        let end = matches!(index, 0 | 3);
        for i in 0..7 {
            let w = 7 - i;
            for dy in [-i, i] {
                let left = if dir == 1 { x - 5 } else { x + 6 - w };
                self.fill(Rect(left, y + dy, w, 1), c);
                if !end {
                    self.fill(Rect(left + dir * 6, y + dy, w, 1), c);
                }
            }
        }
        if end {
            self.fill(Rect(x + dir * 5 - 1, y - 6, 2, 13), c);
        }
    }

    pub(super) fn picture_button(&mut self, part: Part, r: Rect, down: bool, hover: bool) -> bool {
        use super::super::mail::PostAction as Post;
        use Role::*;
        let page = match part {
            Part::PostButton(Post::First) => Some(0),
            Part::PostButton(Post::Previous) => Some(1),
            Part::PostButton(Post::Next) => Some(2),
            Part::PostButton(Post::Last) => Some(3),
            Part::Ship(i @ 0..=3) => Some(i),
            _ => None,
        };
        if let Some(i) = page {
            self.face(r, down, hover);
            self.pager(r, i, down);
            return true;
        }
        let role = match part {
            Part::Menu(i) => [
                Goods,
                Transport,
                Tools,
                General,
                Production,
                Buildings,
                Inventory,
                Productivity,
                Military,
                Fleet,
                Options,
            ][i],
            Part::PostButton(Post::Filter(i)) => [Letter, Soldier, Worker, Scales, Crown][i],
            Part::PostButton(Post::Mission) => Mission,
            Part::PostButton(Post::Go) | Part::Ship(4) => Go,
            Part::PostButton(Post::Delete) => Bin,
            Part::Ship(13) => Anchor,
            _ => return false,
        };
        let selected =
            matches!(part,Part::PostButton(Post::Filter(i)) if self.ui.desktop.post.topic()==i);
        self.face(r, down || selected, hover);
        let y = i32::from(down);
        if role == Options {
            self.illustration(role, r.offset(8, 3 + y, 38, 26));
            self.lettering(
                &self.ui.art.labels[&205],
                r.offset(45, y, r.2 - 51, r.3),
                15,
                if down { INK } else { IVORY },
            );
        } else {
            let pad = if r.3 <= 24 { 3 } else { 4 };
            self.illustration(role, r.offset(pad, pad + y, r.2 - 2 * pad, r.3 - 2 * pad));
        }
        true
    }

    pub(super) fn letter_paper(&mut self, r: Rect) {
        let l = self.image(Role::Parchment, r.2, r.3);
        sakura::draw(self.dst, Role::Parchment, &l, (r.0, r.1));
    }

    // Keep the installed live chart, name and ship positions. Use plain
    // paper from the same sheet behind them instead of the letter branch.
    pub(super) fn paper(&mut self, r: Rect) {
        if self.skin().is_some() {
            self.letter_paper(r);
            let stride = self.dst.stride();
            for y in 21..71 {
                let at = ((r.1 + y) as usize) * stride + r.0 as usize;
                self.dst.ink.copy_within(at + 86..at + 142, at + 16);
            }
        } else {
            self.sprite(&self.ui.art.sprites["iobob_00"], r.center());
        }
    }
}

#[test]
fn queued_icons_clip_tints_and_preserve_their_order() {
    use crate::assets::visual::shade;
    let skin = Skin::default();
    let mut dst = Surface::world(
        Resolution { w: 6, h: 2 },
        Some(crate::assets::visual::shadow()),
    );
    let ink = 0xffc08040;
    let icon = Rc::new(Level {
        w: 5,
        pixels: vec![ink; 5],
        mask: vec![],
        anchor: [0; 2],
    });
    let row = |y| Detail {
        role: Role::Window2,
        image: icon.clone(),
        at: (1, y),
        overlays: vec![],
        dim: false,
    };
    // Covering the entire picture discards even its queued effects.
    let muted = [3, 14, 39, 116];
    skin.details.borrow_mut().push(row(0));
    skin.tint(Rect(1, 0, 2, 1), muted);
    skin.overlay(Rect(1, 0, 5, 1), Overlay::Cover);
    assert!(skin.details.borrow().is_empty());
    // A window covers the left half of a lower icon. Its disabled
    // control must leave the visible part of that icon untouched.
    skin.details.borrow_mut().push(row(0));
    skin.overlay(Rect(0, 0, 4, 2), Overlay::Cover);
    skin.tint(Rect(1, 0, 2, 1), muted);
    // Hover followed by shading on a subset of a trade row.
    skin.details.borrow_mut().push(row(1));
    let hover = [255, 202, 103, 69];
    skin.tint(Rect(1, 1, 3, 1), hover);
    skin.tint(Rect(3, 1, 2, 1), muted);
    skin.finish(&mut dst);
    let lit = shade(ink, hover);
    assert_eq!(dst.ink[..6], [0, 0, 0, 0, ink, ink]);
    assert_eq!(
        dst.ink[6..],
        [0, lit, lit, shade(lit, muted), shade(ink, muted), ink]
    );
    assert_eq!(icon.pixels, [ink; 5]);
}
