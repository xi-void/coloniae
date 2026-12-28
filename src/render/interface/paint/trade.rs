//! Navigation, manifests and the fleet share the same indexed Gold desktop.
use super::super::{
    settings::Window,
    trade::{label, Captain, Control, Editor, Page, ShipPage},
};
use super::*;
use crate::logistics::{
    campaign::{Campaign, NameTarget, TradeStatus, SHIP_CAPACITY},
    StockItem,
};

fn status<'a>(art: &'a InterfaceArt, c: &Campaign, i: usize) -> &'a [u8] {
    match c.trade_status(i) {
        TradeStatus::Manual => art.tr("ship.manual"),
        TradeStatus::Free => art.tr("ship.idle"),
        TradeStatus::Expedition => art.tr("ship.expedition"),
        TradeStatus::Freight => art.tr("ship.freight"),
        TradeStatus::Waiting => art.tr("ship.waiting"),
        TradeStatus::Loading => art.tr("ship.loading"),
        TradeStatus::Sailing if c.manifest(i).is_empty() => art.tr("ship.empty_trip"),
        TradeStatus::Sailing => art.tr("ship.sailing"),
        TradeStatus::Paused => art.tr("ship.paused"),
        TradeStatus::Interrupted => art.tr("ship.interrupted"),
    }
}

fn destination(run: &Replay, i: usize) -> Option<Node> {
    let f = run.campaign()?.ship_port(i)?;
    run.logistics()?.building(f).map(|d| d.position)
}

fn route_status<'a>(art: &'a InterfaceArt, c: &Campaign, id: u32) -> (&'a [u8], usize, u8) {
    let mut count = 0;
    let mut waiting = true;
    for i in 0..c.ships().len() {
        if c.assigned_route(i) == Some(id) {
            count += 1;
            waiting &= matches!(
                c.trade_status(i),
                TradeStatus::Waiting | TradeStatus::Loading
            );
        }
    }
    if c.route_interrupted(id) {
        (art.tr("ship.interrupted"), count, 136)
    } else if c.trade_routes()[&id].paused {
        (art.tr("ship.paused"), count, 136)
    } else if count == 0 {
        (art.tr("trade.no_ship"), 0, 1)
    } else if waiting {
        (art.tr("ship.waiting"), count, 1)
    } else {
        (art.tr("trade.active"), count, 45)
    }
}

fn width(font: &crate::assets::Glyphs, text: &[u8]) -> i32 {
    super::settings::text_width(font, text)
}
impl Desk<'_> {
    // Fit names independently of Gold's historic width cutoff at BF (ß).
    pub(super) fn maritime_text(&mut self, text: &[u8], r: Rect, color: u8) {
        let font = &self.ui.art.font;
        let mut short = Vec::new();
        let mut shown = text;
        if width(font, text) > r.2 - 4 {
            while !shown.is_empty() && width(font, shown) + width(font, b"..") > r.2 - 4 {
                shown = &shown[..shown.len() - 1];
            }
            short.extend(shown);
            short.extend(b"..");
            shown = &short;
        }
        self.draw_caption(shown, r, false, None, Some(color), None);
    }
    pub(super) fn register_status(&mut self, win: &Window, c: &Campaign) {
        let mut text = Vec::new();
        if let Some(id) = c.assigned_route(win.page) {
            text = label(&self.ui.art, c, NameTarget::Route(id));
            text.extend(b" - ");
        }
        text.extend(status(&self.ui.art, c, win.page));
        self.maritime_text(&text, win.rect(16, 223, 220, 20), 1);
    }
    fn cargo_icon(&mut self, item: StockItem, at: Point) {
        if self.window_icons() {
            self.stock_icon(item, at);
            return;
        }
        self.installed_stock(item, at);
    }

    fn trade_symbol(
        &mut self,
        ctl: Control,
        ship: Option<usize>,
        r: Rect,
        down: bool,
        enabled: bool,
    ) -> bool {
        if !self.window_icons() {
            return false;
        }
        match (ctl, ship) {
            (Control::Adjust(up), _) => self.step_symbol(up, r, down),
            (Control::Details(next) | Control::Scroll(_, next) | Control::Partner(next), _) => {
                self.arrow_symbol(next, r, down)
            }
            (Control::Ship(j), Some(i)) => self.arrow_symbol(j > i, r, down),
            _ => return false,
        }
        if !enabled {
            self.tint(r, &self.gfx.panel_shade);
        }
        true
    }

    fn cargo_strip(&mut self, r: Rect, items: impl Iterator<Item = (StockItem, u8, bool)>) {
        let mut x = r.0;
        for (item, n, out) in items {
            if x + 40 > r.0 + r.2 {
                self.label(b"...", Rect(x, r.1, 14, r.3), true);
                break;
            }
            self.cargo_icon(item, (x + 11, r.1 + r.3 / 2));
            let amount = if n == 0 { "*".into() } else { n.to_string() };
            let text = format!("{}{amount}", if out { "-" } else { "+" });
            self.draw_caption(
                text.as_bytes(),
                Rect(x + 21, r.1, 25, r.3),
                true,
                None,
                Some(if out { 136 } else { 45 }),
                None,
            );
            x += 46;
        }
    }

    fn ship_row(&mut self, run: &Replay, r: Rect, i: usize, choice: bool) {
        let c = run.campaign().unwrap();
        let art = &self.ui.art;
        let mut name = label(art, c, NameTarget::Ship(i));
        let manifest = c.manifest(i);
        if choice {
            if let Some(id) = c.assigned_route(i) {
                name.extend(b" - ");
                name.extend(label(art, c, NameTarget::Route(id)));
            }
        }
        let mut activity = status(art, c, i).to_vec();
        let berth = || {
            let l = run.logistics()?;
            l.building(c.moored(run.network(), l, i)?)
                .map(|b| b.position)
        };
        if let Some(p) = destination(run, i).or_else(berth) {
            activity.extend(if c.ships()[i].sailing() {
                b" > "
            } else {
                b" - "
            });
            activity.extend(label(art, c, NameTarget::Harbor(p)));
        }
        let first = if choice { r.2 - 58 } else { r.2 / 2 - 24 };
        self.maritime_text(&name, r.offset(3, 2, first, 17), 1);
        self.maritime_text(
            format!("{}/40", manifest.len()).as_bytes(),
            r.offset(first + 3, 2, 50, 17),
            45,
        );
        self.maritime_text(
            &activity,
            r.offset(3, 18, if choice { r.2 - 6 } else { first + 52 }, 17),
            1,
        );
        if !choice {
            let counts = manifest
                .iter()
                .enumerate()
                .filter(|(k, item)| !manifest[..*k].contains(item))
                .map(|(_, item)| {
                    (
                        *item,
                        manifest.iter().filter(|x| *x == item).count() as u8,
                        false,
                    )
                });
            self.cargo_strip(r.offset(first + 57, 4, r.2 - first - 59, 34), counts);
        }
    }

    pub(super) fn trade(&mut self, win: &Window, e: &Editor, run: &Replay) {
        use Control::*;
        let Some(c) = run.campaign() else {
            return;
        };
        let art = &self.ui.art;
        if e.port_name {
            self.name_panel(win, e);
            return;
        }
        if let Some(v) = &e.captain {
            self.vessel(win, e, v, run, c);
            return;
        }
        let route = e.route(c);
        let Rect(x, y, w, h) = e.chart();
        let map = win.rect(x, y, w, h);
        let mid = map.center().0;
        let mut tip = Vec::new();

        if e.page == Page::Overview {
            self.sea_chart(win, e, run, map);
            let cols = e.columns();
            let start = e.detail * cols;
            let visible = e.details.len().saturating_sub(start).min(cols);
            let mut dx = mid - visible as i32 * 38;
            for &(item, n, unload, other) in e.details.iter().skip(start).take(cols) {
                let row = Rect(dx, map.1 + h + 4, 74, 30);
                self.bevel(row, 2, true, false);
                self.cargo_icon(item, (dx + 13, row.1 + 15));
                let amount = if n == 0 { "*".into() } else { n.to_string() };
                let text = match other {
                    Some(i) if unload => format!("-{amount} <{}", i + 1),
                    Some(i) => format!("+{amount} >{}", i + 1),
                    None => amount,
                };
                self.maritime_text(
                    text.as_bytes(),
                    row.offset(25, 1, 48, 28),
                    if unload { 136 } else { 45 },
                );
                dx += 76;
            }
            if e.draft.is_some() {
                tip = if e.replacing {
                    art.tr("trade.replace_port").to_vec()
                } else {
                    art.tr("trade.click_free").to_vec()
                };
            } else if let Some(i) = e.selected_ship() {
                tip = status(art, c, i).to_vec();
                if let Some(n) = destination(run, i) {
                    tip.extend(b" > ");
                    tip.extend(label(art, c, NameTarget::Harbor(n)));
                }
            }
        }
        if e.page == Page::Cargo {
            let r = route.unwrap();
            let from = &r.stops[e.side];
            let to = &r.stops[e.other];
            self.maritime_text(
                &label(art, c, NameTarget::Harbor(from.port)),
                Rect(mid - 145, win.area.1 + 27, 290, 24),
                1,
            );
            let other = art.catalog.format(
                if e.unload { "trade.from" } else { "trade.to" },
                &[("name", &label(art, c, NameTarget::Harbor(to.port)))],
            );
            self.maritime_text(&other, Rect(mid - 118, win.area.1 + 80, 236, 22), 1);
            if let Some(item) = e.item {
                self.maritime_text(
                    &art.labels[&Select(item).tip()],
                    Rect(mid + 5, win.area.1 + 165, 140, 24),
                    1,
                );
                let text = match e.limit(item) {
                    None => "-".into(),
                    Some(0) => "*".into(),
                    Some(n) => n.to_string(),
                };
                self.label(
                    text.as_bytes(),
                    Rect(mid + 36, win.area.1 + 192, 78, 24),
                    false,
                );
            }
            self.maritime_text(art.tr("trade.legend"), win.rect(x, 399, w, 24), 1);
        }
        if e.page == Page::Delete {
            self.maritime_text(
                &label(art, c, NameTarget::Route(e.id.unwrap())),
                win.rect(x, 172, w, 26),
                1,
            );
        }
        if e.page == Page::Ships {
            self.maritime_text(
                &label(art, c, NameTarget::Route(e.id.unwrap())),
                win.rect(x + 27, 28, w - 54, 22),
                1,
            );
            if let Some(old) = e
                .selected_ship()
                .and_then(|i| c.assigned_route(i))
                .filter(|&id| Some(id) != e.id)
            {
                let text = art.catalog.format(
                    "trade.replaces",
                    &[("name", &label(art, c, NameTarget::Route(old)))],
                );
                self.maritime_text(&text, win.rect(x, win.height - 89, w, 22), 136);
            }
        }
        win.buttons(art, |part, r, _, _| {
            let Part::Route(ctl) = part else {
                return;
            };
            let enabled = e.enabled(run, ctl);
            let (down, over) = self.ui.desktop.state(View::Trade, part);
            let down = down && enabled;
            if matches!(ctl, SaveName | CancelName | ResetName) {
                return;
            }
            if over {
                tip = match ctl {
                    Harbor(n) => {
                        let mut t = label(art, c, NameTarget::Harbor(n));
                        if e.ports.contains(&(n, false)) {
                            t = art.catalog.format("common.unreachable", &[("name", &t)]);
                        }
                        t
                    }
                    Route(id) => label(art, c, NameTarget::Route(id)),
                    Stop(i) => label(art, c, NameTarget::Harbor(route.unwrap().stops[i].port)),
                    Vessel(i) | Ship(i) | Choose(i) => label(art, c, NameTarget::Ship(i)),
                    NameRoute => art.tr("trade.rename").to_vec(),
                    Rename => art.tr("common.change_name").to_vec(),
                    Add => art.tr("trade.choose_port").to_vec(),
                    Release => art.tr("ship.free").to_vec(),
                    Select(_) if !enabled => art.tr("trade.no_space").to_vec(),
                    Select(_) | Focus(_) => art.labels[&ctl.tip()].clone(),
                    _ => std::mem::take(&mut tip),
                };
            }
            match ctl {
                Harbor(_) | Vessel(_) => {
                    if over {
                        self.tint(r, &self.gfx.highlight);
                    }
                    return;
                }
                Select(item) => {
                    let (x, y) = r.center();
                    self.slot(2298, (x, y));
                    let value = e.limit(item);
                    let active = value.is_some() ^ down;
                    if active {
                        self.selected_button(r, over && enabled);
                    }
                    self.cargo_icon(item, (x, y));
                    if over && enabled {
                        self.tint(r, &self.gfx.highlight);
                    }
                    if !active || !enabled {
                        self.tint(r, &self.gfx.panel_shade);
                    }
                    self.slot(2299, (x, y + 18));
                    let (text, color) = match value {
                        Some(0) => ("*".to_string(), 45),
                        Some(n) => (n.to_string(), 1),
                        None => ("-".to_string(), 136),
                    };
                    self.draw_caption(
                        text.as_bytes(),
                        r.offset(0, 26, 28, 14),
                        false,
                        None,
                        Some(color),
                        None,
                    );
                    return;
                }
                Focus(item) => {
                    if e.item == Some(item) || over {
                        self.tint(r, &self.gfx.highlight);
                    }
                    return;
                }
                _ => {}
            }
            let active = match ctl {
                Route(id) => e.id == Some(id),
                Stop(i) => i == e.side,
                Ship(i) | Choose(i) => e.selected_ship() == Some(i),
                Maximum(n) => e.item.and_then(|i| e.limit(i)) == Some(n),
                Wait(full) => route.is_some_and(|r| r.stops[e.side].wait == full),
                Unload(out) => out == e.unload,
                Replace => e.replacing,
                _ => false,
            };
            self.bevel(
                r,
                if ctl == Confirm {
                    1
                } else if active {
                    2
                } else {
                    0
                },
                down,
                over && enabled,
            );
            match ctl {
                Route(id) => {
                    let (state, count, color) = route_status(art, c, id);
                    let stops = c.trade_routes()[&id].stops.len();
                    self.maritime_text(
                        &label(art, c, NameTarget::Route(id)),
                        r.offset(2, 1, r.2 - 198, 19),
                        1,
                    );
                    self.maritime_text(state, r.offset(r.2 - 195, 1, 112, 19), color);
                    self.maritime_text(
                        &art.catalog.format(
                            "trade.summary",
                            &[
                                ("ships", count.to_string().as_bytes()),
                                ("ports", stops.to_string().as_bytes()),
                            ],
                        ),
                        r.offset(r.2 - 82, 1, 80, 19),
                        1,
                    );
                    return;
                }
                Stop(i) => {
                    let plan = route.unwrap();
                    let s = &plan.stops[i];
                    let mut name = format!("{}. ", i + 1).into_bytes();
                    name.extend(label(art, c, NameTarget::Harbor(s.port)));
                    self.maritime_text(&name, r.offset(3, 2, 126, 17), 1);
                    let policy: &[u8] = if s.wait {
                        art.tr("trade.full")
                    } else {
                        art.tr("trade.available")
                    };
                    self.draw_caption(policy, r.offset(3, 20, 126, 16), true, None, Some(45), None);
                    let unloads = plan
                        .stops
                        .iter()
                        .flat_map(|other| &other.loads)
                        .filter(|r| r.to == s.id)
                        .map(|r| (r.item, r.limit, true));
                    let loads = s.loads.iter().map(|r| (r.item, r.limit, false));
                    self.cargo_strip(r.offset(132, 1, r.2 - 136, 36), unloads.chain(loads));
                    return;
                }
                Ship(i) | Choose(i) => {
                    self.ship_row(run, r, i, matches!(ctl, Choose(_)));
                    return;
                }
                _ => {}
            }
            if self.trade_symbol(ctl, None, r, down, enabled) {
                return;
            }
            let dynamic;
            let text: &[u8] = match ctl {
                New => art.tr("trade.new"),
                Edit => art.tr("trade.edit"),
                Pause if route.is_some_and(|r| r.paused) => art.tr("trade.resume"),
                Pause => art.tr("trade.pause"),
                Remove => art.tr("trade.remove"),
                Confirm => art.tr("trade.delete"),
                Apply => art.tr("common.apply"),
                Back => art.tr("common.cancel"),
                Add => art.tr("trade.add_port"),
                Assign => art.tr("trade.add_ship"),
                Release => art.tr("trade.release"),
                Cargo => art.tr("ship.hold"),
                AcceptShip
                    if e.selected_ship()
                        .and_then(|i| c.assigned_route(i))
                        .is_some() =>
                {
                    art.tr("trade.reassign")
                }
                AcceptShip => art.tr("trade.assign"),
                Details(true) | Scroll(_, true) | Partner(true) => b">",
                Details(false) | Scroll(_, false) | Partner(false) => b"<",
                Move(true) => art.tr("trade.up"),
                Move(false) => art.tr("trade.down"),
                Replace => art.tr("trade.replace"),
                Drop => art.tr("trade.drop"),
                NameRoute if e.draft.is_some() => {
                    dynamic = e
                        .name
                        .clone()
                        .unwrap_or_else(|| label(art, c, NameTarget::Route(e.id.unwrap())));
                    &dynamic
                }
                NameRoute => art.tr("common.rename"),
                Rename => {
                    dynamic = e
                        .focus
                        .map_or_else(|| art.tr("trade.choose").to_vec(), |t| label(art, c, t));
                    &dynamic
                }
                Register => art.tr("ship.register"),
                Zoom if e.map.region.is_some() => art.tr("map.all"),
                Zoom => art.tr("map.fleet"),
                Locate => art.tr("map.center"),
                Workers if e.workers => art.tr("ship.wares"),
                Workers => art.tr("ship.jobs"),
                AllGoods => art.tr("trade.all_goods"),
                Adjust(true) => b"+",
                Adjust(false) => b"-",
                Maximum(0) => art.tr("trade.unlimited"),
                Maximum(n) => {
                    dynamic = n.to_string().into_bytes();
                    &dynamic
                }
                Unload(true) => art.tr("trade.unload"),
                Unload(false) => art.tr("trade.load"),
                Done => art.tr("trade.to_map"),
                Wait(full) => {
                    let text = art.tr(if full {
                        "trade.wait_full"
                    } else {
                        "trade.take_available"
                    });
                    self.button_label(text, r, down);
                    return;
                }
                _ => return,
            };
            if ctl == Rename {
                self.maritime_text(text, r, if down { 3 } else { 1 });
            } else {
                self.button_label(text, r, down);
            }
            if !enabled {
                self.tint(r, &self.gfx.panel_shade);
            }
        });
        self.name_panel(win, e);
        if e.paused {
            tip = art.tr("common.pause").to_vec();
        }
        if e.rejected {
            tip = art.tr("trade.rejected").to_vec();
        }
        let offset = if e.page == Page::Overview && e.selected_ship().is_some() && e.draft.is_none()
        {
            140
        } else {
            0
        };
        if !tip.is_empty() {
            self.maritime_text(
                &tip,
                win.rect(
                    x + offset,
                    win.height - 51,
                    w - offset - if e.page == Page::Overview { 120 } else { 0 },
                    18,
                ),
                1,
            );
        }
    }
    fn name_panel(&mut self, win: &Window, e: &Editor) {
        use Control::*;
        if let Some(n) = &e.naming {
            let art = &self.ui.art;
            let (x, y) = e.name_center();
            let panel = win.rect(x - 141, y, 282, 123);
            let mid = panel.center().0;
            if !e.port_name {
                self.frame(panel, P::Pattern);
                let r = panel.offset(36, 1, 210, 20);
                if self.skin().is_some() {
                    self.title(art.tr("common.change_name"), r, P::ActiveTitle);
                } else {
                    self.label(art.tr("common.change_name"), r, false);
                }
            }
            let field = panel.offset(14, 32, 254, 36);
            self.bevel(field, 2, true, n.selected);
            self.maritime_text(&n.text, field, 1);
            let cursor =
                mid - width(&art.font, &n.text) / 2 + width(&art.font, &n.text[..n.cursor]);
            // Gold has no vertical-bar glyph. Keep the caret inside the text field.
            let col = cursor.clamp(field.0 + 3, field.0 + field.2 - 4);
            for y in field.1 + 12..field.1 + 24 {
                if self.dst.size.contains((col, y)) {
                    let i = y as usize * self.dst.stride() + col as usize;
                    self.dst[i] = 1;
                    self.dst.cover_solid(i, 1);
                }
            }
            win.buttons(art, |part, r, _, _| {
                let Part::Route(ctl @ (SaveName | CancelName | ResetName)) = part else {
                    return;
                };
                let (down, over) = self.ui.desktop.state(win.view, part);
                self.bevel(r, 0, down, over);
                self.label(
                    if ctl == SaveName {
                        art.tr("common.apply")
                    } else if ctl == ResetName {
                        art.tr("common.standard")
                    } else {
                        art.tr("common.cancel")
                    },
                    r,
                    false,
                );
            });
        }
    }
}
mod chart;
mod vessel;
