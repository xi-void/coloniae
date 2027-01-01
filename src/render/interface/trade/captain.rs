//! A single ship and an uncommitted transfer. Selecting a source does
//! not reserve its inventory or take a ship out of automatic service.
use super::*;
use crate::logistics::campaign::{ShipOrder, TransferList, SHIP_CAPACITY};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ShipPage {
    #[default]
    Deck,
    Source,
    Pick,
    Load,
    Discharge,
    Hold,
    Map,
    Routes,
}
use ShipPage::*;

#[derive(Default)]
pub(crate) struct Captain {
    pub page: ShipPage,
    pub ship: usize,
    pub dock: Option<FlagId>,
    pub source: Option<FlagId>,
    pub target: Option<FlagId>,
    pub automatic: bool,
    pub used: usize,
    pub items: Vec<(StockItem, u8)>,
    pub hold: Vec<(StockItem, u8)>,
    inventory: Vec<usize>,
    berth: Option<FlagId>,
    sent: Option<(usize, Option<FlagId>)>,
}

fn index(item: StockItem) -> usize {
    match item {
        StockItem::Ware(m) => m as usize,
        StockItem::Worker(j) => Material::ALL.len() + j as usize,
    }
}

fn count(list: &[(StockItem, u8)], item: StockItem) -> u8 {
    list.iter().find(|x| x.0 == item).map_or(0, |x| x.1)
}

impl Captain {
    pub fn title<'a>(&self, art: &'a InterfaceArt) -> &'a [u8] {
        match self.page {
            Deck => art.tr("ship.title"),
            Source => art.tr("ship.source"),
            Pick => art.tr("ship.goods"),
            Load => art.tr("ship.load"),
            Discharge => art.tr("ship.unload"),
            Hold => art.tr("ship.hold"),
            Map => art.tr("ship.destination"),
            Routes => art.tr("ship.assign"),
        }
    }
    pub fn selected(&self, item: StockItem) -> u8 {
        count(&self.items, item)
    }
    pub fn aboard(&self, item: StockItem) -> u8 {
        count(&self.hold, item)
    }
    pub fn available(&self, item: StockItem) -> usize {
        self.inventory[index(item)]
    }
    pub fn amount(&self) -> usize {
        self.items.iter().map(|x| usize::from(x.1)).sum()
    }
    pub fn remaining(&self) -> usize {
        if self.page == Discharge {
            self.used.saturating_sub(self.amount())
        } else {
            SHIP_CAPACITY.saturating_sub(self.used + self.amount())
        }
    }
    fn set(&mut self, item: StockItem, n: u8) {
        self.items.retain(|x| x.0 != item);
        if n > 0 {
            self.items.push((item, n));
        }
    }
    fn maximum(&self, item: StockItem) -> u8 {
        self.available(item)
            .min(self.remaining() + usize::from(self.selected(item))) as u8
    }
    fn transfer_valid(&self) -> bool {
        self.dock.is_some()
            && self.dock == self.berth
            && !self.items.is_empty()
            && (self.page == Discharge || self.used + self.amount() <= SHIP_CAPACITY)
            && self
                .items
                .iter()
                .all(|&(i, n)| usize::from(n) <= self.available(i))
    }
    fn arrive(&mut self, page: ShipPage) {
        self.page = page;
        self.target = None;
        self.automatic = true;
        if matches!(page, Deck | Source) {
            self.source = None;
        }
        if matches!(page, Deck | Pick) {
            self.items.clear();
            self.berth = None;
        }
    }
}

impl Interface {
    #[cfg(test)]
    #[cfg(target_os = "linux")]
    pub(crate) fn benchmark_vessel(&mut self, run: &Replay, camera: &mut Camera, case: &str) {
        let c = run.campaign().unwrap();
        let ship = (0..c.ships().len())
            .find(|&i| {
                c.manual_ship(i)
                    && c.moored(run.network(), run.logistics().unwrap(), i)
                        .is_some()
            })
            .unwrap_or(0);
        self.open_vessel(run, ship);
        if case != "ship-pan" {
            let page = if case == "load-pan" { Load } else { Map };
            self.route_action(run, camera, Direct(page));
            assert_eq!(
                self.desktop
                    .front()
                    .unwrap()
                    .trade
                    .as_ref()
                    .unwrap()
                    .captain
                    .as_ref()
                    .unwrap()
                    .page,
                page
            );
        }
    }

    pub(crate) fn open_vessel(&mut self, run: &Replay, ship: usize) {
        if run.campaign().is_some_and(|c| ship < c.ships().len()) {
            self.captain_window(
                run,
                Captain {
                    ship,
                    ..Captain::default()
                },
            );
        }
    }

    pub(in crate::render::interface) fn rename_harbor(&mut self, run: &Replay, p: Node) {
        let Some(c) = run.campaign() else { return };
        let Some(w) = self.replace_window(View::PortName) else {
            return;
        };
        let e = w.trade.as_mut().unwrap();
        e.width = w.area.2;
        e.height = w.height;
        e.port_name = true;
        if let Some(Pane::Settings(w)) = self.desktop.stack.last_mut() {
            w.trade
                .as_mut()
                .unwrap()
                .naming(&self.art, c, NameTarget::Harbor(p));
        }
    }

    fn captain_window(&mut self, run: &Replay, v: Captain) {
        let Some(w) = self.replace_window(View::Vessel) else {
            return;
        };
        let e = w.trade.as_mut().unwrap();
        e.world = (run.world().width(), run.world().height());
        e.width = w.area.2;
        e.height = w.height;
        e.focus = Some(NameTarget::Ship(v.ship));
        e.captain = Some(Box::new(v));
        e.refresh(run);
    }
}

impl Editor {
    pub(super) fn refresh_vessel(&mut self, run: &Replay, c: &Campaign) {
        let v = self.captain.as_mut().unwrap();
        let l = run.logistics().unwrap();
        let ship = v.ship;
        if v.page == Deck {
            self.id = c.assigned_route(ship);
            v.target = c.manual_target(ship);
        }
        self.total = c.ships().len();
        v.dock = c.moored(run.network(), l, ship);
        v.hold.clear();
        let manifest = c.manifest(ship);
        v.used = manifest.len();
        for item in manifest {
            if let Some(x) = v.hold.iter_mut().find(|x| x.0 == item) {
                x.1 += 1;
            } else {
                v.hold.push((item, 1));
            }
        }
        if self.pending.is_some_and(|t| t < run.simulation().ticks()) {
            self.pending = None;
            if let Some((used, target)) = v.sent.take() {
                self.rejected = match target {
                    Some(f) => c.manual_target(ship) != Some(f) && v.dock != Some(f),
                    None => used != v.used,
                };
            }
        }
        if matches!(v.page, Load | Discharge) || v.page == Map && v.source.is_some() {
            v.inventory.resize(Material::ALL.len() + Job::ALL.len(), 0);
            for item in Material::ALL
                .map(StockItem::Ware)
                .into_iter()
                .chain(Job::ALL.map(StockItem::Worker))
            {
                let available = v.dock.filter(|&d| v.berth == Some(d)).map_or(0, |d| {
                    if v.page == Discharge {
                        c.dock_room(l, d, item).min(usize::from(v.aboard(item)))
                    } else {
                        c.dock_stock(l, d, item)
                    }
                });
                v.inventory[index(item)] = available;
            }
        }
        self.markers.clear();
        if v.page == Routes {
            self.ids.clear();
            self.ids.extend(c.trade_routes().keys().copied());
            self.offset[0] =
                self.offset[0].min(self.ids.len().saturating_sub(self.rows(List::Routes)));
        } else if matches!(v.page, Source | Map) {
            self.ports.clear();
            for p in harbors(run).filter(|&p| c.seen(p)) {
                self.ports.push((
                    p,
                    v.page == Source
                        || (l.depot_at(p).map(|d| d.flag) != v.dock
                            && c.ship_reaches(run.network(), ship, p)),
                ));
            }
            // A moving ship may have left the start of the preview.
            // Retire that line rather than pathfinding on every draw.
            if self
                .paths
                .first()
                .is_some_and(|path| path.first() != Some(&c.ships()[ship].position()))
                || v.target.is_some_and(|f| l.building(f).is_none())
            {
                self.paths.clear();
            }
            if self.map.region.is_some()
                && self
                    .places(c)
                    .any(|p| !self.chart().contains(self.project(p)))
            {
                self.fit(c);
            }
            self.mark_ship(ship, c.ships()[ship].position());
        }
    }

    pub(super) fn vessel_enabled(
        &self,
        run: &Replay,
        c: &Campaign,
        v: &Captain,
        ctl: Control,
    ) -> bool {
        let i = v.ship;
        let free = c.can_command_ship(i);
        let source = v.source.and_then(|f| run.logistics()?.building(f));
        let send = free && !self.paused;
        match ctl {
            Direct(Load) => {
                free && v.dock.is_some()
                    && v.source.is_none_or(|f| v.dock == Some(f))
                    && v.used < SHIP_CAPACITY
            }
            Direct(Discharge) => free && v.dock.is_some() && v.used > 0,
            Direct(Map) => free,
            Direct(Routes) => {
                free && v.used == 0 && !c.ships()[i].sailing() && !c.trade_routes().is_empty()
            }
            Release => !self.paused && c.assigned_route(i).is_some(),
            FreeShip => {
                send && c.manual_ship(i)
                    && v.used == 0
                    && !c.ships()[i].sailing()
                    && c.manual_target(i).is_none()
            }
            CancelOrder => send && c.manual_target(i).is_some(),
            Summon => {
                !self.paused
                    && v.dock != v.source
                    && source.is_some_and(|b| c.can_collect(run.network(), i, b.position))
            }
            Choose(j) => source.is_some_and(|b| c.can_collect(run.network(), j, b.position)),
            Ship(j) => j < c.ships().len() && j != i,
            Route(id) => free && c.can_assign(run.network(), i, id),
            Scroll(list, next) => {
                if next {
                    let len = if list == List::Choices {
                        c.ships().len()
                    } else {
                        self.ids.len()
                    };
                    self.offset(list) + self.rows(list) < len
                } else {
                    self.offset(list) > 0
                }
            }
            Harbor(p) => self.ports.contains(&(p, true)),
            Select(item) => v.maximum(item) > 0 || v.selected(item) > 0,
            Adjust(up) => self.item.is_some_and(|k| {
                if up {
                    v.selected(k) < v.maximum(k)
                } else {
                    v.selected(k) > 0
                }
            }),
            Maximum(n) => self
                .item
                .is_some_and(|k| v.maximum(k) > 0 && n <= v.maximum(k)),
            Clear => !v.items.is_empty(),
            AllGoods => v.inventory.iter().any(|&n| n > 0) && v.remaining() > 0,
            Apply if v.page == Routes => {
                send && self.id.is_some_and(|id| c.can_assign(run.network(), i, id))
            }
            Apply if v.page == Map => {
                send && v.target.is_some_and(|f| {
                    run.logistics()
                        .unwrap()
                        .building(f)
                        .is_some_and(|b| self.ports.contains(&(b.position, true)))
                }) && (v.source.is_none() || v.transfer_valid())
            }
            Apply => send && v.transfer_valid(),
            _ => true,
        }
    }
    pub(super) fn back_vessel(&mut self) -> bool {
        let v = self.captain.as_mut().unwrap();
        let page = match v.page {
            Deck => return false,
            Pick => Source,
            Map if v.source.is_some() => Load,
            Load if v.source.is_some() => Pick,
            _ => Deck,
        };
        v.arrive(page);
        self.focus = Some(NameTarget::Ship(v.ship));
        self.paths.clear();
        self.last_tick = None;
        true
    }

    pub(super) fn vessel_action(
        &mut self,
        run: &Replay,
        c: &Campaign,
        ctl: Control,
    ) -> Option<Command> {
        self.rejected = false;
        let v = self.captain.as_mut()?;
        let i = v.ship;
        let transport = |o| Some(Command::Maritime(Box::new(MaritimeOrder::Transport(i, o))));
        let assign = |route| {
            Some(Command::Maritime(Box::new(MaritimeOrder::Assign {
                ship: i,
                expected: c.assigned_route(i),
                route,
            })))
        };
        match ctl {
            Ship(j) | Choose(j) => {
                v.ship = j;
                self.focus = Some(NameTarget::Ship(j));
            }
            Direct(page) => {
                if matches!(page, Load | Discharge) {
                    v.berth = v.dock;
                    self.workers = false;
                    self.item = None;
                }
                if page == Routes {
                    self.id = None;
                    self.offset[0] = 0;
                }
                v.arrive(page);
                if matches!(page, Source | Map) {
                    // A one-off chart has no numbered service stops, even
                    // when opened from a ship assigned to a route.
                    self.id = None;
                    if page == Map && c.manual_target(i).is_some() {
                        v.automatic = c.automatic_unload(i);
                    }
                    self.open_course(run, c);
                }
            }
            Back => {
                self.back_vessel();
            }
            Route(id) => self.id = Some(id),
            Harbor(p) if v.page == Source => {
                let l = run.logistics()?;
                let dock = l.depot_at(p)?.flag;
                let net = run.network();
                // Prefer a ready vessel at the quay. Break ties in favor
                // of the current selection, then by persistent ship index.
                let ship = (0..c.ships().len())
                    .filter(|&j| c.can_collect(net, j, p))
                    .min_by_key(|&j| (c.moored(net, l, j) != Some(dock), j != i))
                    .unwrap_or(i);
                v.ship = ship;
                v.source = Some(dock);
                v.arrive(Pick);
                self.focus = Some(NameTarget::Ship(ship));
                self.reveal(List::Choices, ship);
            }
            Harbor(p) => {
                v.target = Some(run.logistics()?.depot_at(p)?.flag);
                self.focus = Some(NameTarget::Harbor(p));
                self.paths = c.ship_course(run.network(), i, p).into_iter().collect();
            }
            Auto(on) => v.automatic = on,
            Focus(item) => self.item = Some(item),
            Select(item) => {
                self.item = Some(item);
                // A live stock change may have made this draft too large.
                // Clicking to add one must never silently reduce it.
                if v.selected(item) < v.maximum(item) {
                    v.set(item, v.selected(item) + 1);
                }
            }
            Maximum(_) | Adjust(_) => {
                let k = self.item?;
                let n = match ctl {
                    Maximum(0) => v.maximum(k),
                    Maximum(n) => n,
                    Adjust(true) => v.selected(k) + 1,
                    _ => v.selected(k) - 1,
                };
                v.set(k, n);
            }
            Clear => v.items.clear(),
            AllGoods => {
                for item in Material::ALL
                    .map(StockItem::Ware)
                    .into_iter()
                    .chain(Job::ALL.map(StockItem::Worker))
                {
                    let n = v.maximum(item);
                    if n > 0 {
                        v.set(item, n);
                    }
                }
            }
            Apply if v.page == Load && v.source.is_some() => {
                v.arrive(Map);
                self.open_course(run, c);
            }
            Apply | Summon | CancelOrder | FreeShip | Release => {
                let transfer = || {
                    Some(TransferList {
                        dock: v.berth?,
                        items: v.items.clone(),
                    })
                };
                let command = match ctl {
                    Release => assign(None),
                    CancelOrder => transport(ShipOrder::Cancel),
                    FreeShip => transport(ShipOrder::Release),
                    Apply if v.page == Routes => assign(Some(self.id?)),
                    Apply if matches!(v.page, Load | Discharge) => {
                        let list = transfer()?;
                        let unload = v.page == Discharge;
                        v.sent = Some((
                            if unload {
                                v.used - v.amount()
                            } else {
                                v.used + v.amount()
                            },
                            None,
                        ));
                        transport(if unload {
                            ShipOrder::Unload(list)
                        } else {
                            ShipOrder::Load(list)
                        })
                    }
                    _ => {
                        let target = if ctl == Summon { v.source? } else { v.target? };
                        let load = if ctl == Apply && v.source.is_some() {
                            Some(transfer()?)
                        } else {
                            None
                        };
                        v.sent = Some((0, Some(target)));
                        transport(ShipOrder::Sail {
                            load,
                            target,
                            automatic: ctl != Summon && v.automatic,
                        })
                    }
                };
                self.pending = Some(run.simulation().ticks());
                v.arrive(Deck);
                self.focus = Some(NameTarget::Ship(i));
                self.id = None;
                self.paths.clear();
                return command;
            }
            _ => {}
        }
        None
    }

    fn open_course(&mut self, run: &Replay, c: &Campaign) {
        self.paths.clear();
        self.ports.clear();
        self.ports
            .extend(harbors(run).filter(|&p| c.seen(p)).map(|p| (p, true)));
        self.focus = None;
        self.fit(c);
    }
}

impl Editor {
    pub(super) fn vessel_buttons(
        &self,
        v: &Captain,
        art: &InterfaceArt,
        mut add: impl FnMut(Control, Rect),
    ) {
        let mut b = |a, x, y, w, h| add(a, Rect(x, y, w, h));
        match v.page {
            Deck => {
                b(Ship(v.ship.saturating_sub(1)), 16, 26, 32, 25);
                b(Rename, 50, 26, 260, 25);
                b(Ship(v.ship + 1), 312, 26, 32, 25);
                b(Locate, 16, 254, 163, 24);
                b(Register, 181, 254, 163, 24);
                b(Direct(Hold), 16, 280, 163, 24);
                b(Direct(Map), 181, 280, 163, 24);
                b(Direct(Load), 16, 306, 163, 24);
                b(Direct(Discharge), 181, 306, 163, 24);
                b(
                    if self.id.is_some() {
                        Release
                    } else {
                        Direct(Routes)
                    },
                    16,
                    332,
                    163,
                    24,
                );
                b(Services, 181, 332, 163, 24);
                b(
                    if v.target.is_some() {
                        CancelOrder
                    } else {
                        FreeShip
                    },
                    16,
                    358,
                    163,
                    24,
                );
                b(Direct(Source), 181, 358, 163, 24);
            }
            Load | Discharge => {
                let mut cell = |i, k| {
                    let (dx, dy) = stock_pos(i);
                    b(Select(k), 19 + dx, 75 + dy, 28, 26);
                    b(Focus(k), 19 + dx, 101 + dy, 28, 14);
                };
                if self.workers {
                    for (i, &(job, _)) in art.jobs.iter().enumerate() {
                        cell(i, StockItem::Worker(Job::ALL[job]));
                    }
                } else {
                    for (i, m) in Material::ALL.into_iter().enumerate() {
                        cell(i, StockItem::Ware(m));
                    }
                }
                b(Workers, 172, 75, 170, 25);
                b(Adjust(false), 172, 176, 34, 25);
                b(Adjust(true), 308, 176, 34, 25);
                for (j, n) in [5, 10, 20, 40].into_iter().enumerate() {
                    b(Maximum(n), 172 + j as i32 * 43, 203, 41, 24);
                }
                b(Maximum(0), 172, 229, 170, 25);
                b(AllGoods, 172, 256, 170, 25);
                b(Clear, 172, 283, 170, 25);
            }
            Pick | Routes => {
                let list = if v.page == Pick {
                    List::Choices
                } else {
                    List::Routes
                };
                b(Scroll(list, false), 16, 28, 28, 24);
                b(Scroll(list, true), 316, 28, 28, 24);
                let first = self.offset(list);
                for row in 0..self.rows(list) {
                    let j = first + row;
                    if v.page == Pick {
                        if j >= self.total {
                            break;
                        }
                        b(Choose(j), 16, 57 + row as i32 * 40, 328, 39);
                    } else if let Some(&id) = self.ids.get(j) {
                        b(Route(id), 16, 57 + row as i32 * 33, 328, 32);
                    }
                }
            }
            Source | Map => {
                let Rect(x, y, w, h) = self.chart();
                for &(n, _) in &self.ports {
                    let p = self.project(n);
                    b(
                        Harbor(n),
                        p.0.clamp(x + 10, x + w - 11) - 10,
                        p.1.clamp(y + 10, y + h - 11) - 10,
                        21,
                        21,
                    );
                }
                b(Zoom, 226, 26, 118, 23);
                if v.page == Map {
                    b(Auto(true), 16, 325, 178, 26);
                    b(Auto(false), 196, 325, 148, 26);
                }
            }
            Hold => {}
        }
        if v.page != Deck {
            if matches!(v.page, Hold | Source) {
                b(Back, 16, 378, 328, 26);
            } else {
                if v.page == Pick {
                    b(
                        if v.source == v.dock {
                            Direct(Load)
                        } else {
                            Summon
                        },
                        16,
                        378,
                        209,
                        26,
                    );
                } else {
                    b(Apply, 16, 378, 209, 26);
                }
                b(Back, 227, 378, 117, 26);
            }
        }
    }
}
