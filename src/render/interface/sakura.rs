//! Native-pixel artwork around the existing logical desktop controls. Filter
//! once per layout, so a large UI never magnifies a 480-line intermediate.
use super::{layout::Layout, panel, Interface, InterfaceArt, Point, Replay, Surface, View};
use crate::assets::visual::{
    hud::{
        Art,
        Role::{self, *},
    },
    scale, Level,
};
use crate::assets::{theme::Ornament, visual::construction::Control};
use std::rc::Rc;

struct Piece {
    role: Role,
    at: Point,
    image: Rc<Level>,
}

pub(super) fn draw(dst: &mut Surface, role: Role, image: &Level, at: Point) {
    draw_inset(dst, role, image, at, 0);
}

pub(super) fn draw_inset(dst: &mut Surface, role: Role, image: &Level, at: Point, inset: i32) {
    let id = dst.trace.as_ref().map_or(0, |t| t.hud_source(role));
    super::super::blit_level(dst, image, at, None, id, 255, inset);
}

fn height(l: &Level) -> i32 {
    (l.pixels.len() / l.w) as i32
}

fn mirror(l: &mut Level) {
    for row in l.pixels.chunks_exact_mut(l.w) {
        row.reverse();
    }
}

fn filtered(art: &Art, role: Role, cell: [usize; 4], size: [usize; 2]) -> Level {
    let mut l = art.image(role).level(cell, size, [0, 0], None);
    // Ignore the very faint extraction noise outside the silhouettes.
    // Drawing and picking use exactly the same remaining samples.
    for pixel in &mut l.pixels {
        if *pixel >> 24 < 24 {
            *pixel = 0;
        }
    }
    l
}

pub(super) fn glove(art: &Art, height: i32, reference: i32) -> Level {
    let unit = |n| ((n * height + reference / 2) / reference) as usize;
    // Follow the pointing diagonal to the first solid pixel *after*
    // filtering. A rounded source hotspot can land in air at 75%.
    let mut glove = filtered(art, Pointer, [5, 5, 169, 183], [unit(29), unit(31)]);
    let tip = (0..glove.w)
        .find(|i| glove.pixels[i * (glove.w + 1)] >> 24 > 128)
        .unwrap_or(0);
    glove.anchor = [tip as i32; 2];
    glove
}

struct Design<'a> {
    art: &'a Art,
    layout: &'a Layout,
}

impl Design<'_> {
    fn unit(&self, n: i32) -> i32 {
        (n * self.layout.world.h + self.layout.reference.h / 2) / self.layout.reference.h
    }

    fn crop(&self, role: Role, cell: [usize; 4], w: i32, h: i32) -> Level {
        let size = [self.unit(w) as usize, self.unit(h) as usize];
        filtered(self.art, role, cell, size)
    }

    fn frame(&self) -> Vec<Piece> {
        let (w, h) = (self.layout.world.w, self.layout.world.h);
        let u = |n| self.unit(n);
        let mut pieces = Vec::new();
        let mut put = |role, image, x, y| {
            pieces.push(Piece {
                role,
                image,
                at: (x, y),
            })
        };

        // One periodic flower-to-flower interval, without the black end
        // caps. Bury both cut ends underneath the straight corner arms.
        let rail = Rc::new(self.crop(Rail, [88, 6, 140, 47], 33, 11));
        let vertical = |tile: &Level| {
            Rc::new(Level {
                pixels: (0..tile.w)
                    .flat_map(|x| tile.pixels[x..].iter().step_by(tile.w).copied())
                    .collect(),
                w: height(tile) as usize,
                anchor: [0; 2],
                mask: Vec::new(),
            })
        };
        let pitch = rail.w as i32;
        let flower = Rc::new(self.crop(Blossom, [6, 5, 124, 117], 11, 10));
        let plain = Rc::new(self.crop(Rail, [87, 6, 20, 47], 33, 11));
        let side = vertical(&rail);
        let plain_side = vertical(&plain);
        // Lay the rails outwards from the crest, reserving clear lacquer
        // behind its gold scrolls. A blossom sits over every third rosette.
        let mut reflected = self.crop(Rail, [88, 6, 140, 47], 33, 11);
        mirror(&mut reflected);
        let reflected = Rc::new(reflected);
        let rosette = pitch * 104 / 140;
        for (i, dx) in (0..w / 2 - u(48)).step_by(pitch as usize).enumerate() {
            for (x, tile, center) in [
                (w / 2 + dx, &rail, w / 2 + dx + rosette),
                (w / 2 - dx - pitch, &reflected, w / 2 - dx - rosette),
            ] {
                // A corner can land mid-tile at any resolution. Only run
                // plain edging beneath it, so no gold motif is bisected.
                let margin = w / 2 - dx - pitch;
                let top = if i < 2 || margin < u(88) {
                    &plain
                } else {
                    tile
                };
                let bottom = if margin < u(63) { &plain } else { tile };
                put(Rail, top.clone(), x, 0);
                put(Rail, bottom.clone(), x, h - u(11));
                if i % 3 == 2 && dx + rosette < w / 2 - u(97) {
                    put(Blossom, flower.clone(), center - u(5), 0);
                    if dx + rosette > u(146) {
                        put(Blossom, flower.clone(), center - u(5), h - u(11));
                    }
                }
            }
        }
        for (i, y) in (u(40)..h - u(40)).step_by(pitch as usize).enumerate() {
            for x in [0, w - u(11)] {
                let tile = if y < u(72) || y + pitch > h - u(49) {
                    &plain_side
                } else {
                    &side
                };
                put(Rail, tile.clone(), x, y);
                if i % 3 == 1 && y + rosette < h - u(58) {
                    put(Blossom, flower.clone(), x, y + rosette - u(5));
                }
            }
        }
        for right in [false, true] {
            let mut top = self.crop(Top, [6, 7, 311, 255], 88, 72);
            let mut base = self.crop(Bottom, [5, 17, 230, 180], 63, 49);
            if right {
                mirror(&mut top);
                mirror(&mut base);
            }
            put(Top, Rc::new(top), if right { w - u(88) } else { 0 }, 0);
            put(
                Bottom,
                Rc::new(base),
                if right { w - u(63) } else { 0 },
                h - u(49),
            );
        }
        let crest = self.crop(Crest, [5, 5, 393, 68], 111, 19);
        put(Crest, Rc::new(crest), (w - u(111)) / 2, 0);
        put(
            Clock,
            Rc::new(self.crop(Clock, [6, 6, 296, 136], 62, 28)),
            w - u(142),
            u(16),
        );

        // Shorten only the blank middle strip. The cats and scrollwork
        // retain their aspect ratio on both sides of the 4 x 37 grid.
        for (src, x) in [(6, w / 2 - u(142)), (740, w / 2)] {
            put(
                Toolbar,
                Rc::new(self.crop(Toolbar, [src, 5, 610, 206], 142, 50)),
                x,
                h - u(48),
            );
        }
        pieces
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Normal,
    Hover,
    Pressed,
    Active,
    ActiveHover,
    Disabled,
}

fn variant(l: &Level, state: State) -> Level {
    let pixels = l
        .pixels
        .iter()
        .map(|&c| {
            let [a, r, g, b] = c.to_be_bytes();
            let a = u32::from(a);
            let tint = |color, amount| scale(c, 255 - amount) + scale(scale(color, a), amount);
            match state {
                State::Normal => c,
                State::Hover => tint(0xfffff1c5, 64),
                State::Pressed => tint(0xff081433, 105),
                State::Disabled => {
                    let light = (u32::from(r) + 2 * u32::from(g) + u32::from(b)) / 4;
                    tint(0xff0a1735, 210) + scale(0x00010101 * light, 70)
                }
                // Warm gold replaces the navy well while selected. Leave the
                // illustration and the highlights in the bevel legible.
                State::Active | State::ActiveHover => {
                    let hot = state == State::ActiveHover;
                    let blue = u32::from(b.saturating_sub(r.max(g)));
                    let weight = (blue * 8).min(210);
                    if hot {
                        tint(0xffffd477, weight.max(52))
                    } else {
                        tint(0xffe6a544, weight)
                    }
                }
            }
        })
        .collect();
    Level {
        pixels,
        w: l.w,
        anchor: l.anchor,
        mask: Vec::new(),
    }
}

struct Button {
    role: Role,
    at: Point,
    images: [Level; 6],
}

impl Button {
    fn new(role: Role, at: Point, image: &Level) -> Self {
        use State::*;
        Self {
            role,
            at,
            images: [Normal, Hover, Pressed, Active, ActiveHover, Disabled]
                .map(|s| variant(image, s)),
        }
    }
    fn draw(&self, dst: &mut Surface, state: State, shift: i32) {
        let dy = if state == State::Pressed { shift } else { 0 };
        draw(
            dst,
            self.role,
            &self.images[state as usize],
            (self.at.0, self.at.1 + dy),
        );
    }
}

pub(super) struct Hud {
    frame: Vec<Piece>,
    buttons: [Button; 4],
    mail_frame: Button,
    envelopes: [Button; 2],
    pointer: Level,
    scroll: Option<Level>,
    tools: Option<[(Role, Level); 3]>,
    pub(super) windows: Option<super::paint::skin::Skin>,
    speed: Type,
    fast: Type,
    count: Type,
    shift: i32,
}

impl Hud {
    pub fn new(art: &InterfaceArt, layout: &Layout) -> Option<Self> {
        let art = art.theme.hud.as_deref()?;
        let d = Design { art, layout };
        let u = |n| d.unit(n);
        let (w, h) = (layout.world.w, layout.world.h);
        let centers = [0, 1, 2, 3].map(|i| layout.screen(panel(layout.reference, i).center()).0);
        let buttons = std::array::from_fn(|i| {
            let role = [Map, Main, Aid, Mail][i];
            let image = d.crop(role, [5, 5, 220, 210], 32, 30);
            Button::new(role, (centers[i] - image.w as i32 / 2, h - u(36)), &image)
        });
        // A nonempty mailbox needs space below the seal. Preserve the
        // supplied bevel, continuing the clear navy strip behind the smaller
        // envelope instead of painting a second letter on the original.
        let mut frame = d.crop(Mail, [5, 5, 220, 210], 32, 30);
        let width = frame.w;
        for row in frame
            .pixels
            .chunks_exact_mut(width)
            .skip(u(5) as usize)
            .take(u(20) as usize)
        {
            let navy = row[width / 10];
            row[width / 8..width - width / 8].fill(navy);
        }
        let mail_frame = Button::new(Mail, buttons[3].at, &frame);
        let envelopes = [
            Button::new(
                Mail,
                (centers[3] - u(10), h - u(32)),
                &d.crop(Mail, [39, 54, 157, 114], 20, 14),
            ),
            Button::new(
                Unread,
                (centers[3] - u(10), h - u(35)),
                &d.crop(Unread, [5, 5, 185, 149], 24, 18),
            ),
        ];
        let scroll = art.windows().then(|| {
            let mut l = d.crop(Scroll, [0, 0, 255, 248], 30, 29);
            // Pixel centres in the uncropped source are (127.5, 123.5).
            l.anchor = [l.w as i32 / 2, (247 * height(&l)) / 496];
            l
        });
        Some(Self {
            frame: d.frame(),
            buttons,
            mail_frame,
            envelopes,
            pointer: glove(art, layout.world.h, layout.reference.h),
            scroll,
            tools: art.construction.as_ref().map(|kit| {
                let pixels = u(32) as usize;
                let density = pixels.div_ceil(32).min(3);
                [Control::Road, Control::RoadPressed, Control::Wait].map(|key| {
                    (
                        Role::Activity(key, density),
                        key.cell(&kit.controls[density - 1], pixels),
                    )
                })
            }),
            windows: art.windows().then(super::paint::skin::Skin::default),
            shift: u(1),
            speed: Type::new(art, u(17), (w - u(101), u(30)), 0xffffce59),
            fast: Type::new(art, u(13), (w - u(101), u(30)), 0xffffce59),
            count: Type::new(art, u(11), (centers[3], h - u(12)), 0xfffff6dc),
        })
    }

    pub fn covers(&self, (x, y): Point) -> bool {
        self.frame.iter().any(|piece| {
            let (dx, dy) = (x - piece.at.0, y - piece.at.1);
            let l = &piece.image;
            (0..l.w as i32).contains(&dx)
                && (0..height(l)).contains(&dy)
                && l.pixels[dy as usize * l.w + dx as usize] != 0
        })
    }

    pub fn cursor(&self, role: Ornament) -> Option<(Role, &Level)> {
        let index = match role {
            Ornament::Pointer | Ornament::Pressed => return Some((Pointer, &self.pointer)),
            Ornament::Scroll => return Some((Scroll, self.scroll.as_ref()?)),
            Ornament::Road => 0,
            Ornament::RoadPressed => 1,
            Ornament::Wait => 2,
            _ => return None,
        };
        let (source, image) = &self.tools.as_ref()?[index];
        Some((*source, image))
    }

    fn state(ui: &Interface, run: &Replay, index: i32) -> State {
        use State::*;
        if ui.files.is_some()
            || ui.desktop.modal()
            || ui.show_winner(run)
            || run.campaign().is_some_and(|c| c.diary().is_some())
            || (index == 3 && ui.paused)
        {
            return Disabled;
        }
        let inside = !ui.right && ui.panel_at_mouse() == Some(index);
        let captured = ui.panel_press == Some(index);
        if ui.left && inside && captured {
            return Pressed;
        }
        let active = match index {
            0 => ui.view_open(View::Map),
            1 => ui.view_open(View::Main),
            2 => ui.aid,
            _ => ui.view_open(View::Post),
        };
        match (active, inside && !captured && !ui.left) {
            (true, true) => ActiveHover,
            (true, false) => Active,
            (false, true) => Hover,
            (false, false) => Normal,
        }
    }

    pub fn draw(&self, dst: &mut Surface, ui: &Interface, run: &Replay) {
        if dst.ink.is_empty() {
            dst.ink.resize(dst.len(), 0);
        }
        for piece in &self.frame {
            draw(dst, piece.role, &piece.image, piece.at);
        }
        let mail = run
            .logistics()
            .map(|l| l.mailbox())
            .filter(|m| !m.letters.is_empty());
        for (i, button) in self.buttons.iter().enumerate() {
            let state = Self::state(ui, run, i as i32);
            if let Some(mail) = mail.filter(|_| i == 3) {
                self.mail_frame.draw(dst, state, self.shift);
                let unread = mail.fresh() && !ui.view_open(View::Post);
                self.envelopes[usize::from(unread)].draw(dst, state, self.shift);
                self.count.draw(dst, &mail.letters.len().to_string());
            } else {
                button.draw(dst, state, self.shift);
            }
        }
        if ui.paused {
            self.speed.draw(dst, "||");
        } else {
            let rate = ui.rate.unwrap_or(1);
            if ui.accelerated {
                self.fast.draw(dst, &format!("»{rate}×"));
            } else {
                self.speed.draw(dst, &format!("{rate}×"));
            }
        }
    }
}

// Cache only the small set of HUD glyphs. Center the actual ink rather
// than the font's em box, including the narrower digit one.
struct Type {
    center: Point,
    glyphs: Vec<(char, Level)>,
}

impl Type {
    fn new(art: &Art, px: i32, center: Point, color: u32) -> Self {
        let glyphs = "0123456789×»|"
            .chars()
            .map(|ch| {
                let factor = match ch {
                    '»' => 0.73,
                    '|' => 0.80,
                    _ => 1.0,
                };
                let (m, alpha) = art.font.rasterize(ch, px as f32 * factor);
                let w = m.width + 2;
                let h = m.height + 2;
                let mut pixels = vec![0u32; w * h];
                for (i, &a) in alpha.iter().enumerate() {
                    let at = i / m.width * w + i % m.width;
                    for dy in 0..3 {
                        for dx in 0..3 {
                            let p = &mut pixels[at + dy * w + dx];
                            *p = (*p).max(scale(0xff050d28, u32::from(a)));
                        }
                    }
                }
                for (i, &a) in alpha.iter().enumerate() {
                    let p = &mut pixels[(i / m.width + 1) * w + i % m.width + 1];
                    *p = crate::assets::visual::over(scale(color, u32::from(a)), *p);
                }
                (
                    ch,
                    Level {
                        pixels,
                        w,
                        anchor: [0, 0],
                        mask: vec![],
                    },
                )
            })
            .collect();
        Self { center, glyphs }
    }
    fn draw(&self, dst: &mut Surface, label: &str) {
        let letters = label
            .chars()
            .filter_map(|ch| self.glyphs.iter().find(|g| g.0 == ch).map(|g| &g.1));
        let space = if label == "||" { 2 } else { -1 };
        let width: i32 = letters.clone().map(|l| l.w as i32 + space).sum();
        let mut x = self.center.0 - width / 2;
        for letter in letters {
            draw(dst, Text, letter, (x, self.center.1 - height(letter) / 2));
            x += letter.w as i32 + space;
        }
    }
}
