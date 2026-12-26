use super::*;
use Control::*;
use ShipPage::*;

impl Desk<'_> {
    pub(super) fn vessel(
        &mut self,
        win: &Window,
        e: &Editor,
        v: &Captain,
        run: &Replay,
        c: &Campaign,
    ) {
        let art = &self.ui.art;
        let l = run.logistics().unwrap();
        let ship = v.ship;
        let rect = |x, y, w, h| win.rect(x, y, w, h);
        let port = |f| {
            l.building(f)
                .map(|b| label(art, c, NameTarget::Harbor(b.position)))
        };
        let name = || label(art, c, NameTarget::Ship(ship));
        let capacity = format!(
            "{}/{}     {} frei",
            v.used,
            SHIP_CAPACITY,
            SHIP_CAPACITY.saturating_sub(v.used)
        );
        let mut tip = Vec::new();
        match v.page {
            Deck => {
                let panel = rect(65, 52, 230, 162);
                self.sprite(&art.sprites["iobob_00"], panel.center());
                // Between the activity line and the port name.
                self.ship_portrait(panel.offset(0, 35, panel.2, 81));
                self.maritime_text(status(c, ship), panel.offset(15, 18, 200, 17), 26);
                if let Some(p) = destination(run, ship)
                    .map(|p| label(art, c, NameTarget::Harbor(p)))
                    .or_else(|| v.dock.and_then(port))
                {
                    let mut line = if c.ships()[ship].sailing() {
                        b"> ".to_vec()
                    } else {
                        Vec::new()
                    };
                    line.extend(p);
                    self.maritime_text(&line, panel.offset(15, 116, 200, 19), 26);
                }
                self.maritime_text(
                    format!("{}/{}", ship + 1, c.ships().len()).as_bytes(),
                    rect(14, 65, 50, 21),
                    1,
                );
                self.maritime_text(
                    format!("{}/40", v.used).as_bytes(),
                    rect(296, 65, 50, 21),
                    45,
                );
                if let Some(id) = c.assigned_route(ship) {
                    tip = label(art, c, NameTarget::Route(id));
                } else if c.manual_target(ship).is_some() {
                    tip = if c.automatic_unload(ship) {
                        b"Automatisch entladen".to_vec()
                    } else {
                        b"Ladung behalten".to_vec()
                    };
                } else if c.manual_ship(ship) && c.trade_status(ship) == TradeStatus::Interrupted {
                    tip = b"Auftrag unterbrochen - Ladung pr\x81fen".to_vec();
                } else {
                    tip = capacity.into_bytes();
                }
                let x = 180 - v.hold.len().min(7) as i32 * 23;
                self.cargo_strip(
                    rect(x, 215, 345 - x, 36),
                    v.hold.iter().map(|&(item, n)| (item, n, false)),
                );
                if v.hold.is_empty() {
                    self.maritime_text(b"Keine Ladung", rect(16, 216, 328, 32), 1);
                }
            }
            Pick | Routes => {
                let title = if v.page == Pick {
                    v.source
                        .and_then(port)
                        .unwrap_or_else(|| b"Hafen verloren".to_vec())
                } else {
                    name()
                };
                self.maritime_text(&title, rect(45, 28, 270, 24), 1);
                if v.page == Pick && !e.enabled(run, Choose(ship)) {
                    tip = b"Kein Schiff ausgew\x84hlt".to_vec();
                } else if v.page == Pick && v.source != v.dock {
                    tip = b"Schiff zum Hafen rufen".to_vec();
                }
            }
            Source | Map => {
                let Rect(x, y, w, h) = e.chart();
                self.sea_chart(win, e, run, rect(x, y, w, h));
                self.maritime_text(&name(), rect(16, 26, 208, 23), 1);
                let target = v
                    .target
                    .and_then(port)
                    .unwrap_or_else(|| b"Hafen auf der Karte w\x84hlen".to_vec());
                self.maritime_text(&target, rect(16, 295, 328, 27), 45);
                tip = format!("Ladung {}/40", v.used + v.amount()).into_bytes();
            }
            Hold => {
                self.maritime_text(&name(), rect(16, 27, 328, 23), 1);
                self.maritime_text(capacity.as_bytes(), rect(16, 51, 328, 22), 45);
                for (j, &(item, n)) in v.hold.iter().enumerate() {
                    let cols = (v.hold.len() - j / 8 * 8).min(8) as i32;
                    let cell = rect(
                        180 - cols * 20 + (j as i32 % 8) * 40,
                        87 + (j as i32 / 8) * 53,
                        38,
                        51,
                    );
                    self.bevel(cell, 2, true, false);
                    self.cargo_icon(item, cell.offset(0, 0, 38, 30).center());
                    self.maritime_text(n.to_string().as_bytes(), cell.offset(0, 30, 38, 18), 1);
                    if self.ui.mouse.is_some_and(|p| cell.contains(p)) {
                        tip = art.labels[&Select(item).tip()].clone();
                    }
                }
                if v.used == 0 {
                    self.maritime_text(b"Keine Ladung", rect(16, 168, 328, 25), 1);
                }
            }
            Load | Discharge => {
                let title = v
                    .dock
                    .and_then(port)
                    .unwrap_or_else(|| b"Hafen verloren".to_vec());
                self.maritime_text(&title, rect(16, 27, 328, 21), 1);
                self.maritime_text(&name(), rect(16, 49, 328, 21), 45);
                if let Some(item) = e.item {
                    self.maritime_text(
                        &art.labels[&Select(item).tip()],
                        rect(172, 103, 170, 22),
                        1,
                    );
                    self.maritime_text(
                        format!("An Bord  {}", v.aboard(item)).as_bytes(),
                        rect(172, 126, 170, 21),
                        1,
                    );
                    self.maritime_text(
                        &[
                            b"Verf\x81gbar  ".as_slice(),
                            v.available(item).to_string().as_bytes(),
                        ]
                        .concat(),
                        rect(172, 148, 170, 21),
                        1,
                    );
                    self.maritime_text(
                        v.selected(item).to_string().as_bytes(),
                        rect(207, 176, 100, 25),
                        45,
                    );
                } else {
                    self.maritime_text(b"Ladung ausw\x84hlen", rect(172, 125, 170, 23), 1);
                }
                self.maritime_text(
                    format!("An Bord  {}/40", v.used).as_bytes(),
                    rect(172, 313, 170, 19),
                    1,
                );
                let total = if v.page == Discharge {
                    v.remaining()
                } else {
                    v.used + v.amount()
                };
                self.maritime_text(
                    format!(
                        "{} {}   >  {total}/40",
                        if v.page == Discharge { "-" } else { "+" },
                        v.amount()
                    )
                    .as_bytes(),
                    rect(172, 333, 170, 20),
                    45,
                );
                tip = format!("{} frei", SHIP_CAPACITY.saturating_sub(total)).into_bytes();
            }
        }
        win.buttons(art, |part, r, _, _| {
            let Part::Route(ctl) = part else { return };
            let enabled = e.enabled(run, ctl);
            let (press, over) = self.ui.desktop.state(win.view, part);
            let down = press && enabled;
            if over {
                match ctl {
                    Harbor(p) => {
                        tip = label(art, c, NameTarget::Harbor(p));
                        if !enabled {
                            tip.extend(b" - nicht erreichbar");
                        }
                    }
                    Select(_) | Focus(_) => tip = art.labels[&ctl.tip()].clone(),
                    Rename => tip = b"Schiff umbenennen".to_vec(),
                    FreeShip if enabled => tip = b"Automatische Transporte erlauben".to_vec(),
                    _ => {}
                }
            }
            match ctl {
                SaveName | CancelName | ResetName => return,
                Harbor(_) => {
                    if over && enabled {
                        self.tint(r, &self.gfx.highlight);
                    }
                    return;
                }
                Select(item) => {
                    let (x, y) = r.center();
                    self.slot(2298, (x, y));
                    let n = v.selected(item);
                    if (n > 0) ^ down {
                        self.selected_button(r);
                    }
                    self.cargo_icon(item, (x, y));
                    if over && enabled {
                        self.tint(r, &self.gfx.highlight);
                    }
                    if !enabled {
                        self.tint(r, &self.gfx.panel_shade);
                    }
                    self.slot(2299, (x, y + 18));
                    let available = v.available(item);
                    let value = if n > 0 {
                        format!("{}{n}", if v.page == Discharge { "-" } else { "+" })
                    } else {
                        available.to_string()
                    };
                    let color = if available == 0 || usize::from(n) > available {
                        136
                    } else if n > 0 {
                        45
                    } else {
                        1
                    };
                    self.maritime_text(value.as_bytes(), r.offset(0, 26, 28, 14), color);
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
                Auto(on) => on == v.automatic,
                Choose(i) => enabled && i == ship,
                Route(id) => e.id == Some(id),
                Maximum(n) => n > 0 && e.item.is_some_and(|k| v.selected(k) == n),
                _ => false,
            };
            self.bevel(r, if active { 2 } else { 0 }, down, over && enabled);
            let dynamic;
            let text: &[u8] = match ctl {
                Ship(j) if j > ship => b">",
                Ship(_) => b"<",
                Scroll(_, next) => {
                    if next {
                        b">"
                    } else {
                        b"<"
                    }
                }
                Rename => {
                    dynamic = name();
                    &dynamic
                }
                Direct(Load) => b"Schiff beladen",
                Direct(Discharge) => b"Schiff entladen",
                Direct(Hold) => b"Ladung anzeigen",
                Direct(Map) if v.used == 0 && v.target.is_none() => b"Hafen anlaufen",
                Direct(Map) => b"Zielhafen w\x84hlen",
                Direct(Routes) => b"Route zuweisen",
                Services => b"Handelsrouten",
                Direct(Source) => b"Waren verschiffen",
                Release => b"Route verlassen",
                CancelOrder => b"Auftrag abbrechen",
                FreeShip => b"Schiff freigeben",
                Locate => b"Karte zentrieren",
                Register => b"Schiffsregister",
                Choose(i) => {
                    self.ship_row(run, r, i, true);
                    if !enabled {
                        self.tint(r, &self.gfx.panel_shade);
                    }
                    return;
                }
                Route(id) => {
                    dynamic = label(art, c, NameTarget::Route(id));
                    &dynamic
                }
                Auto(true) => b"Automatisch entladen",
                Auto(false) => b"Ladung behalten",
                Zoom if e.map.region.is_some() => b"Ganze Karte",
                Zoom => b"Flotte zeigen",
                Summon => b"Schiff anfordern",
                Workers if e.workers => b"Waren",
                Workers => b"Berufe",
                Adjust(true) => b"+",
                Adjust(false) => b"-",
                Maximum(0) => b"Alle dieser Art",
                Maximum(n) => {
                    dynamic = n.to_string().into_bytes();
                    &dynamic
                }
                AllGoods if v.page == Discharge => b"Alles entladen",
                AllGoods => b"Alles laden",
                Clear => b"Auswahl l\x94schen",
                Apply if v.page == Map => b"Hafen anlaufen",
                Apply if v.page == Load && v.source.is_some() => b"Zielhafen w\x84hlen",
                Apply => b"\x9abernehmen",
                Back if matches!(v.page, Hold | Source) => b"Zur\x81ck",
                Back => b"Abbrechen",
                _ => return,
            };
            self.maritime_text(text, r, if down { 3 } else { 1 });
            if !enabled {
                self.tint(r, &self.gfx.panel_shade);
            }
        });
        if e.paused {
            tip = b"Pause - P zum Fortsetzen".to_vec();
        }
        if e.rejected {
            tip = b"Auftrag abgelehnt - Bestand pr\x81fen".to_vec();
        }
        self.maritime_text(
            &tip,
            rect(16, if v.page == Deck { 385 } else { 355 }, 328, 21),
            if e.rejected { 136 } else { 1 },
        );
        self.name_panel(win, e);
    }
}
