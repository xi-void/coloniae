//! Route controls use the installed inventory slots, window skin and fonts.
//! The authored captions below use the same DOS encoding as ONGAME.GER.
use super::super::{
    settings::Window,
    trade::{Control, Editor, Page},
};
use super::*;
use crate::logistics::{
    campaign::{Campaign, TradeStatus, SHIP_CAPACITY},
    StockItem,
};

pub(super) fn ship_name(art: &InterfaceArt, index: usize) -> Vec<u8> {
    let mut name = art.labels[&(65536 + 200 + if index < 39 { index } else { 0 })].clone();
    if index >= 39 {
        name.extend(format!(" {}", index - 37).bytes())
    }
    name
}

fn status(c: &Campaign, i: usize) -> Vec<u8> {
    let mut text = c
        .assigned_route(i)
        .map_or_else(Vec::new, |id| format!("Route {id} - ").into_bytes());
    text.extend_from_slice(match c.trade_status(i) {
        TradeStatus::Free => b"Frei",
        TradeStatus::Expedition => b"Expedition",
        TradeStatus::Freight => b"Warentransport",
        TradeStatus::Waiting => b"Wartet",
        TradeStatus::Loading => b"Beladung",
        TradeStatus::Sailing => b"Unterwegs",
        TradeStatus::Paused => b"Angehalten",
        TradeStatus::Interrupted => b"Unterbrochen",
    });
    text
}

fn point(n: Node) -> String {
    format!("({},{})", n.x, n.y)
}

impl Desk<'_> {
    pub(super) fn register_status(&mut self, win: &Window, c: &Campaign, count: usize) {
        self.label(&status(c, win.page), win.rect(16, 223, 220, 20), false);
        self.label(
            format!("Ladung {count}/{SHIP_CAPACITY}").as_bytes(),
            win.rect(146, 246, 94, 26),
            false,
        );
    }

    pub(super) fn trade(&mut self, win: &Window, e: &Editor, run: &Replay) {
        use Control::*;
        let Some(c) = run.campaign() else { return };
        let art = &self.ui.art;
        let rect = |x, y, w, h| win.rect(x, y, w, h);
        let route = e.route(c);
        let leg = e.leg(c);
        let ship = e.ship < c.ships().len();
        let assignment = ship.then(|| c.assigned_route(e.ship)).flatten();
        let highlight = |control| match control {
            Leg(i) => e.page == Page::Cargo(i),
            Wait(full) => leg.is_some_and(|l| l.wait == full),
            AllGoods => leg.is_some_and(Editor::all_goods),
            Maximum(limit) => leg.and_then(|l| l.limit(e.item?)) == Some(limit),
            _ => false,
        };
        let mut tip: Option<&[u8]> = None;
        win.buttons(art, |part, r, _, _| {
            let Part::Route(control) = part else { return };
            let enabled = e.enabled(run, control);
            let (down, over) = self.ui.desktop.state(View::Trade, part);
            let selected = highlight(control);
            if over {
                tip = match control {
                    Remove => Some(b"Route l\x94schen"),
                    Register => Some(b"Schiffsregister"),
                    Port(_) => Some(b"Hafen zeigen"),
                    Focus(_) => Some(b"Menge einstellen"),
                    Select(_) if !enabled => Some(b"Kein Platz mehr"),
                    Select(_) => Some(&art.labels[&control.tip()]),
                    _ => None,
                };
            }
            if let Select(item) = control {
                let (x, y) = r.center();
                let slot = match item {
                    StockItem::Ware(m) => art.wares[m as usize],
                    StockItem::Worker(j) => {
                        art.jobs.iter().find(|&&(k, _)| k == j as usize).unwrap().1
                    }
                };
                self.slot(2298, (x, y));
                let value = leg.and_then(|l| l.limit(item));
                // Preview the toggle while pressed. Keep the amount and
                // the manifest unchanged until the command takes effect.
                let active = value.is_some() ^ (down && enabled);
                if active {
                    self.selected_button(r);
                }
                self.slot(slot, (x, y));
                if over && enabled {
                    self.tint(r, &self.gfx.highlight);
                }
                if !active {
                    self.tint(r, &self.gfx.panel_shade)
                }
                if !enabled {
                    self.tint(r, &self.gfx.panel_shade)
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
            if let Focus(item) = control {
                if e.item == Some(item) || over {
                    self.tint(r, &self.gfx.highlight);
                }
                return;
            }
            let pressed = down && enabled;
            self.bevel(r, usize::from(control == Confirm), pressed, over && enabled);
            if selected {
                self.selected_button(r);
            }
            let icon = match control {
                Browse(false) | Cycle(_, false) | Ship(false) => Some(85),
                Browse(true) | Cycle(_, true) | Ship(true) => Some(86),
                Remove => Some(5),
                Adjust(false) => Some(121),
                Adjust(true) => Some(120),
                _ => None,
            };
            if let Some(id) = icon {
                self.sprite(&art.icons[&id], r.center());
            } else if let Wait(full) = control {
                let lines: [&[u8]; 2] = if full {
                    [b"Auf volle Ladung", b"warten"]
                } else {
                    [b"Verf\x81gbare Waren", b"laden"]
                };
                for (line, dy) in lines.into_iter().zip([1, 14]) {
                    let area = r.offset(4, dy, r.2 - 8, 14);
                    debug_assert!(settings::text_width(&art.font, line) <= area.2);
                    self.button_label(line, area, pressed);
                }
            } else {
                let mut label;
                let text: &[u8] = match control {
                    Port(i) => {
                        label = match e.port(c, i) {
                            Some(p) => format!("{} {}", if i == 0 { "A" } else { "B" }, point(p))
                                .into_bytes(),
                            None => b"-".to_vec(),
                        };
                        &label
                    }
                    Register if ship => {
                        label = ship_name(art, e.ship);
                        label.extend(format!("   {}/{}", e.ship + 1, c.ships().len()).bytes());
                        &label
                    }
                    Register => &art.labels[&533],
                    New => b"Neue Handelsroute",
                    Edit => b"H\x84fen \x84ndern",
                    Apply if e.page == (Page::Ports { new: true }) => b"Route anlegen",
                    Apply => b"\x9abernehmen",
                    Confirm => b"Route l\x94schen",
                    Back if matches!(e.page, Page::Cargo(_)) => b"Handelsrouten",
                    Back => b"Abbrechen",
                    Assign if assignment.is_some() && e.id != assignment => b"Neu zuweisen",
                    Assign => b"Schiff zuweisen",
                    Release => b"Schiff freigeben",
                    Leg(i) => {
                        label = if i == 0 {
                            b"Hinreise".to_vec()
                        } else {
                            b"R\x81ckreise".to_vec()
                        };
                        if let Some(r) = route {
                            let cap = r.legs[usize::from(i)].capacity();
                            // A leg is an upper bound. Only the ship knows
                            // the actual number of people and wares aboard.
                            if cap == 0 {
                                label.extend_from_slice(b"  leer");
                            } else {
                                label.extend(format!("  bis {cap}").bytes());
                            }
                        }
                        &label
                    }
                    Pause if route.is_some_and(|r| r.paused) => b"Fortsetzen",
                    Pause => b"Anhalten",
                    Maximum(0) => b"Unbegrenzt",
                    Maximum(n) => {
                        label = n.to_string().into_bytes();
                        &label
                    }
                    AllGoods => b"Alle Waren",
                    Workers => {
                        self.sprite(&art.icons[&66], (r.0 + 20, r.1 + 15));
                        if e.workers {
                            b"Waren"
                        } else {
                            b"Berufe"
                        }
                    }
                    _ => unreachable!(),
                };
                let area = if control == Workers {
                    r.offset(32, 0, r.2 - 36, r.3)
                } else {
                    r
                };
                if settings::text_width(&art.font, text) > area.2 - 6 {
                    self.label(text, area, true);
                } else {
                    self.button_label(text, area, pressed);
                }
            }
            if !enabled && !selected {
                self.tint(r, &self.gfx.panel_shade);
            }
        });
        match e.page {
            Page::Overview => {
                if let (Some(id), Some(route)) = (e.id, route) {
                    let count = (0..c.ships().len())
                        .filter(|&i| c.assigned_route(i) == e.id)
                        .count();
                    let state = if route.paused {
                        "Angehalten"
                    } else if route
                        .ports
                        .iter()
                        .any(|&p| run.logistics().unwrap().depot_at(p).is_none())
                    {
                        "Unterbrochen"
                    } else {
                        "Aktiv"
                    };
                    let ships = if count == 1 { "Schiff" } else { "Schiffe" };
                    self.label(
                        format!("Route {id} - {state} - {count} {ships}").as_bytes(),
                        rect(46, 26, 232, 24),
                        false,
                    );
                } else {
                    self.label(b"Keine Handelsroute", rect(46, 26, 232, 24), false);
                }
                if ship {
                    self.label(&status(c, e.ship), rect(16, 201, 187, 24), false);
                    let count = c.manifest(e.ship).len();
                    self.label(
                        format!("Ladung {count}/{SHIP_CAPACITY}").as_bytes(),
                        rect(204, 201, 104, 24),
                        false,
                    );
                }
                if let Some(text) = tip {
                    self.label(text, rect(16, 265, 292, 16), false);
                }
            }
            Page::Ports { .. } => {
                self.label(b"Abfahrtshafen", rect(16, 23, 292, 18), false);
                self.label(b"Zielhafen", rect(16, 77, 292, 18), false);
                let text: &[u8] = if e.ports[0].is_none() {
                    b"Kein Hafen"
                } else if !e.enabled(run, Apply) {
                    if matches!(e.page, Page::Ports { new: false }) && e.ports[1].is_some() {
                        b"Route nicht erreichbar"
                    } else {
                        b"Kein erreichbarer Zielhafen"
                    }
                } else {
                    tip.unwrap_or(b"")
                };
                self.label(text, rect(16, 128, 292, 22), false);
            }
            Page::Delete => {
                if let (Some(id), Some(route)) = (e.id, route) {
                    self.label(
                        format!(
                            "Route {id}   {} - {}",
                            point(route.ports[0]),
                            point(route.ports[1])
                        )
                        .as_bytes(),
                        rect(16, 34, 292, 26),
                        false,
                    );
                }
            }
            Page::Cargo(i) => {
                if let Some(r) = route {
                    let from = point(r.ports[usize::from(i)]);
                    let to = point(r.ports[1 - usize::from(i)]);
                    self.label(
                        format!("{from} > {to}").as_bytes(),
                        rect(168, 274, 140, 20),
                        false,
                    );
                }
                if let Some(item) = e.item {
                    self.label(
                        &art.labels[&Focus(item).tip()],
                        rect(168, 132, 140, 22),
                        false,
                    );
                    self.label(b"H\x94chstmenge", rect(168, 155, 140, 20), false);
                } else {
                    self.label(b"Ladung ausw\x84hlen", rect(168, 140, 140, 28), false);
                }
                let value = match leg.and_then(|l| l.limit(e.item?)) {
                    Some(0) => "*".to_string(),
                    Some(n) => n.to_string(),
                    None => "-".to_string(),
                };
                let value_area = rect(201, 181, 74, 26);
                self.tint(value_area, &self.gfx.panel_shade);
                self.label(value.as_bytes(), value_area, false);
                self.label(b"* Unbegrenzt", rect(168, 298, 140, 18), false);
                self.label(b"- Nicht laden", rect(168, 317, 140, 18), false);
                self.label(tip.unwrap_or(b""), rect(164, 378, 144, 28), false);
            }
        }
    }
}
