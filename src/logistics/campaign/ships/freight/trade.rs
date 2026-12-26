//! Player-defined routes. Road actors and the physical hold are shared
//! with automatic freight. Only the player's instructions and the history
//! needed to avoid re-export cycles belong to this extension.
use super::*;

mod direct;
pub use direct::{ShipOrder, TransferList};
mod plan;
mod supply;
pub(crate) use plan::LegacyTrade;
pub use plan::{MaritimeOrder, NameTarget, TradeRoute, TradeStop, Transfer};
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
    Manual,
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Assignment {
    route: u32,
    side: usize,
}

type Imports = BTreeMap<(FlagId, u8), BTreeMap<BTreeSet<Node>, u16>>;

#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub(crate) struct Trade {
    #[serde(skip)]
    pub(crate) manual: BTreeMap<usize, direct::Manual>,
    names: BTreeMap<NameTarget, Vec<u8>>,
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
    imports: Imports,
    aboard: BTreeMap<Receipt, BTreeSet<Node>>,
}

struct SupplyRequest {
    finite: usize,
    from: FlagId,
    items: Vec<(StockItem, usize, FlagId)>,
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
        if let Some(m) = f.trade.manual.get(&ship) {
            return if m.interrupted {
                Interrupted
            } else if v.sailing() {
                Sailing
            } else {
                Manual
            };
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

    pub fn can_assign(&self, net: &Network, ship: usize, id: u32) -> bool {
        self.maritime.assignable(net, ship, id)
    }
}

impl Fleet {
    fn assignments_reach(&self, net: &Network, id: u32, plan: &TradeRoute) -> bool {
        self.trade.assigned.iter().all(|(&i, a)| {
            a.route != id
                || self.vessels.get(i).is_some_and(|v| {
                    !v.expedition
                        && !v.loading()
                        && plan.ports().all(|p| self.can_dock(net, v.position(), p))
                })
        })
    }

    fn assignable(&self, net: &Network, i: usize, id: u32) -> bool {
        let Some(route) = self.trade.routes.get(&id) else {
            return false;
        };
        self.vessels.get(i).is_some_and(|v| {
            self.trade
                .manual
                .get(&i)
                .is_none_or(|m| m.available() && !v.sailing())
                && !v.expedition
                && !v.loading()
                && route.ports().all(|p| self.can_dock(net, v.position(), p))
        })
    }

    fn request(&self, l: &Logistics, i: usize, side: usize) -> Option<SupplyRequest> {
        let assignment = self.trade.assigned[&i];
        let route = &self.trade.routes[&assignment.route];
        if route.paused || self.trade.interrupted.contains(&assignment.route) {
            return None;
        }
        let stop = &route.stops[side];
        if stop.loads.is_empty() {
            return None;
        }
        let from = stop.dock(l)?;
        let mut items = Vec::new();
        let mut finite = 0;
        let held = match self.freight.trips.get(&i) {
            Some(Voyage::Delivery { loads, .. }) if assignment.side == side => loads.as_slice(),
            _ => &[],
        };
        let space = CAPACITY - held.iter().filter(|s| s.lane.to != from).count();
        for r in &stop.loads {
            let to = route.stops[route.index(r.to)?].dock(l)?;
            if !l.accepts(to, r.item) {
                continue;
            }
            let on_deck = held
                .iter()
                .filter(|s| s.lane == Lane { from, to } && s.cargo.item() == r.item)
                .count();
            let limit = if r.limit == 0 {
                CAPACITY
            } else {
                usize::from(r.limit).saturating_sub(on_deck)
            };
            // The same space test must govern empty positioning, road
            // demand and boarding. A through instruction with no usable
            // slots must not pin the ship ahead of a full finite pickup.
            let limit = limit.min(route.room(l, side, to, &[]));
            if limit != 0 {
                finite += usize::from(r.limit != 0);
                items.push((r.item, limit, to));
            }
        }
        // Per-type priorities apply across destinations, not per receiver.
        items.sort_by_key(|&(item, _, to)| {
            let id = route
                .stops
                .iter()
                .find(|s| s.port == l.store(to).position)
                .unwrap()
                .id;
            (
                stop.limit(id, item) == Some(0),
                match item {
                    StockItem::Ware(m) => l.transport_rank(m),
                    StockItem::Worker(_) => 0,
                },
                kind(item),
                id,
            )
        });
        (space > 0 && !items.is_empty()).then_some(SupplyRequest {
            finite,
            from,
            items,
            space,
        })
    }

    fn supply_requests(&self, _net: &Network, l: &Logistics) -> Vec<SupplyRequest> {
        let mut requests = Vec::new();
        for (&i, a) in &self.trade.assigned {
            for side in 0..self.trade.routes[&a.route].stops.len() {
                let Some(mut req) = self.request(l, i, side) else {
                    continue;
                };
                // Reserve a share of the inland budget for finite shipments.
                // Abundant unrestricted dock stock cannot consume that credit.
                if req.finite != 0 && req.finite < req.items.len() {
                    let items = req.items.split_off(req.finite);
                    let total = req.items.iter().map(|(_, limit, _)| limit).sum::<usize>();
                    let space = req.space.saturating_sub(total);
                    req.space -= space;
                    let from = req.from;
                    requests.push(req);
                    if space > 0 {
                        requests.push(SupplyRequest {
                            finite: 0,
                            from,
                            items,
                            space,
                        });
                    }
                } else {
                    requests.push(req);
                }
            }
        }
        requests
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

    fn collect(imports: &mut Imports, l: &Logistics, lane: Lane, cargo: Cargo) -> BTreeSet<Node> {
        Self::take_history(imports, l, lane.from, Some(lane.to), cargo)
    }

    fn take_history(
        imports: &mut Imports,
        l: &Logistics,
        from: FlagId,
        to: Option<FlagId>,
        cargo: Cargo,
    ) -> BTreeSet<Node> {
        let mut path = BTreeSet::new();
        if let Some(groups) = imports.get_mut(&(from, kind(cargo.item()))) {
            if let Some((visited, count)) = groups
                .iter_mut()
                .find(|(v, n)| **n > 0 && to.is_none_or(|f| !v.contains(&l.store(f).position)))
            {
                path.clone_from(visited);
                *count -= 1;
            }
        }
        path.insert(l.store(from).position);
        path
    }

    pub(super) fn delivered(&mut self, l: &Logistics, f: FlagId, cargo: Cargo) {
        Self::deposit(&mut self.aboard, &mut self.imports, l, f, cargo);
    }

    fn deposit(
        aboard: &mut BTreeMap<Receipt, BTreeSet<Node>>,
        imports: &mut Imports,
        l: &Logistics,
        f: FlagId,
        cargo: Cargo,
    ) {
        if let Some(mut path) = aboard.remove(&cargo.id()) {
            path.remove(&l.store(f).position);
            if !path.is_empty() {
                *imports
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

    fn trade_available(
        &self,
        net: &Network,
        l: &Logistics,
        f: FlagId,
        to: FlagId,
        item: StockItem,
    ) -> usize {
        let available = self.stock_excluding(l, f, item, Some(l.store(to).position));
        if available == 0 {
            return 0;
        }
        let dock_need: usize = self
            .expedition_needs()
            .filter(|&(port, wanted, _)| port == f && wanted == item)
            .map(|(_, _, n)| n)
            .sum();
        let available = available.min(
            match item {
                StockItem::Ware(m) => l.stock_left(l.store(f), m),
                StockItem::Worker(j) => usize::from(l.store(f).stock.workers[j as usize]),
            }
            .saturating_sub(dock_need),
        );
        let StockItem::Ware(m) = item else {
            return available;
        };
        // Dock stock used to bypass the local-needs check in inland
        // procurement. Recheck free stock after each actual withdrawal.
        // Price the shortfall once across connected stores, even when
        // several scheduled ships are competing at different harbors.
        let district = net.freight_component(f, &l.load);
        let meals = economy::FOOD.contains(&m);
        let mut needed = 0;
        for &gate in &l.works.consumers[m as usize] {
            if net.freight_component(gate, &l.load) == district && l.management().ordering(gate) {
                let b = &l.works.buildings[&gate];
                if b.stage == Stage::Ready && !matches!(m, Material::Stone | Material::Coin) {
                    needed += usize::from(b.deficit(m));
                }
            }
        }
        if needed == 0 {
            return available;
        }
        let mut supply = 0;
        for d in l
            .depots()
            .filter(|d| net.freight_component(d.flag, &l.load) == district)
        {
            supply += if meals {
                economy::FOOD
                    .iter()
                    .map(|&food| l.stock_left(d, food))
                    .sum::<usize>()
            } else {
                l.stock_left(d, m)
            };
        }
        available.min(supply.saturating_sub(needed + dock_need))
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
                let mut through = Vec::new();
                for s in loads {
                    if s.lane.from == f && self.freight.room(l, f, s.cargo.item()) > 0 {
                        self.trade.delivered(l, f, s.cargo);
                        s.cargo.store(l, f);
                    } else {
                        through.push(s);
                    }
                }
                if !through.is_empty() {
                    self.freight.trips.insert(
                        i,
                        Voyage::Delivery {
                            port: Some(f),
                            loads: through,
                        },
                    );
                    self.motion.awake.insert(i);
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
                let (id, mut route) = if let Ports(id, _) = action {
                    let r = self
                        .trade
                        .routes
                        .get(&id)
                        .filter(|r| r.stops.len() == 2)
                        .ok_or(MISSING)?;
                    (id, r.clone())
                } else {
                    let mut r = TradeRoute::default();
                    for p in ports {
                        r.add(p);
                    }
                    (self.trade.last.checked_add(1).ok_or(MISSING)?, r)
                };
                for (s, p) in route.stops.iter_mut().zip(ports) {
                    s.port = p;
                }
                self.apply_plan(net, l, id, route)?;
            }
            Assign(index, next) => self.assign(net, l, usize::from(index), next)?,
            Set(id, side, ..) | AllGoods(id, side, _) | Wait(id, side, _) => {
                let side = usize::from(side);
                let mut leg = self
                    .trade
                    .routes
                    .get(&id)
                    .and_then(|r| r.legacy_leg(side))
                    .ok_or(MISSING)?;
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
                let r = self.trade.routes.get_mut(&id).unwrap();
                r.replace_leg(side, &leg);
                r.revision = r.revision.saturating_add(1);
            }
            Pause(id, paused) => {
                let r = self.trade.routes.get_mut(&id).ok_or(MISSING)?;
                r.paused = paused;
                r.revision = r.revision.saturating_add(1);
                if paused {
                    self.release_service(l, id, None);
                }
            }
            Delete(id) => {
                self.trade.routes.remove(&id).ok_or(MISSING)?;
                self.trade.names.remove(&NameTarget::Route(id));
                self.release_service(l, id, None);
                self.trade.assigned.retain(|_, a| a.route != id);
                self.trade.interrupted.remove(&id);
            }
        }
        self.review_orders(net, l);
        Ok(())
    }

    fn review_orders(&mut self, net: &Network, l: &mut Logistics) {
        self.trade.reconcile(l);
        self.trade.review = true;
        self.attract(net, l);
    }

    fn assign(
        &mut self,
        net: &Network,
        l: &mut Logistics,
        i: usize,
        next: Option<u32>,
    ) -> Result<(), &'static str> {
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
            self.trade.manual.remove(&i);
            // A loaded automatic voyage may finish, an empty call
            // must not take more stock after explicit assignment.
            if matches!(self.freight.trips.get(&i), Some(Voyage::Pickup(_))) {
                self.freight.trips.remove(&i);
                self.vessels[i].trip.route.clear();
            }
            self.trade.assigned.insert(i, Assignment { route, side: 0 });
        }
        Ok(())
    }

    pub(in crate::logistics::campaign) fn interrupt_trade(
        &mut self,
        net: &Network,
        l: &mut Logistics,
        n: Node,
        f: FlagId,
    ) {
        self.lost_dock(f);
        self.trade.imports.retain(|&(at, _), _| at != f);
        let dead: Vec<_> = self
            .trade
            .routes
            .iter()
            .filter(|(_, r)| r.ports().any(|p| p == n))
            .map(|(&id, _)| id)
            .collect();
        let lost_route = !dead.is_empty();
        for id in dead {
            self.trade.interrupted.insert(id);
            self.release_service(l, id, None);
            self.trade.review = true;
        }
        self.cancel_supply(l);
        // Losing B also invalidates A -> C bookings of an A-B-C service.
        // Reconcile before this tick can be saved, preserving shared orders.
        if lost_route {
            self.attract(net, l);
        }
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
            .any(|r| r.ports().any(|p| self.same_sea(net, port, p)))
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
            .retain(|id| !self.trade.routes[id].open(l));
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
        let at = self.vessels[i].position();
        self.trade.pickups.remove(&i);
        let mut side = a.side;
        let has_stock = |s| {
            self.request(l, i, s).is_some_and(|req| {
                req.items
                    .iter()
                    .any(|&(item, _, to)| self.trade_available(net, l, req.from, to, item) > 0)
            })
        };
        if !loading && !has_stock(side) {
            if !(1..r.stops.len()).any(|k| has_stock((side + k) % r.stops.len())) {
                return;
            }
            // Follow the cycle even on empty positioning legs.
            if territory::distance(net.base.world, at, r.stops[side].port) <= 2
                || r.stops.len() == 2
            {
                side = r.successor(side);
            }
        }
        let stop = &r.stops[side];
        let Some(from) = stop.dock(l) else {
            return;
        };
        self.trade.assigned.get_mut(&i).unwrap().side = side;
        if territory::distance(net.base.world, at, stop.port) > 2 {
            if let Some(path) = self.sea_route(net, at, stop.port) {
                self.trade.pickups.insert(i, from);
                self.sail(i, path);
            }
            return;
        }
        let request = self.request(l, i, side);
        let mut loads = match self.freight.trips.remove(&i) {
            Some(Voyage::Delivery { loads, .. }) => loads,
            _ => Vec::new(),
        };
        if loads
            .iter()
            .any(|s| s.lane.from == from && !l.accepts(s.lane.to, s.cargo.item()))
        {
            self.freight.trips.insert(
                i,
                Voyage::Delivery {
                    port: Some(from),
                    loads,
                },
            );
            self.release_loading(l, i);
            return;
        }
        if let Some(req) = request {
            for (item, limit, to) in req.items {
                if loads.len() == CAPACITY {
                    break;
                }
                let lane = Lane { from, to };
                let room = r.room(l, side, to, &loads);
                let count = limit
                    .min(room)
                    .min(self.trade_available(net, l, from, to, item));
                for _ in 0..count {
                    let cargo = Freight::withdraw(l, from, item);
                    let path = Trade::collect(&mut self.trade.imports, l, lane, cargo);
                    self.trade.aboard.insert(cargo.id(), path);
                    loads.push(Shipment {
                        lane,
                        target: to,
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
        let next = r.successor(side);
        let missing = stop.loads.iter().any(|rule| {
            let Some(lane) = r.lane(l, side, rule.to) else {
                return false;
            };
            l.accepts(lane.to, rule.item)
                && (rule.limit == 0
                    || loads
                        .iter()
                        .filter(|s| s.lane == lane && s.cargo.item() == rule.item)
                        .count()
                        < usize::from(rule.limit))
                && r.room(l, side, lane.to, &loads) > 0
        });
        let port = if stop.wait && missing {
            self.trade.loading.insert(i);
            Some(from)
        } else {
            self.trade.loading.remove(&i);
            let stop = &r.stops[next];
            let port = stop.dock(l);
            if let Some(path) = self.sea_route(net, at, stop.port) {
                self.trade.assigned.get_mut(&i).unwrap().side = next;
                self.sail(i, path);
                port
            } else {
                None
            }
        };
        self.freight
            .trips
            .insert(i, Voyage::Delivery { port, loads });
    }

    pub(in crate::logistics::campaign) fn valid_trade(&self, net: &Network, l: &Logistics) -> bool {
        let t = &self.trade;
        let w = net.base.world;
        let marker = |&p: &Node| w.wrap(p) == p && w.harbor(p);
        if !self.valid_manual(w, l)
            || t.names.iter().any(|(key, n)| {
                !plan::valid_name(n)
                    || match key {
                        NameTarget::Route(id) => !t.routes.contains_key(id),
                        NameTarget::Ship(i) => *i >= self.vessels.len(),
                        NameTarget::Harbor(p) => !marker(p),
                    }
            })
            || t.routes.iter().any(|(&id, r)| {
                id == 0
                    || id > t.last
                    || r.revision == 0
                    || !r.valid_plan()
                    || !r.ports().all(|p| marker(&p))
                    || self.common_dock(net, r.ports()).is_none()
                    || (!r.open(l) && !t.interrupted.contains(&id))
            })
        {
            return false;
        }
        if t.interrupted.iter().any(|id| !t.routes.contains_key(id))
            || t.assigned.iter().any(|(&i, a)| {
                !self.assignable(net, i, a.route)
                    || a.side >= t.routes[&a.route].stops.len()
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
                || t.routes[&a.route].stops[a.side].dock(l) != Some(f)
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
            let stop = &route.stops[a.side];
            if self.vessels[*i].sailing()
                || stop.dock(l) != Some(*f)
                || route.paused
                || !stop.wait
                || loads.len() >= CAPACITY
                || loads.iter().any(|s| {
                    if !t.aboard.contains_key(&s.cargo.id()) {
                        return true;
                    }
                    let Some(dest) = route.stops.iter().find(|d| d.dock(l) == Some(s.lane.to))
                    else {
                        return true;
                    };
                    s.lane.from == *f
                        && stop.limit(dest.id, s.cargo.item()).is_none_or(|max| {
                            max > 0
                                && loads
                                    .iter()
                                    .filter(|other| {
                                        other.lane == s.lane && other.cargo.item() == s.cargo.item()
                                    })
                                    .count()
                                    > usize::from(max)
                        })
                })
            {
                return false;
            }
        }
        for trip in self.freight.trips.values() {
            if let Voyage::Delivery { loads, .. } = trip {
                let commercial = |s: &Shipment| t.aboard.contains_key(&s.cargo.id());
                if loads.iter().any(commercial)
                    && loads
                        .iter()
                        .any(|s| !commercial(s) || s.target != s.lane.to || s.export)
                {
                    return false;
                }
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
            .chain(
                t.manual
                    .values()
                    .flat_map(|m| m.cargo.iter().map(|c| c.id())),
            )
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

impl Fleet {
    /// Commercial cargo keeps its original source and destination flags
    /// through every intervening call. A changed assignment cannot rewrite
    /// them. Once no viable plan remains, finish outstanding deliveries
    /// directly before falling back to ordinary lost-port recovery.
    pub(super) fn trade_arrival(
        &mut self,
        net: &Network,
        l: &mut Logistics,
        i: usize,
        port: Option<FlagId>,
        loads: &mut Vec<Shipment>,
    ) -> bool {
        if !loads
            .first()
            .is_some_and(|s| self.trade.aboard.contains_key(&s.cargo.id()))
        {
            return false;
        }
        if let Some(f) = port {
            if self.discharge(net, l, i, f, loads, true) {
                return true;
            }
        }
        if loads.is_empty() {
            return true;
        }
        if let Some(a) = self.trade.assigned.get(&i) {
            let r = &self.trade.routes[&a.route];
            if !r.paused
                && !self.trade.interrupted.contains(&a.route)
                && port.is_some()
                && port == r.stops[a.side].dock(l)
                && loads.iter().all(|s| {
                    Some(s.lane.to) != port
                        && r.stops.iter().any(|d| d.dock(l) == Some(s.lane.to))
                        && l.accepts(s.lane.to, s.cargo.item())
                })
            {
                self.trade.loading.insert(i);
                self.freight.trips.insert(
                    i,
                    Voyage::Delivery {
                        port,
                        loads: std::mem::take(loads),
                    },
                );
                return true;
            }
        }
        let pos = self.vessels[i].position();
        for s in loads.iter() {
            let f = s.lane.to;
            if let Some(p) = harbor(l, f).filter(|_| l.accepts(f, s.cargo.item())) {
                if let Some(path) = self.sea_route(net, pos, p) {
                    self.sail(i, path);
                    self.freight.trips.insert(
                        i,
                        Voyage::Delivery {
                            port: Some(f),
                            loads: std::mem::take(loads),
                        },
                    );
                    return true;
                }
            }
        }
        false
    }
}
