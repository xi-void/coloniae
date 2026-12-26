//! Landward orders for dedicated routes. The reservation, carrier or
//! walking settler remains the sole physical owner until entry into stock.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Booking {
    lane: Lane,
    cargo: Cargo,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Supply {
    pending: Vec<Booking>,
}

impl Booking {
    fn live(self, l: &Logistics) -> bool {
        self.lane.from != self.lane.to
            && harbor(l, self.lane.from).is_some()
            && harbor(l, self.lane.to).is_some()
            && l.accepts(self.lane.from, self.cargo.item())
            && l.accepts(self.lane.to, self.cargo.item())
            && self.cargo.on_road(l, self.lane.from)
    }

    fn reserved(self, l: &Logistics) -> Option<(WareId, FlagId)> {
        if let Cargo::Ware(id, m, _) = self.cargo {
            let v = l.wares.get(&id)?;
            if v.location == Location::Reserved
                && v.to_building
                && v.target == self.lane.from
                && v.material == m
            {
                return Some((id, v.source));
            }
        }
        None
    }
}

type Counts = BTreeMap<(FlagId, u8), usize>;

/// Simulate the same group order as Trade::collect. A unit that visited
/// both A and B may supply C but must reduce neither A's nor B's already
/// restricted allowance. Ordinary units spend every lane's allowance.
struct DockStock<'a> {
    local_used: usize,
    imports: Vec<(&'a BTreeSet<Node>, usize, usize)>,
}

impl DockStock<'_> {
    fn credit(&mut self, to: Node, available: usize, limit: usize) -> usize {
        let spent = self.local_used
            + self
                .imports
                .iter()
                .filter(|(visited, _, _)| !visited.contains(&to))
                .map(|(_, _, n)| n)
                .sum::<usize>();
        let n = limit.min(available.saturating_sub(spent));
        let mut left = n;
        for (visited, total, used) in &mut self.imports {
            if !visited.contains(&to) {
                let taken = left.min(*total - *used);
                *used += taken;
                left -= taken;
            }
        }
        self.local_used += left;
        n
    }
}

// Costs are valid only in this call. No carrier moves while orders are made.
#[derive(Default)]
struct Roads(BTreeMap<(FlagId, FlagId, bool), Option<u32>>);

impl Roads {
    fn cost(
        &mut self,
        net: &Network,
        l: &Logistics,
        from: FlagId,
        to: FlagId,
        item: StockItem,
    ) -> Option<u32> {
        let goods = matches!(item, StockItem::Ware(_));
        *self.0.entry((from, to, goods)).or_insert_with(|| {
            if goods {
                Some(net.freight(from, to, &l.load)?.cost)
            } else {
                Some(net.route(from, to, Mode::Walk).ok()?.route?.cost)
            }
        })
    }
}

/// Local needs which are not covered by an actual reservation yet.
/// Callers spend each need once, even with multiple reachable suppliers.
fn local_needs(l: &Logistics, net: &Network, item: StockItem) -> Vec<(FlagId, usize)> {
    let mut needs = Vec::new();
    match item {
        StockItem::Ware(m) => {
            let i = m as usize;
            for &f in &l.works.consumers[i] {
                if !l.management().ordering(f) {
                    continue;
                }
                let b = &l.works.buildings[&f];
                let limit = if b.stage == Stage::Construction {
                    b.cost(m) - b.built[i]
                } else {
                    b.kind.capacity(m)
                };
                needs.push((f, usize::from(limit - b.stock[i] - b.inbound[i])));
            }
        }
        StockItem::Worker(job) => {
            for &f in &l.works.vacant {
                let b = &l.works.buildings[&f];
                if b.job() == job || (b.job() == Job::Private && Job::RANKS.contains(&job)) {
                    needs.push((f, 1));
                }
            }
            if job == Job::Helper {
                needs.extend(
                    l.needed
                        .iter()
                        .filter_map(|&r| Some((net.road(r)?.from, 1))),
                );
            }
            if job == Job::Donkey {
                for &r in &net.state.usage.improved {
                    if !l.donkeys.contains_key(&r) && l.load.staffed(r) {
                        needs.push((net.road(r).unwrap().from, 1));
                    }
                }
            }
        }
    }
    needs
}

fn release(l: &mut Logistics, cancel: BTreeSet<WareId>) {
    if !cancel.is_empty() {
        // The recipient is a depot, so there is no consumer inbound
        // counter to undo. A worker or a carried load stays on land.
        l.requests.retain(|id| !cancel.contains(id));
        for id in cancel {
            l.wares.remove(&id);
        }
    }
}

impl Fleet {
    /// Policy changes and lost ports can precede the next harbor pulse.
    /// Release the warehouse reservation before removing its booking.
    pub(super) fn cancel_supply(&mut self, l: &mut Logistics) {
        let mut cancel = BTreeSet::new();
        self.trade.supply.pending.retain(|p| {
            if p.live(l) {
                return true;
            }
            if let Some((id, _)) = p.reserved(l) {
                cancel.insert(id);
            }
            false
        });
        release(l, cancel);
    }

    pub(super) fn prune_supply(&mut self, l: &Logistics) {
        self.trade.supply.pending.retain(|p| p.live(l));
    }

    pub(super) fn valid_supply(&self, l: &Logistics) -> bool {
        let mut seen = BTreeSet::new();
        self.trade.supply.pending.len()
            <= self
                .trade
                .assigned
                .values()
                .map(|a| self.trade.routes[&a.route].stops.len())
                .sum::<usize>()
                * CAPACITY
            && self.trade.supply.pending.iter().all(|p| {
                let id = p.cargo.id();
                p.live(l)
                    && !matches!(p.cargo, Cargo::Ware(_, _, Some(_)))
                    && !self.freight.inland.contains_key(&id)
                    && seen.insert(id)
                    && self.trade.assigned.values().any(|a| {
                        self.trade.routes.get(&a.route).is_some_and(|r| {
                            !r.paused
                                && !self.trade.interrupted.contains(&a.route)
                                && r.stops.iter().enumerate().any(|(side, stop)| {
                                    stop.loads.iter().any(|rule| {
                                        rule.item == p.cargo.item()
                                            && r.lane(l, side, rule.to) == Some(p.lane)
                                    })
                                })
                        })
                    })
            })
    }

    pub(super) fn attract(&mut self, net: &Network, l: &mut Logistics) {
        let requests = self.supply_requests(net, l);
        self.procure(net, l, requests);
    }

    // Stock committed at a dock is also unavailable as inland supply for
    // another dock on the same road. Keep competing requests in ship order.
    fn credit_docks(&self, l: &Logistics, requests: &mut [SupplyRequest]) -> Counts {
        let mut docks = BTreeMap::new();
        for r in requests {
            let from = r.from;
            for (item, limit, dest) in &mut r.items {
                let to = *dest;
                if r.space == 0 {
                    break;
                }
                let key = (from, kind(*item));
                let stock = docks.entry(key).or_insert_with(|| DockStock {
                    local_used: 0,
                    imports: self
                        .trade
                        .imports
                        .get(&key)
                        .into_iter()
                        .flatten()
                        .map(|(visited, &n)| (visited, usize::from(n), 0))
                        .collect(),
                });
                let n = stock.credit(
                    l.store(to).position,
                    self.trade_available(l, from, to, *item),
                    r.space.min(*limit),
                );
                *limit -= n;
                r.space -= n;
            }
        }
        docks
            .into_iter()
            .map(|(key, stock)| (key, stock.local_used))
            .collect()
    }

    /// An edit can drop a booking while its porter or passenger is already
    /// on the road. Count those arrivals before sending another order for
    /// the same space. Do not claim ordinary road actors or their cargo.
    fn credit_arrivals(&self, l: &Logistics, requests: &mut [SupplyRequest], orders: &[Booking]) {
        let mut incoming = Counts::new();
        let mut people = false;
        let mut goods = false;
        for r in requests.iter().filter(|r| r.space != 0) {
            for &(item, max, _) in &r.items {
                if max != 0 {
                    incoming.insert((r.from, kind(item)), 0);
                    match item {
                        StockItem::Ware(_) => goods = true,
                        StockItem::Worker(_) => people = true,
                    }
                }
            }
        }
        if incoming.is_empty() {
            return;
        }
        let claimed: BTreeSet<_> = orders.iter().map(|p| p.cargo.id()).collect();
        let mut credit = |port, item, id| {
            if let Some(n) = incoming.get_mut(&(port, kind(item))) {
                if !claimed.contains(&id) && !self.freight.inland.contains_key(&id) {
                    *n += 1;
                }
            }
        };
        if goods {
            for (&id, v) in &l.wares {
                if v.to_building && v.location != Location::Reserved {
                    credit(v.target, StockItem::Ware(v.material), Receipt::Goods(id));
                }
            }
        }
        if people {
            for w in l.workers() {
                let port = match w.duty {
                    Duty::Transfer(to) => to,
                    Duty::Returning if !w.porter() => w.home,
                    _ => continue,
                };
                if w.job != Job::Builder || !self.voyages.preparing.contains_key(&port) {
                    credit(port, StockItem::Worker(w.job), Receipt::Person(w.id));
                }
            }
        }
        for (f, item, units) in self.expedition_needs() {
            if let Some(n) = incoming.get_mut(&(f, kind(item))) {
                *n = n.saturating_sub(units);
            }
        }
        for r in requests {
            for (item, limit, _) in &mut r.items {
                if let Some(n) = incoming.get_mut(&(r.from, kind(*item))) {
                    let credit = r.space.min(*limit).min(*n);
                    *n -= credit;
                    *limit -= credit;
                    r.space -= credit;
                }
            }
        }
    }

    fn surplus(
        &self,
        net: &Network,
        l: &Logistics,
        roads: &mut Roads,
        requests: &[SupplyRequest],
        orders: &[Booking],
        local_used: Counts,
    ) -> Counts {
        let items: BTreeMap<_, _> = requests
            .iter()
            .filter(|r| r.space > 0)
            .flat_map(|r| &r.items)
            .filter(|(_, n, _)| *n > 0)
            .map(|&(item, _, _)| (kind(item), item))
            .collect();
        // Reconsider existing reservations without canceling them first.
        // A live reservation keeps both its ID and its position in the FIFO.
        let mut held = BTreeMap::<_, usize>::new();
        let mut unsent = BTreeSet::new();
        for p in orders {
            if let Some((id, from)) = p.reserved(l) {
                *held.entry((from, kind(p.cargo.item()))).or_default() += 1;
                unsent.insert(id);
            }
        }
        let mut free = BTreeMap::new();
        for (k, item) in items {
            let mut sources = Vec::new();
            for d in l.depots() {
                let key = (d.flag, k);
                let mut n = self.trade_stock(l, d.flag, item);
                n = n.saturating_sub(local_used.get(&key).copied().unwrap_or(0));
                n += held.get(&key).copied().unwrap_or(0);
                if n != 0 {
                    sources.push(d.flag);
                    free.insert(key, n);
                }
            }
            if sources.is_empty() {
                continue;
            }

            let mut needs = local_needs(l, net, item);
            for (port, wanted, units) in self.expedition_needs() {
                if wanted != item {
                    // A preparation can still train a builder from a
                    // helper and hammer once its source door reopens.
                    if wanted == StockItem::Worker(Job::Builder)
                        && matches!(
                            item,
                            StockItem::Worker(Job::Helper) | StockItem::Ware(Material::Hammer)
                        )
                        && l.nearest(net, port, |d| d.stock.workers[Job::Builder as usize] > 0)
                            .is_none()
                    {
                        if let Some(source) = l.nearest(net, port, |d| {
                            d.stock.workers[HELPER] > 0
                                && d.stock.wares[Material::Hammer as usize] > 0
                        }) {
                            needs.push((source, units));
                        }
                    }
                    continue;
                }
                let incoming = match item {
                    StockItem::Ware(m) => l
                        .wares
                        .iter()
                        .filter(|(id, v)| {
                            v.to_building
                                && v.target == port
                                && v.material == m
                                && !unsent.contains(*id)
                        })
                        .count(),
                    StockItem::Worker(_) => 0,
                };
                if units > incoming {
                    needs.push((port, units - incoming));
                }
            }
            for (at, mut needed) in needs {
                let mut near: Vec<_> = sources
                    .iter()
                    .filter_map(|&f| {
                        if free[&(f, k)] == 0 {
                            return None;
                        }
                        Some((roads.cost(net, l, f, at, item)?, f))
                    })
                    .collect();
                near.sort_unstable();
                for (_, f) in near {
                    let n = free.get_mut(&(f, k)).unwrap();
                    let protected = (*n).min(needed);
                    *n -= protected;
                    needed -= protected;
                    if needed == 0 {
                        break;
                    }
                }
            }
        }

        free
    }

    fn procure(&mut self, net: &Network, l: &mut Logistics, mut requests: Vec<SupplyRequest>) {
        let mut orders = std::mem::take(&mut self.trade.supply.pending);
        if orders.is_empty() && requests.is_empty() {
            return;
        }
        let mut roads = Roads::default();
        let local_used = self.credit_docks(l, &mut requests);
        self.credit_arrivals(l, &mut requests, &orders);
        let mut free = self.surplus(net, l, &mut roads, &requests, &orders, local_used);

        // A load on the road takes precedence over an unlaunched order.
        // A manifest edit may redirect that same arrival to another ship.
        orders.sort_by_key(|p| p.reserved(l).is_some());
        let mut cancel = BTreeSet::new();
        for mut p in orders {
            let item = p.cargo.item();
            let reservation = p.reserved(l);
            let budget = reservation.map(|(_, source)| (source, kind(item)));
            let usable = p.live(l)
                && budget.is_none_or(|key| {
                    free.get(&key).is_some_and(|&n| n > 0)
                        && roads.cost(net, l, key.0, p.lane.from, item).is_some()
                });
            if usable {
                if let Some((lane, space, limit)) = requests.iter_mut().find_map(|r| {
                    if r.space == 0 || r.from != p.lane.from {
                        return None;
                    }
                    let (_, n, to) = r.items.iter_mut().find(|(i, n, _)| *i == item && *n > 0)?;
                    Some((
                        Lane {
                            from: r.from,
                            to: *to,
                        },
                        &mut r.space,
                        n,
                    ))
                }) {
                    *space -= 1;
                    *limit -= 1;
                    if let Some(key) = budget {
                        *free.get_mut(&key).unwrap() -= 1;
                    }
                    p.lane = lane;
                    self.trade.supply.pending.push(p);
                    continue;
                }
            }
            if let Some((id, _)) = reservation {
                cancel.insert(id);
            }
        }
        release(l, cancel);
        self.send_to_docks(net, l, roads, free, requests);
    }

    fn send_to_docks(
        &mut self,
        net: &Network,
        l: &mut Logistics,
        mut roads: Roads,
        mut free: Counts,
        requests: Vec<SupplyRequest>,
    ) {
        for r in requests {
            let dock = r.from;
            let mut space = r.space;
            for (item, limit, to) in r.items {
                if space == 0 {
                    break;
                }
                if limit == 0 || !l.accepts(dock, item) {
                    continue;
                }
                let k = kind(item);
                let mut near: Vec<_> = free
                    .iter()
                    .filter_map(|(&(source, i), &n)| {
                        if i != k || n == 0 || source == dock {
                            return None;
                        }
                        Some((roads.cost(net, l, source, dock, item)?, source))
                    })
                    .collect();
                near.sort_unstable();
                let mut needed = space.min(limit);
                for (_, source) in near {
                    let budget = free.get_mut(&(source, k)).unwrap();
                    let units = needed.min(*budget).min(self.trade_stock(l, source, item));
                    for _ in 0..units {
                        let cargo = match item {
                            StockItem::Ware(m) => {
                                let id = l.reserve(m, dock, true, l.tick);
                                l.wares.get_mut(&id).unwrap().source = source;
                                Cargo::Ware(id, m, None)
                            }
                            StockItem::Worker(job) => {
                                if l.exit_busy(source) {
                                    break;
                                }
                                // Only an existing worker can be exported.
                                l.store_mut(source).stock.workers[job as usize] -= 1;
                                let id = l.send_from(net, source, Duty::Transfer(dock), None);
                                l.workers.get_mut(&id).unwrap().job = job;
                                Cargo::Worker(id, job)
                            }
                        };
                        self.trade.supply.pending.push(Booking {
                            lane: Lane { from: dock, to },
                            cargo,
                        });
                        needed -= 1;
                        space -= 1;
                        *budget -= 1;
                    }
                    if needed == 0 {
                        break;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::{islands, road};
    use super::*;
    use Material::{Board, Hammer, Ore, Stone};
    use TradeOrder::*;

    #[test]
    fn channels_share_forwarded_stock_and_keep_the_oldest_live_reservations() {
        islands(|mut n, mut l, mut c, [a, b, d, _]| {
            road(&mut n, &mut l, a, 5);
            let f = &mut c.maritime;
            f.launch(Node { x: 22, y: 3 });
            let item = StockItem::Ware(Ore);
            let [origin, first, second] = [a, b, d].map(|p| l.store(p).position);
            l.depot.stock.wares[Ore as usize] = 64;
            l.store_mut(a).stock.wares[Ore as usize] = 5;
            // None may return to B. Only two may continue to D.
            f.trade.imports.insert(
                (a, kind(item)),
                BTreeMap::from([
                    (BTreeSet::from([first, second]), 3),
                    (BTreeSet::from([first]), 2),
                ]),
            );
            let ordinary = l.reserve(Ore, a, true, l.tick);
            for order in [
                Create([origin, first]),
                Set(1, 0, item, Some(0)),
                Assign(0, Some(1)),
                Create([origin, second]),
                Set(2, 0, item, Some(4)),
                Assign(1, Some(2)),
            ] {
                f.trade_order(&n, &mut l, order).unwrap();
            }
            assert_eq!(f.trade.supply.pending.len(), 42);
            assert_eq!(l.depot.stock.wares[Ore as usize], 64);
            assert_eq!(l.stock_left(&l.depot, Ore), 21);
            let initial = l.requests.clone();
            f.attract(&n, &mut l);
            assert_eq!(l.requests, initial);
            f.trade_order(&n, &mut l, Set(1, 0, item, Some(2))).unwrap();
            assert!(l.requests.iter().eq(initial.iter().take(5)));
            assert!(f.valid_supply(&l));

            assert!(l.manage(0, Manage::Storage(b, item, Policy::Stop)));
            f.cancel_supply(&mut l);
            assert_eq!(l.requests.len(), 3);
            f.trade_order(&n, &mut l, Pause(2, true)).unwrap();
            assert_eq!(l.requests, [ordinary]);
            assert_eq!(l.stock_left(&l.depot, Ore), 63);
        })
    }

    #[test]
    fn exports_leave_the_expedition_supplied_and_never_train_a_passenger() {
        islands(|mut n, mut l, mut c, [a, b, _, _]| {
            road(&mut n, &mut l, a, 5);
            l.depot.stock.workers[HELPER] = 3;
            l.depot.stock.wares[Hammer as usize] = 1;
            l.depot.stock.wares[Board as usize] = 7;
            l.depot.stock.wares[Stone as usize] = 6;
            let f = &mut c.maritime;
            let ports = [a, b].map(|p| l.store(p).position);
            f.prepare(&mut l, ports[0]).unwrap();
            for order in [
                Create(ports),
                Set(1, 0, StockItem::Worker(Job::Builder), Some(1)),
                Set(1, 0, StockItem::Worker(Job::Helper), Some(3)),
                Set(1, 0, StockItem::Ware(Board), Some(7)),
                Set(1, 0, StockItem::Ware(Stone), Some(6)),
                Set(1, 0, StockItem::Ware(Hammer), Some(1)),
                Assign(0, Some(1)),
                Wait(1, 0, true),
            ] {
                f.trade_order(&n, &mut l, order).unwrap();
            }
            assert_eq!(l.stock_left(&l.depot, Board), 4);
            assert_eq!(l.stock_left(&l.depot, Stone), 6);
            assert_eq!(l.stock_left(&l.depot, Hammer), 1);
            assert_eq!(l.depot.stock.workers[HELPER], 2);
            assert_eq!(l.production_stats().equipped[Hammer as usize], 0);
            let passenger = l.depot.gate.unwrap();
            assert_eq!(l.workers[&passenger].job, Job::Helper);
            f.trade_order(&n, &mut l, Delete(1)).unwrap();
            assert!(l.requests.is_empty());
            assert!(f.trade.supply.pending.is_empty());
            assert_eq!(l.workers[&passenger].duty, Duty::Transfer(a));
            assert_eq!(l.stock_left(&l.depot, Board), 7);
        })
    }

    #[test]
    fn resume_counts_a_board_already_carried_by_a_porter() {
        islands(|mut n, mut l, mut c, [a, b, _, _]| {
            road(&mut n, &mut l, a, 5);
            l.depot.stock.wares[Board as usize] = 12;
            let f = &mut c.maritime;
            let ports = [a, b].map(|p| l.store(p).position);
            for order in [
                Create(ports),
                Set(1, 0, StockItem::Ware(Board), Some(2)),
                Assign(0, Some(1)),
            ] {
                f.trade_order(&n, &mut l, order).unwrap();
            }
            let id = l.requests[0];
            l.send_freight(&n);
            assert!(matches!(l.wares[&id].location, Location::Carried(_)));
            f.trade_order(&n, &mut l, Pause(1, true)).unwrap();
            assert!(l.requests.is_empty());
            f.trade_order(&n, &mut l, Pause(1, false)).unwrap();
            f.attract(&n, &mut l);
            assert_eq!(l.requests.len(), 1);
            assert_eq!(l.stock_left(&l.depot, Board), 10);
            assert_eq!(l.wares[&id].target, a);
        })
    }

    #[test]
    fn mixed_unrestricted_orders_release_on_a_cut_and_refill_after_repairs() {
        islands(|mut n, mut l, mut c, [a, b, d, _]| {
            let link = road(&mut n, &mut l, a, 5);
            l.depot.stock.wares[Board as usize] = 50;
            l.depot.stock.wares[Ore as usize] = 50;
            l.store_mut(d).stock.wares[Ore as usize] = 50;
            l.depot.stock.workers[HELPER] = 8;
            let f = &mut c.maritime;
            let ports = [a, b].map(|p| l.store(p).position);
            for order in [
                Create(ports),
                AllGoods(1, 0, true),
                Set(1, 0, StockItem::Ware(Board), Some(15)),
                Assign(0, Some(1)),
            ] {
                f.trade_order(&n, &mut l, order).unwrap();
            }
            assert_eq!(l.stock_left(&l.depot, Board), 35);
            assert_eq!(l.stock_left(&l.depot, Ore), 25);
            assert_eq!(l.depot.stock.workers[HELPER], 8);
            assert_eq!(l.requests.len(), CAPACITY);
            l.edit(&mut n, 0, Edit::RemoveRoad(link)).unwrap();
            f.prune_supply(&l);
            f.attract(&n, &mut l);
            assert!(l.requests.is_empty());
            assert!(f.trade.supply.pending.is_empty());
            assert_eq!(l.stock_left(l.store(d), Ore), 50);
            road(&mut n, &mut l, a, 5);
            f.attract(&n, &mut l);
            assert_eq!(l.requests.len(), CAPACITY);
            assert!(f.valid_supply(&l));
        })
    }
}
