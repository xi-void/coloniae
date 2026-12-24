use super::super::context::{stock_pos, NAMES};
use super::*;

impl Desk<'_> {
    pub(super) fn tint(&mut self, Rect(x, y, w, h): Rect, map: &[u8; 256]) {
        for row in y..y + h {
            let start = row as usize * WIDTH + x as usize;
            for pixel in &mut self.dst[start..start + w as usize] {
                *pixel = map[*pixel as usize];
            }
        }
    }

    fn tab_tail(&mut self, r: Rect, active: bool, first: bool, last: bool) {
        let Rect(x, y, w, h) = r;
        let y = y + h - 12;
        if active {
            if first {
                self.tile("rahm_02", Rect(x, y, 2, 12));
            } else {
                self.tile("back_05", Rect(x, y + 2, 2, 10));
            }
            if !last {
                self.tile("back_05", Rect(x + w - 2, y + 2, 2, 10));
            }
            self.tile(
                "back_05",
                Rect(
                    x + if first { 2 } else { 0 },
                    y + 10,
                    w - if first || last { 2 } else { 0 },
                    1,
                ),
            );
        } else {
            self.tile("rahm_02", Rect(x, y, w, 2));
            self.tile("back_05", Rect(x, y + 2, w, 9));
            if first {
                self.tile("rahm_02", Rect(x, y, 2, 11));
            }
        }
        if last {
            self.black(Rect(x + w - 2, y, 2, 11));
        }
        self.black(Rect(x, y + 11, w, 1));
    }

    fn tab_space(&mut self, m: &Menu, top: i32) {
        let count = m
            .buttons
            .iter()
            .filter(|b| b.rect.1 == top && matches!(b.icon, Icon::Tab(..)))
            .count() as i32;
        if count == 0 || count >= 5 {
            return;
        }
        let Rect(x, y, w, _) = m.area.offset(11 + 36 * count, top, 180 - 36 * count, 44);
        self.tile("back_03", Rect(x, y, w, 32));
        self.tile("rahm_02", Rect(x, y + 32, w, 2));
        self.black(Rect(x, y + 34, w, 10));
        self.tile("back_04", Rect(x, y + 34, w - 2, 9));
    }

    pub(super) fn menu(&mut self, m: &Menu, l: &Logistics, flags: &FlagSprites) {
        let art = &self.ui.art;
        let Rect(x, y, w, h) = m.area;
        self.frame(
            m.area,
            match m.page {
                Page::Site | Page::Workshop | Page::Stock(_) => "patter01",
                _ => "back_01",
            },
        );
        let cursor = self
            .ui
            .mouse
            .filter(|_| !self.ui.right && !self.ui.help_on_top());
        let title = m.area.offset(36, 1, w - 71, 20);
        if m.pressed == Some(Action::Move) {
            self.tile("titleslc", title);
        } else if self.ui.help_on_top() {
            self.tile("titlepas", title);
        }
        self.label(&art.labels[&m.title], title, false);
        for (action, dx, names) in [
            (Action::Close, 1, ["closicup", "closicsl", "closicdn"]),
            (Action::Roll, w - 17, ["iconicup", "iconicsl", "iconicdn"]),
        ] {
            let r = m.area.offset(dx, 1, 16, 16);
            let over = cursor.is_some_and(|p| r.contains(p));
            self.tile(
                names[if over && m.pressed == Some(action) {
                    2
                } else {
                    usize::from(over)
                }],
                r,
            );
        }
        if m.folded {
            return;
        }
        let mut tip = None;
        let content = m.area.offset(11, 21, w - 22, h - 33);
        match m.page {
            Page::Stock(workers) => {
                let stock = &l.depot_at(m.node).expect("store window").stock;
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
                    let (dx, dy) = stock_pos(i);
                    let cx = x + 26 + dx;
                    let cy = y + 35 + dy;
                    self.slot(2298, (cx, cy));
                    self.slot(slot, (cx, cy));
                    self.slot(2299, (cx, cy + 18));
                    let value = values[key];
                    self.caption(
                        value.to_string().as_bytes(),
                        content,
                        false,
                        Some((cx + 13, cy + 15, if value > 0 { 1 } else { 136 })),
                    );
                    if cursor.is_some_and(|p| m.area.offset(15 + dx, 21 + dy, 28, 40).contains(p)) {
                        tip = Some(NAMES + if workers { 120 + key } else { key });
                    }
                }
            }
            Page::Site | Page::Workshop => {
                if let Some(b) = l.building_at(m.node) {
                    let ready = b.stage == Stage::Ready;
                    let slot = 250 + 5 * l.picture(b.kind);
                    for i in [slot + 1, slot] {
                        if let Some(shape) = flags.shape(i) {
                            self.sprite(shape, (x + 119, y + if ready { 111 } else { 131 }));
                        }
                    }
                    if ready && b.kind.garrison() > 0 {
                        self.garrison(m.area, b, l.resident(b));
                    } else if ready {
                        self.workshop(m.area, b);
                    } else {
                        self.label(&art.labels[&505], m.area.offset(11, 43, 216, 12), false);
                    }
                }
            }
            _ => {
                self.tab_space(m, 21);
                self.tab_space(m, 65);
            }
        }
        for b in &m.buttons {
            let r = m.absolute(b.rect);
            let over = cursor.is_some_and(|p| r.contains(p)) && m.hover;
            let disabled = b.action == Action::Disabled;
            let down = over && !disabled && m.pressed == Some(b.action);
            let hover = over && !disabled && m.pressed.is_none() && !self.ui.left;
            if over {
                tip = Some(b.tip);
            }
            match b.icon {
                Icon::Tab(id, active) => {
                    self.bevel(r, if active { 2 } else { 1 }, down, hover);
                    self.sprite(&art.icons[&id], r.center());
                    self.tab_tail(r, active, b.rect.0 == 11, b.rect.0 == 155);
                }
                Icon::Coin => {
                    self.bevel(r, 0, false, false);
                    self.sprite(&art.sprites["iocon_301"], r.center());
                }
                Icon::Io(id) => {
                    self.bevel(r, 0, down, hover);
                    self.sprite(&art.icons[&id], r.center());
                }
                Icon::House(id) => {
                    if hover {
                        self.tile("back_00", r);
                    }
                    if let Some(shape) = &art.buildings[id] {
                        self.sprite(shape, r.center());
                    }
                    if down {
                        for _ in 0..2 {
                            self.tint(r, &self.gfx.highlight);
                        }
                    }
                }
            }
            if disabled {
                self.tint(r, &self.gfx.panel_shade);
            }
        }
        if let Some(label) = tip {
            let r = match m.page {
                Page::Stock(_) => m.area.offset(12, 305, w - 24, 24),
                Page::Site | Page::Workshop => return,
                _ => m.area.offset(11, h - 31, w - 22, 14),
            };
            self.tint(r, &self.gfx.panel_shade);
            self.label(&art.labels[&label], r, false);
        }
    }

    fn garrison(
        &mut self,
        area: Rect,
        b: &crate::logistics::Building,
        rank: Option<crate::logistics::Job>,
    ) {
        use crate::logistics::Material;
        let art = &self.ui.art;
        for (x, m) in [(28, Material::Sword), (206, Material::Shield)] {
            let pos = (area.0 + x, area.1 + 39);
            self.slot(2298, pos);
            self.slot(art.wares[m as usize], pos);
        }
        let coin = Material::Coin;
        let coins = i32::from(b.kind.capacity(coin));
        let soldiers = i32::from(b.kind.garrison());
        for (n, offset) in [(coins, 72), (soldiers, 110)] {
            let x = area.0 + 124 - 11 * n;
            let y = area.1 + offset;
            if offset == 72 {
                for j in 0..n {
                    self.slot(art.wares[coin as usize], (x + j * 22, y));
                }
            }
            for _ in 0..3 {
                self.tint(Rect(x - 12, y - 12, 22 * n, 24), &self.gfx.shadow);
            }
            if offset == 72 {
                for j in 0..i32::from(b.stock[coin as usize]) {
                    self.slot(art.wares[coin as usize], (x + j * 22, y));
                }
            } else if let Some(job) = rank {
                let icon = art
                    .jobs
                    .iter()
                    .find(|&&(id, _)| id == job as usize)
                    .unwrap()
                    .1;
                self.slot(icon, (x, y));
            }
        }
    }

    fn workshop(&mut self, area: Rect, b: &crate::logistics::Building) {
        let art = &self.ui.art;
        let k = b.kind;
        let entry = &art.catalogue[k as usize];
        let mine = k.size() == Size::Mine;
        for (i, &id) in entry.inputs.iter().take_while(|&&id| id != 255).enumerate() {
            let Some(&ware) = k.inputs().iter().find(|&&w| w as u8 == id) else {
                continue;
            };
            let count = i32::from(k.capacity(ware));
            let x = area.0
                + 124
                + if mine {
                    48 * i as i32 - 36 * count
                } else {
                    -12 * count
                };
            let y = area.1 + 72 + if mine { 0 } else { 28 * i as i32 };
            let slot = art.wares[id as usize];
            for j in 0..count {
                self.slot(slot, (x + 24 * j, y));
            }
            for _ in 0..3 {
                self.tint(Rect(x - 12, y - 12, 24 * count, 24), &self.gfx.shadow);
            }
            for j in 0..i32::from(b.stock[id as usize]).min(count) {
                self.slot(slot, (x + 24 * j, y));
            }
        }
        let job = art
            .jobs
            .iter()
            .find(|&&(id, _)| id == k.job() as usize)
            .unwrap()
            .1;
        let pos = (area.0 + 28, area.1 + 39);
        self.slot(2298, pos);
        self.slot(job, pos);
        if !b.staffed() {
            self.label(&art.labels[&544], area.offset(11, 49, 216, 12), false);
        }
        for (i, &ware) in entry.outputs.iter().take_while(|&&w| w != 255).enumerate() {
            let pos = (area.0 + 196 - 24 * i as i32, area.1 + 39);
            self.slot(2298, pos);
            self.slot(art.wares[ware as usize], pos);
        }
        let gauge = area.offset(59, 31, 106, 16);
        self.bar(gauge, b.productivity);
        // SLIDER uses CANVAS::Center at half the inner height (5 px).
        self.label(
            format!("{}%", b.productivity).as_bytes(),
            gauge.offset(0, 1, 106, 16),
            true,
        );
    }
}
