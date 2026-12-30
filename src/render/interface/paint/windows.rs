use super::super::context::{stock_pos, Shared, HOUSE};
use super::*;
use crate::logistics::{Job, Material, Policy, StockItem};

impl<'a> Desk<'a> {
    // DESKTOP::ShowTipText broadcasts one owner's text to every registered
    // field. Resolve against the stack before painting any of the receivers.
    pub(super) fn shared_tip(&self, run: &Replay) -> Option<&'a [u8]> {
        let ui = self.ui;
        let p = ui.mouse.filter(|_| {
            !ui.right
                && ui.files.is_none()
                && !ui.show_winner(run)
                && !run.campaign().is_some_and(|c| c.diary().is_some())
        })?;
        let Some(i) = ui.desktop.hit(p) else {
            return ui
                .desktop
                .tip_for(View::Map)
                .and_then(|id| ui.art.labels.get(&id))
                .map(Vec::as_slice);
        };
        if ui.left && i + 1 != ui.desktop.stack.len() {
            return None;
        }
        let id = match &ui.desktop.stack[i] {
            Pane::Settings(win) if !win.folded => {
                let id = ui.desktop.tip_for(win.view)?;
                if matches!(win.view, View::Buildings | View::Productivity)
                    && BuildingKind::ALL
                        .into_iter()
                        .any(|k| id == HOUSE + k as usize && !statistics::available(run, k))
                {
                    return None;
                }
                id
            }
            Pane::Context(m) if !m.folded => {
                m.buttons
                    .iter()
                    .rev()
                    .find(|b| {
                        let r = m.absolute(b.rect);
                        if matches!(b.icon, Icon::Cell) {
                            // BLDWIN's stock help rectangles differ from click targets.
                            r.offset(4, -1, r.2, r.3).contains(p)
                        } else {
                            m.hover && r.contains(p)
                        }
                    })?
                    .tip
            }
            _ => return None,
        };
        (id != 0)
            .then(|| ui.art.labels.get(&id))
            .flatten()
            .map(Vec::as_slice)
    }

    pub(super) fn tip_line(&mut self, r: Rect, run: &Replay, fixed: bool) {
        if let Some(text) = self.shared_tip(run) {
            self.tint(r, &self.gfx.panel_shade);
            self.draw_caption(text, r, false, None, fixed.then_some(1), None);
        }
    }

    pub(super) fn tint(&mut self, Rect(x, y, w, h): Rect, map: &[u8; 256]) {
        let tint = self.skin().map(|skin| {
            let rgba = if std::ptr::eq(map, &self.gfx.highlight) {
                [255, 202, 103, 69]
            } else {
                [3, 14, 39, 116]
            };
            if (self.window_icons()
                || self.ui.construction().is_some()
                || self.reading_font().is_some())
                && self.ui.size != self.ui.layout.world
            {
                skin.tint(self.ui.layout.physical(Rect(x, y, w, h)), rgba);
            }
            let [r, g, b, a] = rgba;
            crate::assets::visual::scale(u32::from_be_bytes([255, r, g, b]), u32::from(a))
        });
        for row in y..y + h {
            let start = row as usize * self.dst.stride() + x as usize;
            if let Some(tint) = tint {
                for pixel in &mut self.dst.ink[start..start + w as usize] {
                    if *pixel != 0 {
                        *pixel = crate::assets::visual::over(tint, *pixel);
                    }
                }
            }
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
                self.tile(P::GreenEdge, Rect(x, y, 2, 12));
            } else {
                self.tile(P::Green, Rect(x, y + 2, 2, 10));
            }
            if !last {
                self.tile(P::Green, Rect(x + w - 2, y + 2, 2, 10));
            }
            self.tile(
                P::Green,
                Rect(
                    x + if first { 2 } else { 0 },
                    y + 10,
                    w - if first || last { 2 } else { 0 },
                    1,
                ),
            );
        } else {
            self.tile(P::GreenEdge, Rect(x, y, w, 2));
            self.tile(P::Green, Rect(x, y + 2, w, 9));
            if first {
                self.tile(P::GreenEdge, Rect(x, y, 2, 11));
            }
        }
        if last {
            self.black(Rect(x + w - 2, y, 2, 11));
        }
        self.black(Rect(x, y + 11, w, 1));
    }

    fn tab_space(&mut self, m: &Menu, top: i32) {
        if self.skin().is_some() {
            return;
        }
        let count = m
            .buttons
            .iter()
            .filter(|b| b.rect.1 == top && matches!(b.icon, Icon::Tab(..)))
            .count() as i32;
        if count == 0 || count >= 5 {
            return;
        }
        let Rect(x, y, w, _) = m.area.offset(11 + 36 * count, top, 180 - 36 * count, 44);
        self.tile(P::Red, Rect(x, y, w, 32));
        self.tile(P::GreenEdge, Rect(x, y + 32, w, 2));
        self.black(Rect(x, y + 34, w, 10));
        self.tile(P::GreenHover, Rect(x, y + 34, w - 2, 9));
    }

    pub(super) fn menu(
        &mut self,
        m: &Menu,
        run: &Replay,
        roman: &FlagSprites,
        workers: Option<&crate::assets::Workers>,
        active: bool,
        under_mouse: bool,
    ) {
        let l = run.logistics().unwrap();
        let art = &self.ui.art;
        let flags = match (workers, run.campaign()) {
            (Some(w), Some(c)) => {
                // New buildings belong to the local player. Inspections keep
                // the original builder's art after a military capture.
                let owner = if matches!(m.page, Page::Build(_)) {
                    0
                } else {
                    c.builder(m.node, 0)
                };
                w.national(roman, c.cast(owner))
            }
            _ => roman,
        };
        let Rect(x, y, w, h) = m.area;
        self.frame(
            m.area,
            match m.page {
                Page::Site | Page::Workshop | Page::Stock(_) | Page::Reserve | Page::Destroy(_) => {
                    P::Pattern
                }
                _ => P::Button,
            },
        );
        let cursor = self
            .ui
            .mouse
            .filter(|_| !self.ui.right && under_mouse && (!self.ui.left || active));
        let title = m.area.offset(36, 1, w - 71, 20);
        let state = if m.pressed == Some(Action::Move) {
            P::SelectedTitle
        } else if !active && !m.folded {
            P::InactiveTitle
        } else {
            P::ActiveTitle
        };
        if self.skin().is_none() && state != P::ActiveTitle {
            self.tile(state, title);
        }
        if let Some(c) = run.campaign().filter(|_| {
            matches!(m.page, Page::Stock(_))
                && l.building_at(m.node)
                    .is_some_and(|b| b.kind == BuildingKind::Harbor)
        }) {
            let name = super::super::trade::label(
                art,
                c,
                crate::logistics::campaign::NameTarget::Harbor(m.node),
            );
            if self.skin().is_some() {
                self.title(&name, title, state);
            } else {
                self.maritime_text(&name, title, 1);
            }
        } else if self.skin().is_some() {
            self.title(&art.labels[&m.title], title, state);
        } else {
            self.label(&art.labels[&m.title], title, false);
        }
        for (action, dx, names) in [
            (Action::Close, 1, [P::Close, P::CloseHover, P::ClosePressed]),
            (
                Action::Roll,
                w - 17,
                [P::Roll, P::RollHover, P::RollPressed],
            ),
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
        let content = m.area.offset(11, 21, w - 22, h - 33);
        match m.page {
            Page::Watch(_, zoom) => {
                if let Some(workers) = workers {
                    // VIEWWIN has its own camera. Render only the central
                    // source rectangle and double it once per zoom level.
                    let scale = 1 << zoom;
                    let area = m.area.offset(11, 21, w - 22, h - 32);
                    let size = Resolution {
                        w: (area.2 + scale - 1) / scale,
                        h: (area.3 + scale - 1) / scale,
                    };
                    let mut view =
                        crate::render::Renderer::with_resolution(run.world(), self.gfx, size);
                    let camera =
                        Camera::at_site(run.world(), run.network(), m.node).with_resolution(size);
                    if let Some(t) = &self.dst.trace {
                        view.watch(t);
                    }
                    if let Some((field, time)) = &self.dst.watch {
                        view.shore = field.clone();
                        view.ambient = *time;
                        view.grades = run.network().grades().clone();
                        view.sight = run.campaign().map(|c| c.explored_count());
                    }
                    view.draw_settlement(camera, 0, run, roman, workers);
                    let stride = self.dst.stride();
                    for dy in 0..area.3 {
                        let dest = (area.1 + dy) as usize * stride + area.0 as usize;
                        self.dst.cover(dest, area.2 as usize);
                        for dx in 0..area.2 {
                            let at = dest + dx as usize;
                            let src = ((dy / scale) * size.w + dx / scale) as usize;
                            self.dst[at] = view.indexed[src];
                            if let (Some(to), Some(from)) =
                                (&mut self.dst.trace, &view.indexed.trace)
                            {
                                to.ids[at] = from.ids[src];
                            }
                            // A full-color HUD can surround an indexed map.
                            // cover() already cleared the shell in that case.
                            if !view.indexed.ink.is_empty() && !self.dst.ink.is_empty() {
                                self.dst.ink[at] = view.indexed.ink[src];
                            }
                        }
                    }
                }
            }
            Page::Attack => {
                self.tab_space(m, 21);
                if m.available == 0 {
                    self.label(&art.labels[&265], m.area.offset(16, 66, 176, 30), false);
                } else {
                    self.draw_caption(
                        format!("{}/{}", m.strength, m.available).as_bytes(),
                        m.area.offset(43, 69, 52, 32),
                        false,
                        None,
                        None,
                        Some(&art.large),
                    );
                }
            }
            Page::Destroy(_) => {
                if let Some(b) = l.building_at(m.node) {
                    let slot = 250 + 5 * l.picture(b.kind);
                    for i in [slot + 1, slot] {
                        if let Some(shape) = flags.shape(i) {
                            self.sprite(shape, (x + 100, y + 110));
                        }
                    }
                    self.label(
                        &art.labels[&(super::super::context::HOUSE + b.kind as usize)],
                        m.area.offset(12, 120, 176, 20),
                        false,
                    );
                }
            }
            Page::Reserve => {
                self.label(&art.labels[&272], m.area.offset(11, 86, w - 10, 11), false);
                for i in 0..5 {
                    let (held, wanted) = l.management().reserve(i);
                    let pos = y + 120 + 30 * i32::from(i);
                    self.slot(2298, (x + 33, pos));
                    self.stock_icon(StockItem::Worker(Job::RANKS[usize::from(i)]), (x + 33, pos));
                    self.caption(
                        format!("{held}/{wanted}").as_bytes(),
                        content,
                        false,
                        Some((x + 109, pos - 6, 1)),
                    );
                }
            }
            Page::Stock(workers) => {
                let Some(depot) = l.depot_at(m.node) else {
                    return;
                };
                let stock = &depot.stock;
                let values: &[u16] = if workers {
                    stock.workers()
                } else {
                    stock.wares()
                };
                for i in 0..values.len() {
                    let key = if workers { art.jobs[i].0 } else { i };
                    let item = if workers {
                        StockItem::Worker(Job::ALL[key])
                    } else {
                        StockItem::Ware(Material::ALL[key])
                    };
                    let (dx, dy) = stock_pos(i);
                    let cx = x + 26 + dx;
                    let cy = y + 35 + dy;
                    self.slot(2298, (cx, cy));
                    self.stock_icon(item, (cx, cy));
                    self.slot(2299, (cx, cy + 18));
                    for (mode, icon, dy) in [(Policy::Stop, 204, -7), (Policy::Export, 203, 7)] {
                        if l.management().policy(depot.flag, item, mode) {
                            if self.stock_badge(mode, (cx, cy)) {
                                continue;
                            }
                            // Clip at BLDPIC's top edge. The first Stop
                            // mark otherwise intrudes into the title bar.
                            let picture = m.area.offset(11, 22, w - 22, h - 34);
                            self.clipped_sprite(&art.icons[&icon], picture, (cx + 8, cy + dy), 128);
                        }
                    }
                    let value = values[key];
                    if self.stock_count(u32::from(value), cx, cy) {
                        continue;
                    }
                    self.caption(
                        value.to_string().as_bytes(),
                        content,
                        false,
                        Some((cx + 13, cy + 15, if value > 0 { 1 } else { 136 })),
                    );
                }
            }
            Page::Site | Page::Workshop => {
                if let Some(b) = l.building_at(m.node) {
                    let ready = b.stage == Stage::Ready;
                    let slot = 250 + 5 * l.picture(b.kind);
                    let cozy = self.skin().is_some();
                    if !cozy {
                        for i in [slot + 1, slot] {
                            if let Some(shape) = flags.shape(i) {
                                self.sprite(shape, (x + 119, y + if ready { 111 } else { 131 }));
                            }
                        }
                    }
                    let mut bottom = m.buttons.iter().map(|b| b.rect.1).min().unwrap_or(h - 12);
                    let top =
                        if ready && b.kind.garrison() > 0 {
                            let ranks = l.stationed(
                                b,
                                run.campaign()
                                    .map_or_else(|| l.local_ranks(m.node), |c| c.ranks(m.node)),
                            );
                            // The coin and rank rows are illustrations. Place them
                            // above and below the house, outside the action buttons.
                            let soldier_y = if cozy { bottom - 16 } else { 110 };
                            self.garrison(m.area, b, ranks, soldier_y);
                            bottom = soldier_y - 12;
                            52
                        } else if ready && b.kind == BuildingKind::Academy {
                            let (inside, _) = l.trainees(b.flag);
                            self.workshop(m.area, b);
                            for row in 0..3 {
                                for _ in 0..3 {
                                    self.tint(
                                        Rect(x + 68, y + 112 + 26 * row, 88, 24),
                                        &self.gfx.shadow,
                                    );
                                }
                            }
                            let ranks = Job::RANKS.into_iter().zip(inside).rev().flat_map(
                                |(job, count)| std::iter::repeat_n(job, usize::from(count)),
                            );
                            for (i, job) in (0i32..12).zip(ranks) {
                                self.stock_icon(
                                    StockItem::Worker(job),
                                    (x + 80 + 22 * (i % 4), y + 124 + 26 * (i / 4)),
                                );
                            }
                            self.caption(
                                l.academy_target(b.flag).to_string().as_bytes(),
                                m.area.offset(89, 195, 48, 24),
                                false,
                                None,
                            );
                            bottom = 112;
                            82
                        } else if ready {
                            self.workshop(m.area, b)
                        } else {
                            // BLDPIC::Draw shows the commissioned house at every
                            // stage. The material stacks and frame belong on the map.
                            let label = m.area.offset(11, 43, 216, 12);
                            self.label(&art.labels[&505], label, false);
                            label.1 + label.3 - y
                        };
                    if cozy {
                        self.building_portrait(
                            flags,
                            slot,
                            m.area.offset(11, top + 2, w - 22, bottom - top - 4),
                        );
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
            let selected = matches!(b.action, Action::Strong(strong) if m.strong == strong);
            let down = over && !disabled && m.pressed.as_ref() == Some(&b.action);
            let hover = over && !disabled && m.pressed.is_none() && !self.ui.left;
            match b.icon {
                Icon::Tab(id, active) => {
                    self.bevel(r, if active { 2 } else { 1 }, down, hover);
                    if !self.activity_icon(m.page, b.icon, &b.action, r, down) {
                        self.sprite(&art.icons[&id], r.center());
                    }
                    if self.skin().is_none() {
                        self.tab_tail(r, active, b.rect.0 == 11, b.rect.0 == 155);
                    }
                }
                Icon::Cell => {}
                Icon::Label(key) => {
                    let text = art.tr(key);
                    self.gold_button(r, down, hover);
                    self.button_label(text, r, down);
                }
                Icon::Sign(up) => {
                    self.bevel(r, 0, down, hover);
                    if self.window_icons() {
                        self.step_symbol(up, r, down);
                    } else {
                        self.button_label(if up { b"+" } else { b"-" }, r, down);
                    }
                }
                Icon::Coin(on) => {
                    self.bevel(r, 0, down, hover);
                    if self.window_icons() {
                        self.coin_delivery_icon(on, r, down);
                    } else {
                        self.sprite(
                            &art.sprites[if on { "iocon_301" } else { "iocon_300" }],
                            r.center(),
                        );
                    }
                }
                Icon::Shared(key) => {
                    let selected = selected
                        || (key == Shared::Export && m.mode == Policy::Export)
                        || (key == Shared::Stop && m.mode == Policy::Stop);
                    self.choice_button(
                        r,
                        usize::from(key == Shared::Confirm),
                        down,
                        hover,
                        selected,
                    );
                    if self.window_icons() {
                        self.shared_icon(key, r, down);
                    } else {
                        let icon = if key == Shared::Strong {
                            &art.sprites["iocon_012"]
                        } else {
                            &art.icons[&(key as u8)]
                        };
                        self.sprite(icon, r.center());
                    }
                }
                Icon::Io(id) => {
                    self.bevel(
                        r,
                        usize::from(m.page == Page::Attack && id == 7),
                        down,
                        hover,
                    );
                    if !self.activity_icon(m.page, b.icon, &b.action, r, down) {
                        self.sprite(&art.icons[&id], r.center());
                    }
                }
                Icon::House(id) => {
                    if self.skin().is_some() {
                        self.face(r, down, hover);
                    } else if hover {
                        self.tile(P::ButtonHover, r);
                    }
                    if let Some(shape) = art.construction_icon(flags.nation, id) {
                        self.sprite(shape, r.center());
                    } else {
                        self.building_thumbnail(flags, 250 + 5 * id, r);
                    }
                    if down && self.skin().is_none() {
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
        let fixed = matches!(m.page, Page::Stock(_) | Page::Reserve);
        let r = match m.page {
            Page::Stock(_) | Page::Reserve => m.area.offset(12, 305, w - 24, 24),
            Page::Site | Page::Workshop | Page::Destroy(_) | Page::Watch(..) => return,
            _ => m.area.offset(11, h - 31, w - 22, 14),
        };
        self.tip_line(r, run, fixed);
    }

    fn garrison(
        &mut self,
        area: Rect,
        b: &crate::logistics::Building,
        ranks: [usize; 5],
        soldier_y: i32,
    ) {
        for (x, m) in [(28, Material::Sword), (206, Material::Shield)] {
            let pos = (area.0 + x, area.1 + 39);
            self.slot(2298, pos);
            self.stock_icon(StockItem::Ware(m), pos);
        }
        let coin = Material::Coin;
        let coins = i32::from(b.kind.capacity(coin));
        let soldiers = i32::from(b.kind.garrison());
        let coin_y = if self.skin().is_some() { 39 } else { 72 };
        let row = |n, y| (area.0 + 124 - 11 * n, area.1 + y);
        self.material_row(coin, row(coins, coin_y), coins, b.stock[coin as usize], 22);
        let (x, y) = row(soldiers, soldier_y);
        for _ in 0..3 {
            self.tint(Rect(x - 12, y - 12, 22 * soldiers, 24), &self.gfx.shadow);
        }
        self.soldier_row((x, y), soldiers as usize, ranks);
    }

    fn soldier_row(&mut self, (x, y): Point, capacity: usize, ranks: [usize; 5]) {
        let row = Job::RANKS
            .into_iter()
            .zip(ranks)
            .rev()
            .flat_map(|(job, count)| std::iter::repeat_n(job, count));
        for (i, job) in row.take(capacity).enumerate() {
            self.stock_icon(StockItem::Worker(job), (x + 22 * i as i32, y));
        }
    }

    fn material_row(&mut self, ware: Material, (x, y): Point, count: i32, held: u8, pitch: i32) {
        let item = StockItem::Ware(ware);
        let full = i32::from(held).min(count);
        // In the indexed path the three shade passes darken the actual icons.
        // Physical details are composited later, so cache a dim copy for empty places.
        let installed = !self.stock_art();
        if installed {
            for j in 0..count {
                self.stock_icon(item, (x + pitch * j, y));
            }
        }
        for _ in 0..3 {
            self.tint(Rect(x - 12, y - 12, pitch * count, 24), &self.gfx.shadow);
        }
        for j in 0..full {
            self.stock_icon(item, (x + pitch * j, y));
        }
        if !installed {
            for j in full..count {
                self.stock_cell(ware as usize, (x + pitch * j, y), true);
            }
        }
    }

    fn workshop(&mut self, area: Rect, b: &crate::logistics::Building) -> i32 {
        let art = &self.ui.art;
        let k = b.kind;
        let entry = &art.catalogue[k as usize];
        let mine = k.size() == Size::Mine;
        // The icon wells finish below the productivity gauge. The optional
        // staffing line uses an additional nine pixels below them.
        let mut top = if b.staffed() { 52 } else { 61 };
        let first = if self.skin().is_some() { top + 14 } else { 72 };
        let pitch = if self.skin().is_some() { 26 } else { 28 };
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
            let y = area.1 + first + if mine { 0 } else { pitch * i as i32 };
            top = y + 12 - area.1;
            self.material_row(ware, (x, y), count, b.stock[id as usize], 24);
        }
        let pos = (area.0 + 28, area.1 + 39);
        self.slot(2298, pos);
        self.stock_icon(StockItem::Worker(k.job()), pos);
        if !b.staffed() {
            self.label(&art.labels[&544], area.offset(11, 49, 216, 12), false);
        }
        if k == BuildingKind::Academy {
            let pos = (area.0 + 196, area.1 + 39);
            self.slot(2298, pos);
            self.stock_icon(StockItem::Worker(Job::General), pos);
        }
        for (i, &ware) in entry.outputs.iter().take_while(|&&w| w != 255).enumerate() {
            let pos = (area.0 + 196 - 24 * i as i32, area.1 + 39);
            self.slot(2298, pos);
            // BLDPIC draws the animal here, bypassing the generic ware
            // field. Keep the existing indexed fallback unchanged.
            let output = if k == BuildingKind::DonkeyBreeder && self.stock_art() {
                StockItem::Worker(Job::Donkey)
            } else {
                StockItem::Ware(Material::ALL[ware as usize])
            };
            self.stock_icon(output, pos);
        }
        // BLDWIN::Setup ends the catapult controls at the inventory and
        // helper. There is no percentage or slider for a siege engine.
        if k == BuildingKind::Catapult {
            return top;
        }
        let gauge = area.offset(59, 31, 106, 16);
        self.productivity_bar(gauge, b.productivity);
        top
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn military_row_uses_the_installed_icons_in_descending_groups() {
    use crate::logistics::BuildingKind::*;
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let gfx = Graphics::load(&root, 0).unwrap();
    let ui = Interface::new(InterfaceArt::load(&root, &gfx).unwrap());
    for (kind, counts, order) in [
        (Barracks, [1, 0, 0, 0, 1], &[26, 22][..]),
        (Guardhouse, [1, 1, 1, 0, 0], &[24, 23, 22]),
        (Watchtower, [1, 1, 1, 1, 2], &[26, 26, 25, 24, 23, 22]),
        (Fortress, [1, 1, 1, 1, 2], &[26, 26, 25, 24, 23, 22]),
        (Fortress, [1, 1, 1, 1, 1], &[26, 25, 24, 23, 22]),
        (Fortress, [0, 1, 1, 1, 2], &[26, 26, 25, 24, 23]),
        (Fortress, [0; 5], &[]),
    ] {
        let n = kind.garrison();
        let x = 124 - 11 * i32::from(n);
        let mut actual = Surface::new(ui.size, 1);
        Desk {
            dst: &mut actual,
            gfx: &gfx,
            ui: &ui,
        }
        .soldier_row((x, 110), n as usize, counts);
        let mut expected = Surface::new(ui.size, 1);
        for (i, &id) in order.iter().enumerate() {
            let slot = ui.art.jobs.iter().find(|j| j.0 == id).unwrap().1;
            blit(
                &mut expected,
                gfx.shape(slot).unwrap(),
                x + 22 * i as i32,
                110,
                &gfx.shadow,
            );
        }
        assert!(expected == actual, "{kind:?} {counts:?}");
    }
}
