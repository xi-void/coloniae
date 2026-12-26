//! A stop owns each load once. The unloading view is the inverse of that
//! relation. Neither a row number nor a player label identifies a consignee.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transfer {
    pub to: u32,
    pub item: StockItem,
    /// Zero fills available space after finite shipments.
    pub limit: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TradeStop {
    pub id: u32,
    pub port: Node,
    pub wait: bool,
    pub loads: Vec<Transfer>,
}

impl TradeStop {
    pub fn limit(&self, to: u32, item: StockItem) -> Option<u8> {
        self.loads
            .iter()
            .find(|r| r.to == to && r.item == item)
            .map(|r| r.limit)
    }

    pub fn set(&mut self, to: u32, item: StockItem, limit: Option<u8>) {
        self.loads.retain(|r| r.to != to || r.item != item);
        if let Some(limit) = limit {
            self.loads.push(Transfer { to, item, limit });
        }
    }

    pub fn fits(&self) -> bool {
        self.finite() + usize::from(self.loads.iter().any(|r| r.limit == 0)) <= CAPACITY
    }

    fn finite(&self) -> usize {
        self.loads.iter().map(|r| usize::from(r.limit)).sum()
    }

    pub(super) fn dock(&self, l: &Logistics) -> Option<FlagId> {
        let d = l.depot_at(self.port)?;
        (d.owner == l.depot.owner && harbor(l, d.flag) == Some(self.port)).then_some(d.flag)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TradeRoute {
    pub stops: Vec<TradeStop>,
    pub paused: bool,
    last_stop: u32,
    pub revision: u64,
}

impl TradeRoute {
    pub fn add(&mut self, port: Node) -> Option<u32> {
        self.last_stop = self.last_stop.checked_add(1)?;
        self.stops.push(TradeStop {
            id: self.last_stop,
            port,
            wait: false,
            loads: Vec::new(),
        });
        Some(self.last_stop)
    }

    pub fn remove(&mut self, index: usize) {
        let removed = self.stops.remove(index);
        for stop in &mut self.stops {
            stop.loads.retain(|r| r.to != removed.id);
        }
    }

    pub fn index(&self, id: u32) -> Option<usize> {
        self.stops.iter().position(|s| s.id == id)
    }

    pub fn ports(&self) -> impl Iterator<Item = Node> + Clone + '_ {
        self.stops.iter().map(|s| s.port)
    }

    pub(super) fn lane(&self, l: &Logistics, side: usize, to: u32) -> Option<Lane> {
        Some(Lane {
            from: self.stops.get(side)?.dock(l)?,
            to: self.stops[self.index(to)?].dock(l)?,
        })
    }

    pub(super) fn open(&self, l: &Logistics) -> bool {
        self.stops.iter().all(|s| s.dock(l).is_some())
    }

    pub fn valid_plan(&self) -> bool {
        let ids: BTreeSet<_> = self.stops.iter().map(|s| s.id).collect();
        ids.len() >= 2
            && ids.len() == self.stops.len()
            && self.ports().collect::<BTreeSet<_>>().len() == ids.len()
            && self.stops.iter().all(|s| {
                let mut unique = BTreeSet::new();
                s.id > 0
                    && s.id <= self.last_stop
                    && s.fits()
                    && s.loads.iter().all(|r| {
                        r.to != s.id && ids.contains(&r.to) && unique.insert((r.to, kind(r.item)))
                    })
            })
    }

    pub(super) fn successor(&self, side: usize) -> usize {
        (side + 1) % self.stops.len()
    }

    // Only the v12 command adapter deals in a single two-port page.
    pub(crate) fn legacy_leg(&self, side: usize) -> Option<TradeLeg> {
        let stop = self.stops.get(side)?;
        if self.stops.len() != 2 {
            return None;
        }
        let mut leg = TradeLeg {
            wait: stop.wait,
            ..Default::default()
        };
        for r in &stop.loads {
            leg.set(r.item, Some(r.limit));
        }
        Some(leg)
    }

    pub(super) fn replace_leg(&mut self, side: usize, leg: &TradeLeg) {
        let to = self.stops[self.successor(side)].id;
        let s = &mut self.stops[side];
        s.wait = leg.wait;
        s.loads = Material::ALL
            .into_iter()
            .map(StockItem::Ware)
            .chain(Job::ALL.into_iter().map(StockItem::Worker))
            .filter_map(|item| {
                Some(Transfer {
                    to,
                    item,
                    limit: leg.limit(item)?,
                })
            })
            .collect();
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum NameTarget {
    Harbor(Node),
    Ship(usize),
    Route(u32),
}

pub(super) fn valid_name(name: &[u8]) -> bool {
    name.len() <= 32
        && !name.is_empty()
        && name.iter().any(|&b| b != b' ')
        && name
            .iter()
            .all(|&b| matches!(b, b' '..=b'~' | 128..=133 | 135..=142 | 147..=151 | 153 | 154 | 160..=164 | 225))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaritimeOrder {
    /// Revision zero creates the next route. Later revisions compare and
    /// replace one existing plan, including its stable stop identities.
    Apply {
        id: u32,
        plan: TradeRoute,
        name: Option<Vec<u8>>,
    },
    Rename(NameTarget, Vec<u8>),
    Assign {
        ship: usize,
        expected: Option<u32>,
        route: Option<u32>,
    },
    Transport(usize, ShipOrder),
}

// Original v12 field order, including the usize next-side cursor. The
// outstanding voyage and its physical IDs live in the v11 freight records.
#[derive(Serialize, Deserialize)]
struct Pair {
    ports: [Node; 2],
    legs: [TradeLeg; 2],
    paused: bool,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct LegacyTrade {
    last: u32,
    routes: BTreeMap<u32, Pair>,
    assigned: BTreeMap<usize, Assignment>,
    pickups: BTreeMap<usize, FlagId>,
    loading: BTreeSet<usize>,
    interrupted: BTreeSet<u32>,
    supply: Supply,
    review: bool,
    imports: Imports,
    aboard: BTreeMap<Receipt, BTreeSet<Node>>,
}

impl From<LegacyTrade> for Trade {
    fn from(old: LegacyTrade) -> Self {
        let routes = old
            .routes
            .into_iter()
            .map(|(id, pair)| {
                let mut r = TradeRoute {
                    paused: pair.paused,
                    revision: 1,
                    ..Default::default()
                };
                for p in pair.ports {
                    r.add(p);
                }
                for (i, leg) in pair.legs.iter().enumerate() {
                    r.replace_leg(i, leg);
                }
                (id, r)
            })
            .collect();
        Self {
            routes,
            last: old.last,
            assigned: old.assigned,
            pickups: old.pickups,
            loading: old.loading,
            interrupted: old.interrupted,
            supply: old.supply,
            review: old.review,
            imports: old.imports,
            aboard: old.aboard,
            names: Default::default(),
            manual: Default::default(),
        }
    }
}

impl Campaign {
    pub fn maritime_name(&self, key: NameTarget) -> Option<&[u8]> {
        self.maritime.trade.names.get(&key).map(Vec::as_slice)
    }
    pub fn route_interrupted(&self, id: u32) -> bool {
        self.maritime.trade.interrupted.contains(&id)
    }
    pub fn can_plan(&self, net: &Network, plan: &TradeRoute) -> bool {
        self.maritime.common_dock(net, plan.ports()).is_some()
    }
    pub fn can_add_port(
        &self,
        net: &Network,
        r: &TradeRoute,
        p: Node,
        replace: Option<usize>,
    ) -> bool {
        self.maritime
            .common_dock(
                net,
                std::iter::once(p).chain(
                    r.ports()
                        .enumerate()
                        .filter_map(|(i, n)| (Some(i) != replace).then_some(n)),
                ),
            )
            .is_some()
    }
    pub fn trade_path(
        &self,
        net: &Network,
        from: Node,
        to: Node,
        ports: &TradeRoute,
    ) -> Option<Vec<Node>> {
        let start = self
            .maritime
            .common_dock(net, std::iter::once(from).chain(ports.ports()))?;
        let path = self.maritime.sea_route(net, start, to)?;
        Some(std::iter::once(start).chain(path).collect())
    }

    pub(crate) fn maritime_command(
        &mut self,
        net: &Network,
        l: &mut Logistics,
        order: &MaritimeOrder,
    ) -> Result<(), &'static str> {
        if self.halted() {
            return Err("Defeated");
        }
        let fleet = &mut self.maritime;
        match order {
            MaritimeOrder::Transport(ship, order) => return self.ship_order(net, l, *ship, order),
            MaritimeOrder::Rename(key, name) => {
                let exists = match key {
                    NameTarget::Harbor(p) => l
                        .depot_at(*p)
                        .is_some_and(|d| d.owner == l.depot.owner && harbor(l, d.flag) == Some(*p)),
                    NameTarget::Ship(i) => *i < fleet.vessels.len(),
                    NameTarget::Route(id) => fleet.trade.routes.contains_key(id),
                };
                if !exists || (!name.is_empty() && !valid_name(name)) {
                    return Err("Ungültiger Name");
                }
                if name.is_empty() {
                    fleet.trade.names.remove(key);
                } else {
                    fleet.trade.names.insert(*key, name.clone());
                }
                // Cosmetic input must never wake ships or re-run procurement.
                return Ok(());
            }
            MaritimeOrder::Assign {
                ship,
                expected,
                route,
            } => {
                if fleet.trade.assigned.get(ship).map(|a| a.route) != *expected {
                    return Err("Zuweisung geändert");
                }
                fleet.assign(net, l, *ship, *route)?;
            }
            MaritimeOrder::Apply { id, plan, name } => {
                if name.as_deref().is_some_and(|n| !valid_name(n)) {
                    return Err("Ungültiger Name");
                }
                if fleet.trade.routes.get(id) == Some(plan) {
                    if !plan.open(l) || !fleet.assignments_reach(net, *id, plan) {
                        return Err("Handelsroute ungültig");
                    }
                    if let Some(n) = name {
                        fleet.trade.names.insert(NameTarget::Route(*id), n.clone());
                    }
                    return Ok(());
                }
                fleet.apply_plan(net, l, *id, plan.clone())?;
                if let Some(n) = name {
                    fleet.trade.names.insert(NameTarget::Route(*id), n.clone());
                }
            }
        }
        fleet.review_orders(net, l);
        Ok(())
    }
}

impl Fleet {
    pub(super) fn apply_plan(
        &mut self,
        net: &Network,
        l: &mut Logistics,
        id: u32,
        mut plan: TradeRoute,
    ) -> Result<(), &'static str> {
        let old = self.trade.routes.get(&id);
        if !plan.valid_plan() || !plan.open(l) || self.common_dock(net, plan.ports()).is_none() {
            return Err("Handelsroute ungültig");
        }
        if let Some(route) = old {
            if route.revision != plan.revision
                || plan.last_stop < route.last_stop
                || plan
                    .stops
                    .iter()
                    .any(|s| s.id <= route.last_stop && route.index(s.id).is_none())
            {
                return Err("Route geändert");
            }
            if !self.assignments_reach(net, id, &plan) {
                return Err("Schiff kann den Hafen nicht erreichen");
            }
        } else if plan.revision != 0 || self.trade.last.checked_add(1) != Some(id) {
            return Err("Unbekannte Handelsroute");
        }
        plan.revision = plan.revision.checked_add(1).ok_or("Ungültige Version")?;
        // Everything above is read-only. Complete outstanding crossings
        // against their own flags and remap only the next service cursor.
        self.release_service(l, id, None);
        if let Some(old) = self.trade.routes.get(&id) {
            for a in self.trade.assigned.values_mut().filter(|a| a.route == id) {
                a.side = plan.index(old.stops[a.side].id).unwrap_or(0);
            }
        }
        self.trade.last = self.trade.last.max(id);
        self.trade.routes.insert(id, plan);
        self.trade.interrupted.remove(&id);
        Ok(())
    }
}

impl TradeRoute {
    /// Capacity is measured over the edges this consignment would occupy.
    /// Leave space for finite collections at intermediate calls, freeing
    /// incoming shipments at their own destination before each collection.
    pub(super) fn room(&self, l: &Logistics, side: usize, to: FlagId, loads: &[Shipment]) -> usize {
        let mut room = CAPACITY - loads.len();
        if self.stops.len() == 2 || room == 0 {
            return room;
        }
        let mut future = Vec::new();
        let mut discharged = BTreeSet::new();
        for offset in 1..self.stops.len() {
            let stop = &self.stops[(side + offset) % self.stops.len()];
            let Some(f) = stop.dock(l) else {
                return 0;
            };
            if f == to {
                break;
            }
            discharged.insert(f);
            future.retain(|r: &&Transfer| r.to != stop.id);
            // A refused pickup cannot board at the intervening call.
            // Reserve capacity only for transfers eligible for service,
            // using the same admission rule as the dock allocator.
            future.extend(stop.loads.iter().filter(|r| {
                r.limit != 0
                    && self
                        .index(r.to)
                        .and_then(|i| self.stops[i].dock(l))
                        .is_some_and(|dest| l.accepts(dest, r.item))
            }));
            let occupied = loads
                .iter()
                .filter(|s| !discharged.contains(&s.lane.to))
                .count()
                + future.iter().map(|r| usize::from(r.limit)).sum::<usize>();
            room = room.min(CAPACITY.saturating_sub(occupied));
        }
        room
    }
}

impl Trade {
    /// Preserve byte-for-byte slot metadata and legacy continuation checks
    /// until a plan actually needs the new wire format.
    pub(crate) fn pairs(&self) -> Option<LegacyTrade> {
        if !self.manual.is_empty()
            || !self.names.is_empty()
            || self.routes.values().any(|r| {
                r.revision != 1
                    || r.last_stop != 2
                    || r.stops.len() != 2
                    || r.stops[0].id != 1
                    || r.stops[1].id != 2
                    || !r.valid_plan()
                    // v12 reconstitutes transfer order from its fixed arrays.
                    // Preserve a player's other ordering on the v13 wire.
                    || {
                        let mut copy = r.clone();
                        for i in 0..2 {
                            copy.replace_leg(i, &r.legacy_leg(i).unwrap());
                        }
                        copy.stops != r.stops
                    }
            })
        {
            return None;
        }
        let routes = self
            .routes
            .iter()
            .map(|(&id, r)| {
                (
                    id,
                    Pair {
                        ports: [r.stops[0].port, r.stops[1].port],
                        legs: [0, 1].map(|i| r.legacy_leg(i).unwrap()),
                        paused: r.paused,
                    },
                )
            })
            .collect();
        Some(LegacyTrade {
            last: self.last,
            routes,
            assigned: self.assigned.clone(),
            pickups: self.pickups.clone(),
            loading: self.loading.clone(),
            interrupted: self.interrupted.clone(),
            supply: self.supply.clone(),
            review: self.review,
            imports: self.imports.clone(),
            aboard: self.aboard.clone(),
        })
    }
}
