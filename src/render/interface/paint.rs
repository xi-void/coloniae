//! Draw into the same indexed surface as the world, before the DAC conversion.
use super::settings::Part;
use super::*;
mod settings;
mod windows;
use crate::assets::{Graphics, Shape};
use crate::logistics::{Logistics, Stage};
use crate::render::blit;
use crate::roads::Step;

struct Desk<'a> {
    dst: &'a mut [u8],
    gfx: &'a Graphics,
    ui: &'a Interface,
}

impl Interface {
    pub(in crate::render) fn draw(
        &self,
        dst: &mut [u8],
        gfx: &Graphics,
        camera: Camera,
        net: &Network,
        l: &Logistics,
        flags: &FlagSprites,
    ) {
        let mut desk = Desk { dst, gfx, ui: self };
        desk.markers(camera, net);
        for (name, x, y) in [
            ("msk10_1", 0, 0),
            ("dskbobol", 0, 0),
            ("dskbobor", W - 48, 0),
            ("dskbobul", 0, H - 112),
            ("dskbobur", W - 96, H - 112),
            ("dskbobic", W / 2 - 118, H - 40),
        ] {
            desk.sprite(&self.art.sprites[name], (x, y));
        }
        for (i, id) in [32, 174, 65, 44].into_iter().enumerate() {
            let r = panel(i as i32);
            let active = matches!(i, 1 | 2);
            let pressed = (i == 2 && self.aid) || (active && desk.mouse_down_on(r));
            desk.button(r, 2, pressed, active);
            desk.sprite(&self.art.icons[&id], r.center());
        }
        if self.accelerated {
            desk.sprite(&self.art.icons[&146], (W - 56, 32));
        }
        if !self.help_on_top() {
            desk.settings(l);
        }
        if let Some(menu) = &self.menu {
            desk.menu(menu, l, flags);
        }
        if self.help_on_top() {
            desk.settings(l);
        }
        if let Some((x, y)) = self.mouse {
            let road = net.draft().is_some() && self.menu.is_none();
            let (name, dx, dy) = match (self.right, road, self.left) {
                (true, _, _) => ("handc", 15, 10),
                (_, true, true) => ("handl", 10, 6),
                (_, true, false) => ("handk", 10, 7),
                (_, _, true) => ("handb", 0, 0),
                _ => ("handa", 0, 0),
            };
            desk.sprite(&self.art.sprites[name], (x - dx, y - dy));
        }
    }
}

impl Desk<'_> {
    fn sprite(&mut self, shape: &Shape, (x, y): Point) {
        blit(self.dst, shape, x, y, &self.gfx.shadow);
    }
    fn slot(&mut self, id: usize, p: Point) {
        if let Some(s) = self.gfx.shape(id) {
            self.sprite(s, p);
        }
    }
    fn markers(&mut self, camera: Camera, net: &Network) {
        let world = net.base.world;
        let screen = |n| camera.screen(world, net, n);
        if let Some(draft) = net.draft() {
            let here = draft.tip();
            let (x, y) = screen(here);
            let height = |n| i32::from(net.queries().elevation(n));
            for d in Direction::ALL {
                let Ok(step) = net.preview_step(0, d) else {
                    continue;
                };
                let n = world.neighbour(here, d);
                let (u, v) = screen(n);
                let rise = height(n) - height(here);
                let grade = if rise < 0 {
                    63 + (-rise).min(3)
                } else {
                    60 + rise.min(3)
                } as usize;
                match step {
                    Step::Back => self.slot(67, (u, v)),
                    Step::Extend => self.slot(grade, (u, v)),
                    Step::Join(_) | Step::Split(_) => {
                        self.slot(grade, ((x + u) / 2, (y + v) / 2));
                        self.slot(20, (u, v));
                    }
                }
            }
            self.slot(21, (x, y));
        } else if let Some(menu) = &self.ui.menu {
            self.slot(20, screen(menu.node));
        }
        if let Some(p) = self.ui.mouse.filter(|&p| {
            field(p)
                && !self.ui.settings.covers(p)
                && !self.ui.right
                && !self.ui.menu.as_ref().is_some_and(|m| m.area.contains(p))
        }) {
            let node = camera.pick(world, net, p);
            let cursor = if net.draft().is_none() {
                Aid::at(net, node).map(Aid::cursor)
            } else {
                None
            };
            self.slot(cursor.unwrap_or(22), screen(node));
        }
    }

    // Only layout rectangles wholly inside the fixed desktop reach these helpers.
    fn tile(&mut self, name: &str, r: Rect) {
        self.tile_from(name, r, (0, 0));
    }
    // BACKDROP::Draw aligns the pattern with the outer window, even
    // when the client rectangle is clipped by the frame.
    fn backdrop(&mut self, name: &str, r: Rect) {
        self.tile_from(name, r, (11, 21));
    }
    fn tile_from(&mut self, name: &str, Rect(x, y, w, h): Rect, (ox, oy): (usize, usize)) {
        let tile = &self.ui.art.tiles[name];
        let rows = tile.pixels.len() / tile.w;
        for dy in 0..h as usize {
            let start = (y as usize + dy) * WIDTH + x as usize;
            let source = ((dy + oy) % rows) * tile.w;
            for (dx, pixel) in self.dst[start..start + w as usize].iter_mut().enumerate() {
                *pixel = tile.pixels[source + (dx + ox) % tile.w];
            }
        }
    }
    fn black(&mut self, Rect(x, y, w, h): Rect) {
        for dy in y..y + h {
            let start = dy as usize * WIDTH + x as usize;
            self.dst[start..start + w as usize].fill(252);
        }
    }
    fn frame(&mut self, area: Rect, pattern: &str) {
        let Rect(x, y, w, h) = area;
        self.black(area);
        self.tile("leftbord", Rect(x + 1, y + 1, 35, 20));
        self.tile("rghtbord", Rect(x + w - 35, y + 1, 34, 20));
        self.tile("titleact", Rect(x + 36, y + 1, w - 71, 20));
        self.tile("leftfram", Rect(x + 1, y + 21, 10, h - 22));
        self.tile("rghtfram", Rect(x + w - 11, y + 21, 10, h - 22));
        self.tile("bottfram", Rect(x + 1, y + h - 12, w - 2, 11));
        self.backdrop(pattern, Rect(x + 11, y + 21, w - 22, h - 32));
        for (dx, dy) in [(1, h - 17), (w - 17, 1), (w - 17, h - 17)] {
            self.tile("dmmyicup", Rect(x + dx, y + dy, 16, 16));
        }
        self.tile("closicup", Rect(x + 1, y + 1, 16, 16));
    }
    fn mouse_down_on(&self, rect: Rect) -> bool {
        self.ui.left && self.ui.mouse.is_some_and(|p| rect.contains(p))
    }

    fn button(&mut self, rect: Rect, look: usize, pressed: bool, active: bool) {
        let hover = active && self.ui.mouse.is_some_and(|p| rect.contains(p));
        let Rect(x, y, w, h) = rect;
        let edge = ["rahm_00", "rahm_01", "rahm_02"][look];
        self.black(rect);
        if pressed {
            self.tile(edge, Rect(x + w - 2, y + 2, 2, h - 2));
            self.tile(edge, Rect(x + 2, y + h - 2, w - 4, 2));
        } else {
            self.tile(edge, Rect(x, y, w - 2, 2));
            self.tile(edge, Rect(x, y + 2, 2, h - 4));
        }
        self.tile(
            [
                ["back_01", "back_00"],
                ["back_03", "back_02"],
                ["back_05", "back_04"],
            ][look][usize::from(hover)],
            Rect(x + 2, y + 2, w - 4, h - 4),
        );
    }
}
