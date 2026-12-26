//! Player-defined routes. Road actors and the physical hold are shared
//! with automatic freight. Only the player's instructions and the history
//! needed to avoid re-export cycles belong to this extension.
use super::*;

mod supply;
use supply::Supply;

pub const SHIP_CAPACITY: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TradeOrder {
    Create([Node; 2]),
    Ports(u32, [Node; 2]),
    Set(u32, u8, StockItem, Option<u8>),
    AllGoods(u32, u8, bool),
    Wait(u32, u8, bool),
    Pause(u32, bool),
    Delete(u32),
    Assign(u16, Option<u32>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TradeStatus {
    Free,
    Expedition,
    Freight,
    Waiting,
    Loading,
    Sailing,
    Paused,
    Interrupted,
}

#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TradeLeg {
    // None excludes an item, zero admits it without a per-item ceiling.
    goods: [Option<u8>; 31],
    people: [Option<u8>; 30],
    pub wait: bool,
}

impl TradeLeg {
    pub fn limit(&self, item: StockItem) -> Option<u8> {
        match item {
            StockItem::Ware(m) => self.goods[m as usize],
            StockItem::Worker(j) => self.people[j as usize],
        }
    }

    fn set(&mut self, item: StockItem, value: Option<u8>) {
        match item {
            StockItem::Ware(m) => self.goods[m as usize] = value,
            StockItem::Worker(j) => self.people[j as usize] = value,
        }
    }

    fn quantities(&self) -> (usize, bool) {
        let mut total = 0;
        let mut unlimited = false;
        for &n in self.goods.iter().chain(&self.people).flatten() {
            total += usize::from(n);
            unlimited |= n == 0;
        }
        (total, unlimited)
    }

    fn valid(&self) -> bool {
        let (total, unlimited) = self.quantities();
        total + usize::from(unlimited) <= CAPACITY
    }

    pub fn fits(&self, item: StockItem, limit: Option<u8>) -> bool {
        let mut proposed = self.clone();
        proposed.set(item, limit);
        proposed.valid()
    }

    /// Full means the configured finite total, or the physical hold when
    /// any selection can expand to fill the rest.
    pub fn capacity(&self) -> usize {
        let (total, unlimited) = self.quantities();
        if unlimited {
            CAPACITY
        } else {
            total
        }
    }

    fn items(&self, l: &Logistics) -> Vec<(StockItem, usize)> {
        let mut items: Vec<_> = Material::ALL
            .into_iter()
            .map(StockItem::Ware)
            .chain(Job::ALL.into_iter().map(StockItem::Worker))
            .filter_map(|item| Some((item, usize::from(self.limit(item)?))))
            .collect();
        // Allocate explicit quantities first. Preserve Gold's transport
        // ordering within each class, then the stable catalogue order.
        items.sort_by_key(|&(item, n)| {
            (
                n == 0,
                match item {
                    StockItem::Ware(m) => l.transport_rank(m),
                    StockItem::Worker(_) => 0,
                },
            )
        });
        for (_, n) in &mut items {
            if *n == 0 {
                *n = CAPACITY;
            }
        }
        items
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TradeRoute {
    pub ports: [Node; 2],
    pub legs: [TradeLeg; 2],
    pub paused: bool,
}

impl TradeRoute {
    fn lane(&self, l: &Logistics, side: usize) -> Option<Lane> {
        let port = |p| {
            let d = l.depot_at(p)?;
            (d.owner == l.depot.owner && harbor(l, d.flag) == Some(p)).then_some(d.flag)
        };
        Some(Lane {
            from: port(self.ports[side])?,
            to: port(self.ports[1 - side])?,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Assignment {
    route: u32,
    side: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub(crate) struct Trade {
    last: u32,
    routes: BTreeMap<u32, TradeRoute>,
    pub(super) assigned: BTreeMap<usize, Assignment>,
    pub(super) pickups: BTreeMap<usize, FlagId>,
    pub(super) loading: BTreeSet<usize>,
    interrupted: BTreeSet<u32>,
    supply: Supply,
    review: bool,
    // At a port identical items are counts. Preserve groups with the same
    // visited ports until local consumption, or a further sea crossing.
    imports: BTreeMap<(FlagId, u8), BTreeMap<BTreeSet<Node>, u16>>,
    aboard: BTreeMap<Receipt, BTreeSet<Node>>,
}

struct SupplyRequest {
    lane: Lane,
    items: Vec<(StockItem, usize)>,
    space: usize,
}

impl Campaign {
    pub fn trade_routes(&self) -> &BTreeMap<u32, TradeRoute> {
        &self.maritime.trade.routes
    }

    pub fn next_trade_id(&self) -> u32 {
        self.maritime.trade.last.saturating_add(1)
    }

    pub fn assigned_route(&self, ship: usize) -> Option<u32> {
        self.maritime.trade.assigned.get(&ship).map(|a| a.route)
    }

    pub fn trade_status(&self, ship: usize) -> TradeStatus {
        use TradeStatus::*;
        let f = &self.maritime;
        let Some(v) = f.vessels.get(ship) else {
            return Interrupted;
        };
        if v.expedition || v.loading() {
            return Expedition;
        }
        let Some(id) = self.assigned_route(ship) else {
            return if f.busy(ship) { Freight } else { Free };
        };
        if f.trade.interrupted.contains(&id) {
            return Interrupted;
        }
        if f.trade.routes[&id].paused {
            return Paused;
        }
        if f.trade.loading.contains(&ship) {
            return Loading;
        }
        if v.sailing() {
            return Sailing;
        }
        if f.freight.trips.contains_key(&ship) {
            return Interrupted;
        }
        Waiting
    }

    /// Geometry for the selector. The command separately validates both
    /// actual stores against the current settlement, including after edits.
    pub fn can_trade(&self, net: &Network, ports: [Node; 2]) -> bool {
        ports[0] != ports[1] && self.maritime.same_sea(net, ports[0], ports[1])
    }

    pub fn can_edit_trade(&self, net: &Network, id: u32, ports: [Node; 2]) -> bool {
        self.trade_routes().contains_key(&id)
            && self.can_trade(net, ports)
            && self.maritime.assignments_reach(net, id, ports)
    }

    pub fn can_assign(&self, net: &Network, ship: usize, id: u32) -> bool {
        self.maritime.assignable(net, ship, id)
    }
}

impl Fleet {
    fn assignments_reach(&self, net: &Network, id: u32, ports: [Node; 2]) -> bool {
        self.trade.assigned.iter().all(|(&i, a)| {
            a.route != id
                || ports
                    .iter()
                    .all(|&p| self.can_dock(net, self.vessels[i].position(), p))
        })
    }

    fn assignable(&self, net: &Network, i: usize, id: u32) -> bool {
        let Some(route) = self.trade.routes.get(&id) else {
            return false;
        };
        self.vessels.get(i).is_some_and(|v| {
            !v.expedition
                && !v.loading()
                && route
                    .ports
                    .iter()
                    .all(|&p| self.can_dock(net, v.position(), p))
        })
    }

    fn request(&self, l: &Logistics, i: usize, side: usize) -> Option<SupplyRequest> {
        let assignment = self.trade.assigned[&i];
        let route = &self.trade.routes[&assignment.route];
        if route.paused || self.trade.interrupted.contains(&assignment.route) {
            return None;
        }
        let lane = route.lane(l, side)?;
        let leg = &route.legs[side];
        let mut space = leg.capacity();
        let mut items = leg.items(l);
        if self.trade.loading.contains(&i) && assignment.side == side {
            for item in self.freight_manifest(i) {
                space = space.saturating_sub(1);
                if let Some((_, n)) = items.iter_mut().find(|(kind, _)| *kind == item) {
                    *n = n.saturating_sub(1);
                }
            }
        }
        items.retain(|&(item, n)| n > 0 && l.accepts(lane.to, item));
        (!items.is_empty() && space > 0).then_some(SupplyRequest { lane, items, space })
    }

    fn supply_requests(&self, _net: &Network, l: &Logistics) -> Vec<SupplyRequest> {
        self.trade
            .assigned
            .keys()
            .flat_map(|&i| (0..2).filter_map(move |side| self.request(l, i, side)))
            .collect()
    }
}

fn kind(item: StockItem) -> u8 {
    match item {
        StockItem::Ware(m) => m as u8,
        StockItem::Worker(j) => Material::ALL.len() as u8 + j as u8,
    }
}

fn inventory(d: &Depot, k: u8) -> Option<usize> {
    let i = k as usize;
    if i < Material::ALL.len() {
        Some(usize::from(d.stock.wares[i]))
    } else {
        d.stock
            .workers
            .get(i - Material::ALL.len())
            .copied()
            .map(usize::from)
    }
}

impl Trade {
    // At an aggregate warehouse count local usage against imported stock
    // first. Never block more than the stock physically present.
    fn reconcile(&mut self, l: &Logistics) {
        self.imports.retain(|&(f, k), groups| {
            let Some(mut left) = l.stores.get(&f).and_then(|d| inventory(d, k)) else {
                return false;
            };
            groups.retain(|_, count| {
                *count = (*count).min(left as u16);
                left -= usize::from(*count);
                *count != 0
            });
            !groups.is_empty()
        });
    }

    fn collect(&mut self, l: &Logistics, lane: Lane, cargo: Cargo) {
        let mut path = BTreeSet::new();
        if let Some(groups) = self.imports.get_mut(&(lane.from, kind(cargo.item()))) {
            let dest = l.store(lane.to).position;
            if let Some((visited, count)) = groups
                .iter_mut()
                .find(|(v, n)| **n > 0 && !v.contains(&dest))
            {
                path.clone_from(visited);
                *count -= 1;
            }
        }
        path.insert(l.store(lane.from).position);
        self.aboard.insert(cargo.id(), path);
    }

    pub(super) fn delivered(&mut self, l: &Logistics, f: FlagId, cargo: Cargo) {
        if let Some(mut path) = self.aboard.remove(&cargo.id()) {
            path.remove(&l.store(f).position);
            if !path.is_empty() {
                *self
                    .imports
                    .entry((f, kind(cargo.item())))
                    .or_default()
                    .entry(path)
                    .or_default() += 1;
            }
        }
    }
}

impl Fleet {
    fn stock_excluding(
        &self,
        l: &Logistics,
        f: FlagId,
        item: StockItem,
        target: Option<Node>,
    ) -> usize {
        let d = l.store(f);
        let free = match item {
            StockItem::Ware(m) => l.stock_left(d, m),
            StockItem::Worker(j) => usize::from(d.stock.workers[j as usize]),
        };
        let blocked: usize = self
            .trade
            .imports
            .get(&(f, kind(item)))
            .into_iter()
            .flatten()
            .filter(|(visited, _)| target.is_none_or(|p| visited.contains(&p)))
            .map(|(_, n)| usize::from(*n))
            .sum();
        free.saturating_sub(blocked)
    }

    fn trade_stock(&self, l: &Logistics, f: FlagId, item: StockItem) -> usize {
        self.stock_excluding(l, f, item, None)
    }

    fn trade_available(&self, l: &Logistics, f: FlagId, to: FlagId, item: StockItem) -> usize {
        self.stock_excluding(l, f, item, Some(l.store(to).position))
    }

    fn cancel_pickup(&mut self, i: usize) {
        if self.trade.pickups.remove(&i).is_some() {
            // Complete the current edge even when a route is deleted.
            self.vessels[i].trip.route.clear();
        }
    }

    // Only a ship still tied up at its loading berth may give cargo back.
    // Once under way the delivery has its own immutable manifest.
    fn release_loading(&mut self, l: &mut Logistics, i: usize) {
        if !self.trade.loading.remove(&i) {
            return;
        }
        if let Some(Voyage::Delivery { port: Some(f), .. }) = self.freight.trips.get(&i) {
            let f = *f;
            if let Some(Voyage::Delivery { loads, .. }) = self.freight.trips.remove(&i) {
                for s in loads {
                    self.trade.delivered(l, f, s.cargo);
                    s.cargo.store(l, f);
                }
            }
        }
    }

    fn release_service(&mut self, l: &mut Logistics, id: u32, leg: Option<usize>) {
        let ships: Vec<_> = self
            .trade
            .assigned
            .iter()
            .filter(|(_, a)| a.route == id && leg.is_none_or(|s| s == a.side))
            .map(|(&i, _)| i)
            .collect();
        for i in ships {
            self.cancel_pickup(i);
            self.release_loading(l, i);
        }
    }

    pub(in crate::logistics::campaign) fn trade_order(
        &mut self,
        net: &Network,
        l: &mut Logistics,
        action: TradeOrder,
    ) -> Result<(), &'static str> {
        use TradeOrder::*;
        const MISSING: &str = "Unbekannte Handelsroute";
        match action {
            Create(ports) | Ports(_, ports) => {
                let route = TradeRoute {
                    ports,
                    legs: Default::default(),
                    paused: false,
                };
                if ports[0] == ports[1]
                    || route.lane(l, 0).is_none()
                    || !self.same_sea(net, ports[0], ports[1])
                {
                    return Err("Kein erreichbarer Zielhafen");
                }
                if let Ports(id, _) = action {
                    if !self.trade.routes.contains_key(&id) {
                        return Err(MISSING);
                    }
                    if !self.assignments_reach(net, id, ports) {
                        return Err("Schiff kann den Hafen nicht erreichen");
                    }
                    self.release_service(l, id, None);
                    self.trade.routes.get_mut(&id).unwrap().ports = ports;
                    self.trade.interrupted.remove(&id);
                } else {
                    self.trade.last = self
                        .trade
                        .last
                        .checked_add(1)
                        .ok_or("Keine Routennummer frei")?;
                    self.trade.routes.insert(self.trade.last, route);
                }
            }
            Assign(index, next) => {
                let i = usize::from(index);
                if self
                    .vessels
                    .get(i)
                    .is_none_or(|v| v.loading() || v.expedition)
                    || next.is_some_and(|id| !self.assignable(net, i, id))
                {
                    return Err("Schiff nicht verfügbar");
                }
                if self.trade.assigned.get(&i).map(|a| a.route) == next {
                    return Ok(());
                }
                self.cancel_pickup(i);
                self.release_loading(l, i);
                self.trade.assigned.remove(&i);
                if let Some(route) = next {
                    // A loaded automatic voyage may finish, an empty call
                    // must not take more stock after explicit assignment.
                    if matches!(self.freight.trips.get(&i), Some(Voyage::Pickup(_))) {
                        self.freight.trips.remove(&i);
                        self.vessels[i].trip.route.clear();
                    }
                    self.trade.assigned.insert(i, Assignment { route, side: 0 });
                }
            }
            Set(id, side, ..) | AllGoods(id, side, _) | Wait(id, side, _) => {
                let side = usize::from(side);
                let mut leg = self
                    .trade
                    .routes
                    .get(&id)
                    .and_then(|r| r.legs.get(side))
                    .ok_or(MISSING)?
                    .clone();
                match action {
                    Set(_, _, item, limit) => leg.set(item, limit),
                    AllGoods(_, _, all) => leg.goods.fill(all.then_some(0)),
                    Wait(_, _, wait) => leg.wait = wait,
                    _ => unreachable!(),
                }
                if !leg.valid() {
                    return Err("Laderaum zu klein");
                }
                if !matches!(action, Wait(..)) {
                    self.release_service(l, id, Some(side));
                }
                self.trade.routes.get_mut(&id).unwrap().legs[side] = leg;
            }
            Pause(id, paused) => {
                self.trade.routes.get_mut(&id).ok_or(MISSING)?.paused = paused;
                if paused {
                    self.release_service(l, id, None);
                }
            }
            Delete(id) => {
                self.trade.routes.remove(&id).ok_or(MISSING)?;
                self.release_service(l, id, None);
                self.trade.assigned.retain(|_, a| a.route != id);
                self.trade.interrupted.remove(&id);
            }
        }
        self.trade.reconcile(l);
        self.trade.review = true;
        self.attract(net, l);
        Ok(())
    }

    pub(in crate::logistics::campaign) fn interrupt_trade(
        &mut self,
        l: &mut Logistics,
        n: Node,
        f: FlagId,
    ) {
        self.trade.imports.retain(|&(at, _), _| at != f);
        let dead: Vec<_> = self
            .trade
            .routes
            .iter()
            .filter(|(_, r)| r.ports.contains(&n))
            .map(|(&id, _)| id)
            .collect();
        for id in dead {
            self.trade.interrupted.insert(id);
            self.release_service(l, id, None);
            self.trade.review = true;
        }
        self.cancel_supply(l);
    }
}

impl Fleet {
    /// A player network replaces automatic ordering on its sea only. An
    /// unfinished route already reserves its sea so that a ship cannot be
    /// commandeered between choosing the two ports and assigning a vessel.
    pub(super) fn managed_sea(&self, net: &Network, port: Node) -> bool {
        self.trade
            .routes
            .values()
            .any(|r| r.ports.iter().any(|&p| self.same_sea(net, port, p)))
    }

    pub(in crate::logistics::campaign) fn trade_policy_changed(&mut self, l: &mut Logistics) {
        self.cancel_supply(l);
        self.trade.review |= !self.trade.routes.is_empty();
    }

    pub(super) fn prune_trade(&mut self, l: &Logistics) {
        self.prune_supply(l);
    }

    pub(super) fn advance_trade(
        &mut self,
        net: &Network,
        l: &mut Logistics,
        pulse: bool,
        changed: bool,
    ) {
        let review = std::mem::take(&mut self.trade.review);
        if !review && (!pulse && !changed || self.trade.routes.is_empty()) {
            return;
        }
        self.trade.reconcile(l);
        self.trade
            .interrupted
            .retain(|id| self.trade.routes[id].lane(l, 0).is_none());
        if review {
            // Recover automatic stock still waiting for a carrier. Loaded
            // trips, including ones assigned by a previous route, finish.
            let manual: BTreeSet<_> = l
                .stores
                .iter()
                .filter(|(_, d)| self.managed_sea(net, d.position))
                .map(|(&f, _)| f)
                .collect();
            self.freight
                .retain_inland(l, |s, _| !manual.contains(&s.lane.from));
            self.freight.waiting.retain(|s| {
                if !manual.contains(&s.lane.from) {
                    return true;
                }
                s.cargo.store(l, s.lane.from);
                false
            });
            self.freight.trips.retain(|&i, t| {
                if matches!(t,Voyage::Pickup(lane) if manual.contains(&lane.from)) {
                    self.vessels[i].trip.route.clear();
                    false
                } else {
                    true
                }
            });
        }
        let mut ships: Vec<_> = self.trade.assigned.keys().copied().collect();
        // Keep a finite wait-for-full shipment together. Break other ties
        // by a rotating first turn rather than always serving the oldest ID.
        if !ships.is_empty() {
            let at = (l.tick / 100) as usize % ships.len();
            ships.rotate_left(at);
            ships.sort_by_key(|i| !self.trade.loading.contains(i));
        }
        for i in ships {
            self.serve_route(net, l, i);
        }
        self.trade.reconcile(l);
        if pulse || review {
            self.attract(net, l);
        }
    }

    fn serve_route(&mut self, net: &Network, l: &mut Logistics, i: usize) {
        let a = self.trade.assigned[&i];
        let r = &self.trade.routes[&a.route];
        let loading = self.trade.loading.contains(&i);
        if self.vessels[i].sailing()
            || (!loading && self.freight.trips.contains_key(&i))
            || r.paused
            || self.trade.interrupted.contains(&a.route)
        {
            return;
        }
        self.trade.pickups.remove(&i);
        let at = self.vessels[i].position();
        let w = net.base.world;
        // A refusal while loading puts the incomplete load back at the
        // same quay. After departure the normal diversion rules take over.
        if loading
            && self
                .freight_manifest(i)
                .iter()
                .any(|&item| r.lane(l, a.side).is_none_or(|p| !l.accepts(p.to, item)))
        {
            self.release_loading(l, i);
            return;
        }
        let mut side = a.side;
        let has_stock = |s| {
            self.request(l, i, s).is_some_and(|req| {
                req.items
                    .iter()
                    .any(|&(item, _)| self.trade_available(l, req.lane.from, req.lane.to, item) > 0)
            })
        };
        if !loading && !has_stock(side) {
            if !has_stock(1 - side) {
                return;
            }
            side = 1 - side;
        }
        let Some(lane) = r.lane(l, side) else {
            return;
        };
        let [from, to] = [r.ports[side], r.ports[1 - side]];
        self.trade.assigned.get_mut(&i).unwrap().side = side;
        if territory::distance(w, at, from) > 2 {
            if let Some(path) = self.sea_route(net, at, from) {
                self.trade.pickups.insert(i, lane.from);
                self.sail(i, path);
            }
            return;
        }
        let leg = &r.legs[side];
        let goal = leg.capacity();
        let wait = leg.wait;
        let request = self.request(l, i, side);
        let mut loads = match self.freight.trips.remove(&i) {
            Some(Voyage::Delivery { loads, .. }) => loads,
            _ => Vec::new(),
        };
        if let Some(req) = request {
            for (item, limit) in req.items {
                if loads.len() >= goal {
                    break;
                }
                let count = limit
                    .min(goal - loads.len())
                    .min(self.trade_available(l, lane.from, lane.to, item));
                for _ in 0..count {
                    let cargo = Freight::withdraw(l, lane.from, item);
                    self.trade.collect(l, lane, cargo);
                    loads.push(Shipment {
                        lane,
                        target: lane.to,
                        cargo,
                        since: l.tick,
                        export: false,
                    });
                }
            }
        }
        if loads.is_empty() {
            return;
        }
        let path = (!wait || loads.len() >= goal)
            .then(|| self.sea_route(net, at, to))
            .flatten();
        let port = if let Some(path) = path {
            self.trade.loading.remove(&i);
            self.trade.assigned.get_mut(&i).unwrap().side = 1 - side;
            self.sail(i, path);
            lane.to
        } else {
            self.trade.loading.insert(i);
            lane.from
        };
        self.freight.trips.insert(
            i,
            Voyage::Delivery {
                port: Some(port),
                loads,
            },
        );
    }

    pub(in crate::logistics::campaign) fn valid_trade(&self, net: &Network, l: &Logistics) -> bool {
        let t = &self.trade;
        let w = net.base.world;
        let marker = |&p: &Node| w.wrap(p) == p && w.harbor(p);
        if t.routes.iter().any(|(&id, r)| {
            id == 0
                || id > t.last
                || !r.ports.iter().all(marker)
                || r.ports[0] == r.ports[1]
                || !r.legs.iter().all(TradeLeg::valid)
                || !self.same_sea(net, r.ports[0], r.ports[1])
                || (r.lane(l, 0).is_none() && !t.interrupted.contains(&id))
        }) {
            return false;
        }
        if t.interrupted.iter().any(|id| !t.routes.contains_key(id))
            || t.assigned.iter().any(|(&i, a)| {
                a.side > 1
                    || !self.assignable(net, i, a.route)
                    || matches!(self.freight.trips.get(&i), Some(Voyage::Pickup(_)))
            })
        {
            return false;
        }
        // Only a valid assignment may provide indices for the checks below.
        for (&i, &f) in &t.pickups {
            let Some(a) = t.assigned.get(&i) else {
                return false;
            };
            let v = &self.vessels[i];
            let end = v.trip.route.back().copied().unwrap_or(v.position());
            if self.freight.trips.contains_key(&i)
                || t.routes[&a.route]
                    .lane(l, a.side)
                    .is_none_or(|p| p.from != f)
                || territory::distance(w, end, l.store(f).position) > 2
            {
                return false;
            }
        }
        for i in &t.loading {
            let Some(a) = t.assigned.get(i) else {
                return false;
            };
            let Some(Voyage::Delivery {
                port: Some(f),
                loads,
            }) = self.freight.trips.get(i)
            else {
                return false;
            };
            let route = &t.routes[&a.route];
            let Some(lane) = route.lane(l, a.side) else {
                return false;
            };
            let leg = &route.legs[a.side];
            if self.vessels[*i].sailing()
                || lane.from != *f
                || route.paused
                || !leg.wait
                || loads.len() >= leg.capacity()
                || loads.iter().any(|s| {
                    s.lane != lane
                        || !t.aboard.contains_key(&s.cargo.id())
                        || leg.limit(s.cargo.item()).is_none_or(|max| {
                            max > 0
                                && loads
                                    .iter()
                                    .filter(|other| other.cargo.item() == s.cargo.item())
                                    .count()
                                    > usize::from(max)
                        })
                })
            {
                return false;
            }
        }
        let onboard: BTreeSet<_> = self
            .freight
            .trips
            .values()
            .flat_map(|trip| match trip {
                Voyage::Delivery { loads, .. } => loads.as_slice(),
                Voyage::Pickup(_) => &[],
            })
            .map(|s| s.cargo.id())
            .collect();
        t.imports.iter().all(|(&(f, k), groups)| {
            harbor(l, f).is_some()
                && inventory(l.store(f), k).is_some()
                && groups
                    .iter()
                    .all(|(path, &n)| n > 0 && !path.is_empty() && path.iter().all(marker))
        }) && t
            .aboard
            .iter()
            .all(|(id, path)| !path.is_empty() && path.iter().all(marker) && onboard.contains(id))
            && self.valid_supply(l)
    }
}
