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

fn status(c: &Campaign, i: usize) -> &'static [u8] {
    match c.trade_status(i) {
        TradeStatus::Manual => b"Handbetrieb",
        TradeStatus::Free => b"Nicht zugewiesen",
        TradeStatus::Expedition => b"Expedition",
        TradeStatus::Freight => b"Warentransport",
        TradeStatus::Waiting => b"Wartet auf Waren",
        TradeStatus::Loading => b"Wartet auf volle Ladung",
        TradeStatus::Sailing if c.manifest(i).is_empty() => b"Leerfahrt",
        TradeStatus::Sailing => b"Unterwegs",
        TradeStatus::Paused => b"Angehalten",
        TradeStatus::Interrupted => b"Unterbrochen",
    }
}

fn destination(run: &Replay, i: usize) -> Option<Node> {
    let f = run.campaign()?.ship_port(i)?;
    run.logistics()?.building(f).map(|d| d.position)
}

fn route_status(c: &Campaign, id: u32) -> (&'static [u8], usize, u8) {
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
        (b"Unterbrochen", count, 136)
    } else if c.trade_routes()[&id].paused {
        (b"Angehalten", count, 136)
    } else if count == 0 {
        (b"Kein Schiff", 0, 1)
    } else if waiting {
        (b"Wartet auf Waren", count, 1)
    } else {
        (b"Aktiv", count, 45)
    }
}

fn width(font: &crate::assets::Glyphs, text: &[u8]) -> i32 {
    text.iter()
        .filter_map(|&b| font.get(b.checked_sub(32)? as usize)?.as_ref().map(|g| g.0))
        .sum()
}
impl Desk<'_> {
    // Fit names independently of Gold's historic width cutoff at BF (ß).
    pub(super) fn maritime_text(&mut self, text: &[u8], r: Rect, color: u8) {
        let mut font = &self.ui.art.font;
        if width(font, text) > r.2 - 4 {
            font = &self.ui.art.numbers;
        }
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
        let small = std::ptr::eq(font, &self.ui.art.numbers);
        let right = r.0 + (r.2 + width(font, shown)) / 2;
        let y = r.1 + (r.3 - if small { 9 } else { 11 }) / 2 + 1;
        // The native printer positions from the supplied right edge.
        self.caption(
            shown,
            r,
            small,
            Some((
                right - width(font, shown) + settings::text_width(font, shown),
                y,
                color,
            )),
        );
    }
    pub(super) fn register_status(&mut self, win: &Window, c: &Campaign) {
        let mut text = Vec::new();
        if let Some(id) = c.assigned_route(win.page) {
            text = label(&self.ui.art, c, NameTarget::Route(id));
            text.extend(b" - ");
        }
        text.extend(status(c, win.page));
        self.maritime_text(&text, win.rect(16, 223, 220, 20), 1);
    }
    fn cargo_icon(&mut self, item: StockItem, at: Point) {
        let art = &self.ui.art;
        let slot = match item {
            StockItem::Ware(m) => art.wares[m as usize],
            StockItem::Worker(j) => art.jobs.iter().find(|&&(k, _)| k == j as usize).unwrap().1,
        };
        self.slot(slot, at);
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
        let mut activity = status(c, i).to_vec();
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
                    b"Ersatzhafen auf Karte w\x84hlen".to_vec()
                } else {
                    b"Freien Hafen anklicken".to_vec()
                };
            } else if let Some(i) = e.selected_ship() {
                tip = status(c, i).to_vec();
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
            let mut other = if e.unload {
                b"Aus ".to_vec()
            } else {
                b"Nach ".to_vec()
            };
            other.extend(label(art, c, NameTarget::Harbor(to.port)));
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
            self.maritime_text(
                b"* Unbegrenzt       - Keine Ladung",
                win.rect(x, 399, w, 24),
                1,
            );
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
                let mut text = b"Ersetzt ".to_vec();
                text.extend(label(art, c, NameTarget::Route(old)));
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
                            t.extend(b" - nicht erreichbar");
                        }
                        t
                    }
                    Route(id) => label(art, c, NameTarget::Route(id)),
                    Stop(i) => label(art, c, NameTarget::Harbor(route.unwrap().stops[i].port)),
                    Vessel(i) | Ship(i) | Choose(i) => label(art, c, NameTarget::Ship(i)),
                    NameRoute => b"Route umbenennen".to_vec(),
                    Rename => b"Name \x84ndern".to_vec(),
                    Add => b"Hafen auf der Karte w\x84hlen".to_vec(),
                    Release => b"Schiff freigeben".to_vec(),
                    Select(_) if !enabled => b"Laderaum zu klein".to_vec(),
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
                        self.selected_button(r);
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
                    let (state, count, color) = route_status(c, id);
                    let stops = c.trade_routes()[&id].stops.len();
                    self.maritime_text(
                        &label(art, c, NameTarget::Route(id)),
                        r.offset(2, 1, r.2 - 198, 19),
                        1,
                    );
                    self.maritime_text(state, r.offset(r.2 - 195, 1, 112, 19), color);
                    self.maritime_text(
                        format!("{count} S   {stops} H").as_bytes(),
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
                        b"Volle Ladung"
                    } else {
                        b"Verf\x81gbar"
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
            let dynamic;
            let text: &[u8] = match ctl {
                New => b"Neue Handelsroute",
                Edit => b"Bearbeiten",
                Pause if route.is_some_and(|r| r.paused) => b"Fortsetzen",
                Pause => b"Anhalten",
                Remove => b"L\x94schen",
                Confirm => b"Route l\x94schen",
                Apply => b"\x9abernehmen",
                Back => b"Abbrechen",
                Add => b"Hafen hinzuf\x81gen",
                Assign => b"Schiff hinzuf\x81gen",
                Release => b"Freigeben",
                Cargo => b"Ladung",
                AcceptShip
                    if e.selected_ship()
                        .and_then(|i| c.assigned_route(i))
                        .is_some() =>
                {
                    b"Neu zuweisen"
                }
                AcceptShip => b"Schiff zuweisen",
                Details(true) | Scroll(_, true) | Partner(true) => b">",
                Details(false) | Scroll(_, false) | Partner(false) => b"<",
                Move(true) => b"Hoch",
                Move(false) => b"Runter",
                Replace => b"Ersetzen",
                Drop => b"Entfernen",
                NameRoute if e.draft.is_some() => {
                    dynamic = e
                        .name
                        .clone()
                        .unwrap_or_else(|| label(art, c, NameTarget::Route(e.id.unwrap())));
                    &dynamic
                }
                NameRoute => b"Umbenennen",
                Rename => {
                    dynamic = e.focus.map_or_else(
                        || b"Hafen oder Schiff w\x84hlen".to_vec(),
                        |t| label(art, c, t),
                    );
                    &dynamic
                }
                Register => b"Schiffsregister",
                Zoom if e.map.region.is_some() => b"Ganze Karte",
                Zoom => b"Flotte zeigen",
                Locate => b"Karte zentrieren",
                Workers if e.workers => b"Waren",
                Workers => b"Berufe",
                AllGoods => b"Alle Waren",
                Adjust(true) => b"+",
                Adjust(false) => b"-",
                Maximum(0) => b"Unbegrenzt",
                Maximum(n) => {
                    dynamic = n.to_string().into_bytes();
                    &dynamic
                }
                Unload(true) => b"- Entladen",
                Unload(false) => b"+ Beladen",
                Done => b"Zur Karte",
                Wait(full) => {
                    let lines: [&[u8]; 2] = if full {
                        [b"Auf volle Ladung", b"warten"]
                    } else {
                        [b"Verf\x81gbare Waren", b"laden"]
                    };
                    for (dy, line) in [3, 16].into_iter().zip(lines) {
                        self.label(line, r.offset(2, dy, r.2 - 4, 14), false);
                    }
                    return;
                }
                _ => return,
            };
            if matches!(ctl, Edit | Pause | Remove) || ctl == NameRoute && e.draft.is_none() {
                self.button_label(text, r, down);
            } else {
                self.maritime_text(text, r, if down { 3 } else { 1 });
            }
            if !enabled {
                self.tint(r, &self.gfx.panel_shade);
            }
        });
        self.name_panel(win, e);
        if e.paused {
            tip = b"Pause - P zum Fortsetzen".to_vec();
        }
        if e.rejected {
            tip = b"Route ge\x84ndert - H\x84fen pr\x81fen".to_vec();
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
                self.frame(panel, "patter01");
                self.label(b"Name \x84ndern", panel.offset(36, 1, 210, 20), false);
            }
            let field = panel.offset(14, 32, 254, 36);
            self.bevel(field, 2, true, n.selected);
            self.maritime_text(&n.text, field, 1);
            let cursor =
                mid - width(&art.font, &n.text) / 2 + width(&art.font, &n.text[..n.cursor]);
            self.label(b"|", Rect(cursor - 3, field.1, 7, 36), false);
            win.buttons(art, |part, r, _, _| {
                let Part::Route(ctl @ (SaveName | CancelName | ResetName)) = part else {
                    return;
                };
                let (down, over) = self.ui.desktop.state(win.view, part);
                self.bevel(r, 0, down, over);
                self.label(
                    if ctl == SaveName {
                        b"\x9abernehmen"
                    } else if ctl == ResetName {
                        b"Standard"
                    } else {
                        b"Abbrechen"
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
