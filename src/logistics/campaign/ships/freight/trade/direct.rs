//! Single-vessel orders. The player retains custody until the ship is
//! explicitly released or assigned. There is no recurring service or demand.
use super::*;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TransferList {
    pub dock: FlagId,
    pub items: Vec<(StockItem, u8)>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ShipOrder {
    Load(TransferList),
    Unload(TransferList),
    Sail {
        load: Option<TransferList>,
        target: FlagId,
        automatic: bool,
    },
    Cancel,
    Release,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Manual {
    pub(in crate::logistics::campaign::ships::freight) cargo: Vec<Cargo>,
    pub(in crate::logistics::campaign::ships::freight) target: Option<FlagId>,
    berth: Option<FlagId>,
    origin: Option<FlagId>,
    pub(super) interrupted: bool,
    automatic: bool,
}

impl Manual {
    pub(super) fn available(&self) -> bool {
        self.target.is_none() && self.cargo.is_empty()
    }
    fn count(&self, item: StockItem) -> usize {
        self.cargo.iter().filter(|v| v.item() == item).count()
    }
}

fn owned(l: &Logistics, f: FlagId) -> Option<Node> {
    harbor(l, f).filter(|_| l.store(f).owner == l.depot.owner)
}

impl Campaign {
    pub fn manual_ship(&self, ship: usize) -> bool {
        self.maritime.trade.manual.contains_key(&ship)
    }

    pub fn can_command_ship(&self, ship: usize) -> bool {
        let f = &self.maritime;
        f.vessels.get(ship).is_some_and(|v| {
            !v.loading()
                && !v.expedition
                && !f.trade.assigned.contains_key(&ship)
                && !f.freight.trips.contains_key(&ship)
        })
    }

    /// A harbor call is a request for loading space, never a redirect.
    pub fn can_collect(&self, net: &Network, ship: usize, port: Node) -> bool {
        self.can_command_ship(ship)
            && self
                .maritime
                .trade
                .manual
                .get(&ship)
                .is_none_or(|m| m.target.is_none() && m.cargo.len() < CAPACITY)
            && self.ship_reaches(net, ship, port)
    }

    pub fn manual_target(&self, ship: usize) -> Option<FlagId> {
        self.maritime.trade.manual.get(&ship)?.target
    }

    pub fn automatic_unload(&self, ship: usize) -> bool {
        self.maritime
            .trade
            .manual
            .get(&ship)
            .is_none_or(|m| m.automatic)
    }

    pub fn moored(&self, net: &Network, l: &Logistics, ship: usize) -> Option<FlagId> {
        let v = self.ships().get(ship)?;
        if v.sailing() || self.manual_target(ship).is_some() {
            return None;
        }
        let docked = |&f: &FlagId| {
            owned(l, f).is_some_and(|p| territory::distance(net.base.world, v.position(), p) <= 2)
        };
        self.maritime
            .trade
            .manual
            .get(&ship)
            .and_then(|m| m.berth)
            .filter(docked)
            .or_else(|| l.stores.keys().copied().find(docked))
    }

    pub fn ship_reaches(&self, net: &Network, ship: usize, port: Node) -> bool {
        self.ships()
            .get(ship)
            .is_some_and(|v| self.maritime.can_dock(net, v.position(), port))
    }

    // Only physical stock at the selected quay. Never train a missing
    // professional or spend an expedition's next delivery between pulses.
    pub fn dock_stock(&self, l: &Logistics, f: FlagId, item: StockItem) -> usize {
        if owned(l, f).is_none() {
            return 0;
        }
        let d = l.store(f);
        let free = match item {
            StockItem::Ware(m) if d.stock.wares[m as usize] == 0 => 0,
            StockItem::Ware(m) => l.stock_left(d, m),
            StockItem::Worker(j) => usize::from(d.stock.workers[j as usize]),
        };
        let protected = self
            .maritime
            .expedition_needs()
            .filter(|&(at, wanted, _)| at == f && wanted == item)
            .map(|(_, _, amount)| amount)
            .sum();
        free.saturating_sub(protected)
    }

    pub fn dock_room(&self, l: &Logistics, f: FlagId, item: StockItem) -> usize {
        if owned(l, f).is_none() || !l.accepts(f, item) {
            return 0;
        }
        self.maritime.freight.room(l, f, item)
    }

    pub(super) fn ship_order(
        &mut self,
        net: &Network,
        l: &mut Logistics,
        ship: usize,
        order: &ShipOrder,
    ) -> Result<(), &'static str> {
        use ShipOrder::*;
        if !self.can_command_ship(ship) {
            return Err("Schiff nicht verfügbar");
        }
        let manual = self.maritime.trade.manual.get(&ship);
        if matches!(order, Cancel | Release) {
            let m = manual.ok_or("Kein Auftrag")?;
            if *order == Release {
                if !m.available() || self.ships()[ship].sailing() {
                    return Err("Schiff noch belegt");
                }
                self.maritime.trade.manual.remove(&ship);
            } else {
                if m.target.is_none() {
                    return Err("Kein Zielhafen");
                }
                self.maritime.stop_manual(ship);
            }
            return Ok(());
        }
        let berth = self.moored(net, l, ship);
        let list = match order {
            Load(items) | Unload(items) => Some(items),
            Sail { load, .. } => load.as_ref(),
            _ => unreachable!(),
        };
        let unload = matches!(order, Unload(_));
        if let Some(list) = list {
            if Some(list.dock) != berth || list.items.is_empty() || list.items.len() > CAPACITY {
                return Err("Hafen nicht verfügbar");
            }
            let mut used = manual.map_or(0, |m| m.cargo.len());
            let mut seen = BTreeSet::new();
            for &(item, n) in &list.items {
                if n == 0 || !seen.insert(kind(item)) {
                    return Err("Ungültige Ladung");
                }
                let n = usize::from(n);
                if unload {
                    if manual.is_none_or(|m| m.count(item) < n)
                        || n > self.dock_room(l, list.dock, item)
                    {
                        return Err("Keine Annahme");
                    }
                } else {
                    used += n;
                    if used > CAPACITY || self.dock_stock(l, list.dock, item) < n {
                        return Err("Ladung nicht verfügbar");
                    }
                }
            }
        }
        // Resolve even the final navigation step before withdrawing a
        // single item. A redirect starts at the end of the committed edge.
        let course = if let Sail {
            target, automatic, ..
        } = *order
        {
            let pos = self.ships()[ship].position();
            let route = owned(l, target)
                .filter(|_| Some(target) != berth)
                .and_then(|p| self.maritime.sea_route(net, pos, p))
                .ok_or("Hafen nicht erreichbar")?;
            Some((target, automatic, route))
        } else {
            None
        };
        let f = &mut self.maritime;
        let t = &mut f.trade;
        if unload {
            t.reconcile(l);
        }
        let m = t.manual.entry(ship).or_default();
        m.interrupted = false;
        m.berth = berth;
        if let Some(list) = list {
            let port = list.dock;
            for &(item, count) in &list.items {
                for _ in 0..count {
                    if unload {
                        let at = m.cargo.iter().position(|v| v.item() == item).unwrap();
                        let cargo = m.cargo.remove(at);
                        Trade::deposit(&mut t.aboard, &mut t.imports, l, port, cargo);
                        cargo.store(l, port);
                    } else {
                        let cargo = Freight::withdraw(l, port, item);
                        let history = Trade::take_history(&mut t.imports, l, port, None, cargo);
                        t.aboard.insert(cargo.id(), history);
                        m.cargo.push(cargo);
                    }
                }
            }
        }
        if let Some((target, automatic, route)) = course {
            if m.target.is_none() {
                m.origin = berth;
            }
            m.berth = None;
            m.target = Some(target);
            m.automatic = automatic;
            f.sail(ship, route);
        }
        if list.is_some() && !unload {
            f.trade.reconcile(l);
        }
        Ok(())
    }

    pub fn ship_course(&self, net: &Network, ship: usize, port: Node) -> Option<Vec<Node>> {
        let start = self.ships().get(ship)?.position();
        let path = self.maritime.sea_route(net, start, port)?;
        Some(std::iter::once(start).chain(path).collect())
    }
}

impl Fleet {
    fn stop_manual(&mut self, ship: usize) {
        let m = self.trade.manual.get_mut(&ship).unwrap();
        m.target = None;
        m.origin = None;
        m.berth = None;
        self.vessels[ship].trip.route.clear();
    }

    pub(super) fn lost_dock(&mut self, f: FlagId) {
        for (&ship, m) in &mut self.trade.manual {
            if m.origin == Some(f) {
                m.origin = None;
            }
            if m.target == Some(f) || m.berth == Some(f) {
                m.origin = None;
                self.vessels[ship].trip.route.clear();
                m.target = None;
                m.berth = None;
                m.interrupted = true;
            }
        }
    }

    pub(in crate::logistics::campaign::ships) fn manual_arrivals(
        &mut self,
        l: &mut Logistics,
        docked: &[usize],
    ) {
        let t = &mut self.trade;
        // A port can consume previous imports even on a sea without routes.
        // Reconcile before counting another delivery against that stock.
        if docked.iter().any(|i| {
            t.manual
                .get(i)
                .is_some_and(|m| m.automatic && m.target.is_some() && !m.cargo.is_empty())
        }) {
            t.reconcile(l);
        }
        for i in docked {
            let Some(m) = t.manual.get_mut(i) else {
                continue;
            };
            let Some(port) = m.target.take() else {
                continue;
            };
            m.origin = None;
            if owned(l, port).is_none() {
                m.interrupted = true;
                continue;
            }
            m.berth = Some(port);
            if m.automatic {
                m.cargo.retain(|&cargo| {
                    let item = cargo.item();
                    if !l.accepts(port, item) || self.freight.room(l, port, item) == 0 {
                        return true;
                    }
                    Trade::deposit(&mut t.aboard, &mut t.imports, l, port, cargo);
                    cargo.store(l, port);
                    false
                });
                m.interrupted = !m.cargo.is_empty();
            }
        }
    }

    pub(super) fn valid_manual(&self, w: &World, l: &Logistics) -> bool {
        let t = &self.trade;
        let mut ids = BTreeSet::new();
        t.manual.iter().all(|(&i, m)| {
            let Some(v) = self.vessels.get(i) else {
                return false;
            };
            !v.expedition
                && !v.loading()
                && !t.assigned.contains_key(&i)
                && !self.freight.trips.contains_key(&i)
                && m.cargo.len() <= CAPACITY
                && m.origin
                    .is_none_or(|f| m.target.is_some() && owned(l, f).is_some())
                && m.target
                    .is_none_or(|f| owned(l, f).is_some() && !m.interrupted && m.berth.is_none())
                && (m.target.is_some() || v.trip.route.is_empty())
                && m.berth.is_none_or(|f| {
                    !v.sailing()
                        && owned(l, f).is_some_and(|p| territory::distance(w, v.position(), p) <= 2)
                })
                && m.cargo.iter().all(|cargo| {
                    ids.insert(cargo.id())
                        && t.aboard.contains_key(&cargo.id())
                        && match *cargo {
                            Cargo::Ware(id, mat, tree) => {
                                id.0 < l.next_ware
                                    && !l.wares.contains_key(&id)
                                    && tree.is_none_or(|n| mat == Material::Log && w.wrap(n) == n)
                            }
                            Cargo::Worker(id, _) => {
                                id.0 < l.next_worker && !l.workers.contains_key(&id)
                            }
                        }
                })
        }) && self
            .freight
            .physical()
            .all(|s| !ids.contains(&s.cargo.id()))
    }
}
