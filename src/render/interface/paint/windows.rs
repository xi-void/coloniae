use super::super::context::{stock_pos, HOUSE};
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
        for row in y..y + h {
            let start = row as usize * self.dst.stride() + x as usize;
            if self.skin().is_some() {
                let tint = if std::ptr::eq(map, &self.gfx.highlight) {
                    crate::assets::visual::scale(0xffffca67, 69)
                } else {
                    crate::assets::visual::scale(0xff030e27, 116)
                };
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
            (Some(w), Some(c)) => w.national(roman, c.cast(c.builder(m.node, 0))),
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
                    self.slot(
                        art.jobs
                            .iter()
                            .find(|&&(j, _)| j == 22 + usize::from(i))
                            .unwrap()
                            .1,
                        (x + 33, pos),
                    );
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
                    let item = if workers {
                        StockItem::Worker(Job::ALL[key])
                    } else {
                        StockItem::Ware(Material::ALL[key])
                    };
                    for (mode, icon, dy) in [(Policy::Stop, 204, -7), (Policy::Export, 203, 7)] {
                        if l.management().policy(depot.flag, item, mode) {
                            // Clip at BLDPIC's top edge. The first Stop
                            // mark otherwise intrudes into the title bar.
                            let picture = m.area.offset(11, 22, w - 22, h - 34);
                            self.clipped_sprite(&art.icons[&icon], picture, (cx + 8, cy + dy), 128);
                        }
                    }
                    let value = values[key];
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
                    for i in [slot + 1, slot] {
                        if let Some(shape) = flags.shape(i) {
                            self.sprite(shape, (x + 119, y + if ready { 111 } else { 131 }));
                        }
                    }
                    if ready && b.kind.garrison() > 0 {
                        self.garrison(
                            m.area,
                            b,
                            l.stationed(
                                b,
                                run.campaign()
                                    .map_or_else(|| l.local_ranks(m.node), |c| c.ranks(m.node)),
                            ),
                        );
                    } else if ready {
                        self.workshop(m.area, b);
                    } else {
                        // BLDPIC::Draw shows the commissioned house at every
                        // stage. The material stacks and frame belong on the map.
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
            let selected = matches!(b.action, Action::Strong(strong) if m.strong == strong);
            let down = over && !disabled && m.pressed.as_ref() == Some(&b.action);
            let hover = over && !disabled && m.pressed.is_none() && !self.ui.left;
            match b.icon {
                Icon::Tab(id, active) => {
                    self.bevel(r, if active { 2 } else { 1 }, down, hover);
                    self.sprite(&art.icons[&id], r.center());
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
                    self.button_label(if up { b"+" } else { b"-" }, r, down);
                }
                Icon::Coin(on) => {
                    self.bevel(r, 0, down, hover);
                    self.sprite(
                        &art.sprites[if on { "iocon_301" } else { "iocon_300" }],
                        r.center(),
                    );
                }
                Icon::Io(id) => {
                    self.bevel(
                        r,
                        usize::from(
                            matches!(m.page, Page::Destroy(_)) && id == 14
                                || m.page == Page::Attack && id == 7,
                        ),
                        down,
                        hover,
                    );
                    if selected
                        || (id == 193 && m.mode == Policy::Export)
                        || (id == 194 && m.mode == Policy::Stop)
                    {
                        self.selected_button(r, hover);
                    }
                    let icon = if id == 12 && m.page == Page::Attack {
                        &art.sprites["iocon_012"]
                    } else {
                        &art.icons[&id]
                    };
                    self.sprite(icon, r.center());
                }
                Icon::House(id) => {
                    if self.skin().is_some() {
                        self.face(r, down, hover);
                    } else if hover {
                        self.tile(P::ButtonHover, r);
                    }
                    if let Some(shape) = &art.buildings[id] {
                        self.sprite(shape, r.center());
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

    fn garrison(&mut self, area: Rect, b: &crate::logistics::Building, ranks: [usize; 5]) {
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
            } else {
                self.soldier_row((x, y), soldiers as usize, ranks);
            }
        }
    }

    fn soldier_row(&mut self, (x, y): Point, capacity: usize, ranks: [usize; 5]) {
        let row = Job::RANKS
            .into_iter()
            .zip(ranks)
            .rev()
            .flat_map(|(job, count)| std::iter::repeat_n(job, count));
        for (i, job) in row.take(capacity).enumerate() {
            if let Some(&(_, icon)) = self.ui.art.jobs.iter().find(|&&(id, _)| id == job as usize) {
                self.slot(icon, (x + 22 * i as i32, y));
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
        // BLDWIN::Setup ends the catapult controls at the inventory and
        // helper. There is no percentage or slider for a siege engine.
        if k == BuildingKind::Catapult {
            return;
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
