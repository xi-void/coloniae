//! Draw into the same indexed surface as the world, before the DAC conversion.
use super::*;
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
            let pressed = i == 2 && (self.aid || desk.mouse_down_on(r));
            desk.button(r, 2, pressed, i == 2);
            desk.sprite(&self.art.icons[&id], r.center());
        }
        if let Some(menu) = &self.menu {
            desk.menu(menu, l);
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
            field(p) && !self.ui.right && !self.ui.menu.as_ref().is_some_and(|m| m.area.contains(p))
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
    fn tile(&mut self, name: &str, Rect(x, y, w, h): Rect) {
        let tile = &self.ui.art.tiles[name];
        let rows = tile.pixels.len() / tile.w;
        for dy in 0..h as usize {
            let start = (y as usize + dy) * WIDTH + x as usize;
            let source = (dy % rows) * tile.w;
            for (dx, pixel) in self.dst[start..start + w as usize].iter_mut().enumerate() {
                *pixel = tile.pixels[source + dx % tile.w];
            }
        }
    }
    fn black(&mut self, Rect(x, y, w, h): Rect) {
        for dy in y..y + h {
            let start = dy as usize * WIDTH + x as usize;
            self.dst[start..start + w as usize].fill(252);
        }
    }
    fn frame(&mut self, area: Rect) {
        let Rect(x, y, w, h) = area;
        self.black(area);
        self.tile("patter01", Rect(x + 11, y + 21, w - 22, h - 32));
        self.tile("leftbord", Rect(x + 1, y + 1, 35, 20));
        self.tile("rghtbord", Rect(x + w - 35, y + 1, 34, 20));
        self.tile("titleact", Rect(x + 36, y + 1, w - 71, 20));
        self.tile("leftfram", Rect(x + 1, y + 21, 10, h - 22));
        self.tile("rghtfram", Rect(x + w - 11, y + 21, 10, h - 22));
        self.tile("bottfram", Rect(x + 1, y + h - 12, w - 2, 11));
        for (dx, dy) in [(1, h - 17), (w - 17, 1), (w - 17, h - 17)] {
            self.tile("dmmyicup", Rect(x + dx, y + dy, 16, 16));
        }
        self.tile("closicup", Rect(x + 1, y + 1, 16, 16));
    }
    fn mouse_down_on(&self, rect: Rect) -> bool {
        self.ui.left && self.ui.mouse.is_some_and(|p| rect.contains(p))
    }

    fn button(&mut self, rect: Rect, look: usize, pressed: bool, active: bool) {
        let Rect(x, y, w, h) = rect;
        let hover = active && self.ui.mouse.is_some_and(|p| rect.contains(p));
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
    fn text(&mut self, text: &str, (x, y): Point, number: bool, shade: u8) {
        let font = if number {
            &self.ui.art.numbers
        } else {
            &self.ui.art.font
        };
        // Only the DOS characters used by the current German labels.
        let glyphs = text.chars().filter_map(|c| {
            let code = match c {
                'ä' => 132,
                'ß' => 225,
                c if c.is_ascii() => c as u8,
                _ => return None,
            };
            font.get(code.checked_sub(32)? as usize)?.as_ref()
        });
        let width = glyphs.clone().map(|g| g.0).sum::<i32>();
        let mut left = x - if number { width } else { width / 2 };
        for (w, shape) in glyphs {
            for span in &shape.spans {
                let row = y + span.y;
                for (i, &c) in span.pixels.iter().enumerate() {
                    let col = left + span.x + i as i32;
                    if (0..W).contains(&col) && (0..H).contains(&row) {
                        self.dst[row as usize * WIDTH + col as usize] = if (128..=130).contains(&c)
                        {
                            shade + (c - 128)
                        } else {
                            c
                        };
                    }
                }
            }
            left += w;
        }
    }
    fn menu(&mut self, menu: &Menu, l: &Logistics) {
        let Rect(x, y, w, h) = menu.area;
        self.frame(menu.area);
        self.text(menu.title, (x + w / 2, y + 5), false, 1);
        let art = &self.ui.art;
        let mut label = "";
        for (i, button) in menu.buttons.iter().enumerate() {
            let r = menu.button(i);
            let danger =
                matches!(button.2, Action::Confirm(_)) || matches!(menu.page, Page::Confirm);
            let pressed = if button.flag_command().is_some() {
                menu.flag == FlagButton::Pressed && self.mouse_down_on(r)
            } else {
                self.mouse_down_on(r)
            };
            self.button(r, usize::from(danger), pressed, true);
            match button.0 {
                Icon::Io(id) => self.sprite(&art.icons[&id], r.center()),
                Icon::Board => self.slot(2223, r.center()),
                Icon::House(kind) => {
                    let index = if kind == BuildingKind::Woodcutter {
                        17
                    } else {
                        33
                    };
                    self.sprite(art.buildings[index].as_ref().unwrap(), r.center());
                }
            }
            if self.ui.mouse.is_some_and(|p| r.contains(p)) {
                label = button.1;
            }
        }
        match menu.page {
            Page::Stock(workers) => {
                let stock = &l.depot().stock;
                let values: &[u16] = if workers {
                    stock.workers()
                } else {
                    stock.wares()
                };
                for i in 0..values.len() {
                    let (key, slot) = if workers {
                        art.jobs[i]
                    } else {
                        (i, art.wares[i])
                    };
                    let col = i as i32 % 9;
                    let row = i as i32 / 9;
                    let cx = x
                        + 26
                        + if col < 4 {
                            14 + col * 28
                        } else {
                            (col - 4) * 28
                        };
                    let cy = y + 35 + row * 80 + if col < 4 { 0 } else { 40 };
                    self.slot(2298, (cx, cy));
                    self.slot(slot, (cx, cy));
                    self.slot(2299, (cx, cy + 18));
                    let value = values[key];
                    self.text(
                        &value.to_string(),
                        (cx + 13, cy + 15),
                        true,
                        if value > 0 { 1 } else { 136 },
                    );
                }
                self.text(
                    if workers { "Berufe" } else { "Waren" },
                    (x + w / 2, y + h - 62),
                    false,
                    1,
                );
            }
            Page::Site => {
                if let Some(b) = l.building_at(menu.node) {
                    let status = match b.stage {
                        Stage::Leveling => "Planieren".into(),
                        Stage::Construction => format!("Bau   {}%", b.progress()),
                        Stage::Ready => "Fertig".into(),
                    };
                    let at = x + w / 2;
                    self.text(&status, (at, y + 28), false, 1);
                    for (i, count) in b.stock.iter().enumerate() {
                        let cx = x + 43 + 47 * i as i32;
                        self.slot(2222 + i, (cx, y + 61));
                        self.text(&count.to_string(), (cx, y + 78), false, 1);
                    }
                }
            }
            Page::Actions | Page::Confirm => {
                if label.is_empty() {
                    let n = menu.node;
                    self.text(&format!("{} / {}", n.x, n.y), (x + w / 2, y + 65), false, 1);
                } else {
                    self.text(label, (x + w / 2, y + 65), false, 1);
                }
            }
        }
    }
}
