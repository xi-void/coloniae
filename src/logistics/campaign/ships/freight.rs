//! Automatic transport belongs to the settlement. A ship only owns cargo
//! after both its pickup and its delivery route have been checked.
use super::*;

mod demand;
#[cfg(test)]
mod tests;
pub(super) mod trade;

// HARBORS::Transfer charges a single limit for people and goods combined.
const CAPACITY: usize = SHIP_CAPACITY;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
struct Lane {
    from: FlagId,
    to: FlagId,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
enum Cargo {
    Ware(WareId, Material, Option<Node>),
    Worker(WorkerId, Job),
}

impl Cargo {
    fn item(self) -> StockItem {
        match self {
            Self::Ware(_, m, _) => StockItem::Ware(m),
            Self::Worker(_, j) => StockItem::Worker(j),
        }
    }

    fn id(self) -> Receipt {
        match self {
            Self::Ware(id, ..) => Receipt::Goods(id),
            Self::Worker(id, _) => Receipt::Person(id),
        }
    }

    /// Stock is aggregate in a depot. Only a journey ending at storage
    /// releases the active ID. Through freight reuses it on the next road.
    fn store(self, l: &mut Logistics, port: FlagId) {
        let d = l.store_mut(port);
        match self {
            Self::Ware(_, m, tree) => {
                d.stock.wares[m as usize] += 1;
                if m == Material::Log {
                    d.logs.push_back(tree);
                }
                l.works.wake.material(m);
            }
            Self::Worker(_, j) => d.stock.workers[j as usize] += 1,
        }
    }

    fn on_road(self, l: &Logistics, port: FlagId) -> bool {
        match self {
            Self::Ware(id, m, _) => l
                .wares
                .get(&id)
                .is_some_and(|v| v.to_building && v.target == port && v.material == m),
            Self::Worker(id, job) => l.workers.get(&id).is_some_and(|w| {
                w.job == job
                    && (w.duty == Duty::Transfer(port)
                        || (w.duty == Duty::Returning && w.home == port))
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Shipment {
    lane: Lane,
    // Ultimate claimant, not necessarily the warehouse where the ship docks.
    target: FlagId,
    cargo: Cargo,
    since: u64,
    export: bool,
}

impl Campaign {
    /// Project automatic, workplace-bound cargo for this land step only.
    /// The fleet retains custody. On discharge the same ID can become a
    /// land reservation, replacing this projection on the next step.
    pub(crate) fn cover_imports(&self, net: &Network, l: &mut Logistics) {
        let q = &self.maritime.freight;
        let mut incoming = BTreeMap::<_, u8>::new();
        let inland = q
            .inland
            .values()
            .filter(|s| s.cargo.on_road(l, s.lane.from));
        for s in inland.chain(q.physical()) {
            if s.export || s.target == s.lane.to {
                continue;
            }
            let Cargo::Ware(_, m, _) = s.cargo else {
                continue;
            };
            if matches!(m, Material::Stone | Material::Coin)
                || !l.management().ordering(s.target)
                || !l.accepts(s.lane.to, s.cargo.item())
                || harbor(l, s.lane.to).is_none()
            {
                continue;
            }
            let Some(b) = l.building(s.target) else {
                continue;
            };
            if b.stage == Stage::Ready
                && b.deficit(m) > 0
                && net.freight_component(s.target, &l.load)
                    == net.freight_component(s.lane.to, &l.load)
            {
                let n = incoming.entry((s.target, m.input_group())).or_default();
                *n = n.saturating_add(1);
            }
        }
        l.works.wake.imports(incoming);
    }
}

impl Shipment {
    fn unload(self, net: &Network, l: &mut Logistics, port: FlagId) {
        self.cargo.store(l, port);
        // If a better local supplier filled the request while the ship was
        // sailing, leave the load available here instead of overbooking.
        if let Cargo::Ware(id, m, _) = self.cargo {
            if self.target != port
                && self.lane.to == port
                && l.building(self.target).is_some_and(|b| b.deficit(m) > 0)
                && l.management().ordering(self.target)
                && net.freight(port, self.target, &l.load).is_some()
            {
                l.reserve_at(id, port, m, self.target, true, l.tick);
                l.record_inbound(self.target, m);
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
enum Voyage {
    Pickup(Lane),
    Delivery {
        // None means no receiving harbor remains on this sea. Cargo stays
        // aboard, including after reload, until a harbor becomes available.
        port: Option<FlagId>,
        loads: Vec<Shipment>,
    },
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct Freight {
    // Inland orders still belong to ordinary carriers, flags and gates.
    inland: BTreeMap<Receipt, Shipment>,
    waiting: Vec<Shipment>,
    // Unfilled requests keep their first eligible pulse through contention.
    pending_since: BTreeMap<(FlagId, usize), u64>,
    trips: BTreeMap<usize, Voyage>,
    // Sampled from Posts immediately before the harbor phase, consumed there.
    #[serde(skip)]
    reinforcements: BTreeMap<FlagId, usize>,
}

impl Freight {
    /// Space usable by one ship. Staged exports still occupy the quay
    /// and must fit back in stock when their pickup is cancelled.
    fn room(&self, l: &Logistics, port: FlagId, item: StockItem) -> usize {
        let stock = &l.store(port).stock;
        let held = match item {
            StockItem::Ware(m) => stock.wares[m as usize],
            StockItem::Worker(j) => stock.workers[j as usize],
        };
        let free = usize::from(u16::MAX - held);
        if free >= CAPACITY + self.waiting.len() {
            return CAPACITY;
        }
        let staged = self
            .waiting
            .iter()
            .filter(|s| s.lane.from == port && s.cargo.item() == item)
            .count();
        free.saturating_sub(staged).min(CAPACITY)
    }

    /// An inland order can be canceled before it leaves its warehouse.
    /// Release only its own reservation. Goods already out and people
    /// walking to a dock stay with the ordinary road recovery system.
    fn retain_inland(
        &mut self,
        l: &mut Logistics,
        mut keep: impl FnMut(&Shipment, &Logistics) -> bool,
    ) {
        let mut canceled = BTreeSet::new();
        self.inland.retain(|_, s| {
            if keep(s, l) {
                return true;
            }
            if let Cargo::Ware(id, ..) = s.cargo {
                if s.cargo.on_road(l, s.lane.from) && l.wares[&id].location == Location::Reserved {
                    // A completed depot has no consumer inbound counter.
                    canceled.insert(id);
                    let v = l.wares.remove(&id).unwrap();
                    l.works.wake.material(v.material);
                }
            }
            false
        });
        if !canceled.is_empty() {
            l.requests.retain(|id| !canceled.contains(id));
        }
    }

    fn physical(&self) -> impl Iterator<Item = &Shipment> {
        self.waiting
            .iter()
            .chain(self.trips.values().flat_map(|trip| match trip {
                Voyage::Pickup(_) => &[][..],
                Voyage::Delivery { loads, .. } => loads.as_slice(),
            }))
    }

    fn receipts(&mut self, l: &mut Logistics) {
        // A redirected worker or a recalled ware can arrive at a different
        // store. Never infer arrival from the disappearance of a road actor.
        while let Some((port, id)) = l.harbor_receipts.pop() {
            let Some(mut shipment) = self.inland.remove(&id) else {
                continue;
            };
            if shipment.lane.from != port || !l.controls_store(port) {
                continue;
            }
            match &mut shipment.cargo {
                Cargo::Ware(_, m, tree) if l.stock_left(l.store(port), *m) > 0 => {
                    let depot = l.store_mut(port);
                    depot.stock.wares[*m as usize] -= 1;
                    if *m == Material::Log {
                        *tree = depot.logs.pop_back().flatten();
                    }
                }
                Cargo::Worker(_, job) if l.store(port).stock.workers[*job as usize] > 0 => {
                    l.store_mut(port).stock.workers[*job as usize] -= 1;
                }
                // A local order could already have used the last free unit.
                _ => continue,
            }
            self.waiting.push(shipment);
        }
    }
}

fn harbor(l: &Logistics, f: FlagId) -> Option<Node> {
    let store = l.stores.get(&f)?;
    (l.building(f)?.kind == BuildingKind::Harbor).then_some(store.position)
}

impl Fleet {
    pub(in crate::logistics::campaign) fn short_of_soldiers(&mut self, f: FlagId, n: usize) {
        self.freight.reinforcements.insert(f, n);
    }

    pub(in crate::logistics::campaign) fn freight_port(&self, index: usize) -> Option<FlagId> {
        if let Some(m) = self.trade.manual.get(&index) {
            return m.target;
        }
        if let Some(&port) = self.trade.pickups.get(&index) {
            return Some(port);
        }
        match self.freight.trips.get(&index)? {
            Voyage::Pickup(lane) => Some(lane.from),
            Voyage::Delivery { port, .. } => *port,
        }
    }

    pub(in crate::logistics::campaign) fn freight_manifest(&self, index: usize) -> Vec<StockItem> {
        if let Some(m) = self.trade.manual.get(&index) {
            return m.cargo.iter().map(|cargo| cargo.item()).collect();
        }
        match self.freight.trips.get(&index) {
            Some(Voyage::Delivery { loads, .. }) => loads.iter().map(|s| s.cargo.item()).collect(),
            _ => Vec::new(),
        }
    }

    pub(super) fn busy(&self, index: usize) -> bool {
        self.trade.manual.contains_key(&index)
            || self.freight.trips.contains_key(&index)
            || self.trade.assigned.contains_key(&index)
    }

    pub(super) fn count_freight(&self, totals: &mut Overview) {
        for cargo in self.physical_cargo() {
            match cargo {
                Cargo::Ware(_, m, _) => totals.wares[m as usize] += 1,
                Cargo::Worker(_, j) => totals.workers[j as usize] += 1,
            }
        }
    }

    fn physical_cargo(&self) -> impl Iterator<Item = Cargo> + '_ {
        self.freight.physical().map(|s| s.cargo).chain(
            self.trade
                .manual
                .values()
                .flat_map(|m| m.cargo.iter().copied()),
        )
    }

    pub(in crate::logistics::campaign) fn freight_wares(&self, material: usize) -> u32 {
        self.physical_cargo()
            .filter(|&cargo| matches!(cargo, Cargo::Ware(_, m, _) if m as usize == material))
            .count() as u32
    }

    pub(super) fn valid_freight(&self, w: &World, l: &Logistics) -> bool {
        let mut ids = BTreeSet::new();
        let valid = |s: &Shipment| {
            s.lane.from != s.lane.to
                && s.since <= l.tick
                && match s.cargo {
                    Cargo::Ware(id, m, tree) => {
                        id.0 < l.next_ware
                            && tree.is_none_or(|n| m == Material::Log && w.wrap(n) == n)
                    }
                    Cargo::Worker(id, _) => id.0 < l.next_worker,
                }
        };
        let dock = |f| harbor(l, f).is_some();
        let lane = |p: Lane| dock(p.from) && dock(p.to);
        self.freight
            .pending_since
            .iter()
            .all(|(&(_, kind), &since)| {
                kind < Material::ALL.len() + Job::ALL.len() && since <= l.tick
            })
            && self.freight.inland.iter().all(|(&id, s)| {
                valid(s)
                    && lane(s.lane)
                    && id == s.cargo.id()
                    && ids.insert(id)
                    && s.cargo.on_road(l, s.lane.from)
            })
            && self.freight.physical().all(|s| {
                valid(s)
                    && ids.insert(s.cargo.id())
                    && match s.cargo {
                        Cargo::Ware(id, ..) => !l.wares.contains_key(&id),
                        Cargo::Worker(id, _) => !l.workers.contains_key(&id),
                    }
            })
            && self.freight.waiting.iter().all(|s| lane(s.lane))
            && self.freight.trips.iter().all(|(&i, trip)| {
                self.vessels
                    .get(i)
                    .is_some_and(|v| !v.expedition && !v.loading())
                    && match trip {
                        Voyage::Pickup(p) => lane(*p),
                        Voyage::Delivery { port, loads } => {
                            port.is_none_or(dock) && (1..=CAPACITY).contains(&loads.len())
                        }
                    }
            })
    }

    /// Called after empty_store. Waiting freight has already left the
    /// available stock physically inside the building. Aboard freight hasn't
    /// entered the destination inventory and must survive the same event.
    pub(super) fn release_freight(&mut self, l: &mut Logistics, n: Node, f: FlagId) {
        let q = &mut self.freight;
        q.retain_inland(l, |s, _| {
            s.lane.from != f && s.lane.to != f && s.target != f
        });
        q.reinforcements.remove(&f);
        q.pending_since.retain(|(to, _), _| *to != f);
        q.waiting.retain(|s| {
            if s.lane.from == f {
                match s.cargo {
                    Cargo::Ware(_, m, _) => l.lost[m as usize] += 1,
                    Cargo::Worker(id, job) => {
                        let home = l.depots().next().map_or(l.depot.flag, |d| d.flag);
                        l.place_worker(id, home, n, job, Direction::SouthEast, Duty::Homeless(0));
                    }
                }
            } else if s.lane.to == f || s.target == f {
                s.cargo.store(l, s.lane.from);
            } else {
                return true;
            }
            false
        });
        q.trips.retain(|&i, trip| {
            match trip {
                Voyage::Pickup(p) if p.from == f || p.to == f => {
                    self.vessels[i].trip.route.clear();
                    return false;
                }
                Voyage::Delivery { port, .. } if *port == Some(f) => {
                    *port = None;
                    self.vessels[i].trip.route.clear();
                }
                _ => {}
            }
            true
        });
    }

    /// A road cut may recall a load, redirect a passenger or release an
    /// unsent reservation. Territorial losses can also cut roads after
    /// the harbor phase, before a checkpoint of this tick can be taken.
    pub(in crate::logistics::campaign) fn prune_inland(&mut self, l: &Logistics) {
        self.freight
            .inland
            .retain(|_, s| s.cargo.on_road(l, s.lane.from));
        self.prune_trade(l);
    }

    pub(super) fn advance_freight(
        &mut self,
        net: &Network,
        l: &mut Logistics,
        frame: u16,
        docked: &[usize],
    ) {
        #[cfg(test)]
        let _timing = crate::profile::time("maritime_freight");
        self.manual_arrivals(l, docked);
        let received = !l.harbor_receipts.is_empty();
        self.freight.receipts(l);
        self.prune_inland(l);
        let pulse = frame % 100 == 99;
        if pulse {
            self.balance(net, l);
        }
        let mut schedule = pulse;
        let mut finished = Vec::new();
        // A pulse also checks obsolete calls and stranded deliveries.
        // On intervening ticks only ships at the end of a course can unload.
        if pulse {
            for (&i, trip) in &self.freight.trips {
                if self.trade.loading.contains(&i) {
                    continue;
                }
                if !self.vessels[i].sailing()
                    || matches!(trip, Voyage::Pickup(lane) if !self.freight.waiting.iter().any(|s| s.lane == *lane))
                {
                    finished.push(i);
                }
            }
        } else {
            finished.extend(docked.iter().copied().filter(|i| {
                !self.trade.loading.contains(i)
                    && matches!(
                        self.freight.trips.get(i),
                        Some(Voyage::Pickup(_) | Voyage::Delivery { port: Some(_), .. })
                    )
            }));
        }
        for i in finished {
            let trip = self.freight.trips.remove(&i).unwrap();
            schedule = true;
            match trip {
                Voyage::Pickup(lane) => {
                    if self.vessels[i].sailing() {
                        self.vessels[i].trip.route.clear();
                    } else {
                        self.load_freight(net, l, i, lane);
                    }
                }
                Voyage::Delivery { port, loads } => self.arrived(net, l, i, port, loads),
            }
        }
        let docked = docked.iter().any(|i| self.trade.pickups.contains_key(i));
        self.advance_trade(net, l, pulse, received || schedule || docked);
        if schedule && !self.freight.waiting.is_empty() {
            self.dispatch(net, l);
        }
    }

    // Recheck each slot after earlier ships and items have unloaded.
    // If a counter is full, keep custody and the destination. Re-arm the
    // arrival callback just as on restore, without a new route search.
    fn discharge(
        &mut self,
        net: &Network,
        l: &mut Logistics,
        i: usize,
        port: FlagId,
        loads: &mut Vec<Shipment>,
        commercial: bool,
    ) -> bool {
        let mut blocked = false;
        loads.retain(|s| {
            if (commercial && s.lane.to != port) || !l.accepts(port, s.cargo.item()) {
                return true;
            }
            if self.freight.room(l, port, s.cargo.item()) == 0 {
                blocked = true;
                return true;
            }
            self.trade.delivered(l, port, s.cargo);
            s.unload(net, l, port);
            false
        });
        if blocked {
            self.freight.trips.insert(
                i,
                Voyage::Delivery {
                    port: Some(port),
                    loads: std::mem::take(loads),
                },
            );
            self.motion.awake.insert(i);
        }
        blocked
    }

    fn arrived(
        &mut self,
        net: &Network,
        l: &mut Logistics,
        i: usize,
        port: Option<FlagId>,
        mut loads: Vec<Shipment>,
    ) {
        if self.trade_arrival(net, l, i, port, &mut loads) {
            return;
        }
        if let Some(f) = port.filter(|&f| harbor(l, f).is_some()) {
            if self.discharge(net, l, i, f, &mut loads, false) {
                return;
            }
        }
        let pos = self.vessels[i].position();
        while !loads.is_empty() {
            // Recover at a real, admitting port on the ship's own sea.
            // Prefer a dock which can receive all the remaining items.
            let mut candidates: Vec<_> = l
                .stores
                .keys()
                .filter_map(|&f| {
                    let at = harbor(l, f)?;
                    let n = loads
                        .iter()
                        .filter(|s| {
                            l.accepts(f, s.cargo.item())
                                && self.freight.room(l, f, s.cargo.item()) > 0
                        })
                        .count();
                    (n > 0 && self.can_dock(net, pos, at)).then_some((
                        std::cmp::Reverse(n),
                        territory::distance(net.base.world, pos, at),
                        f,
                        at,
                    ))
                })
                .collect();
            candidates.sort_unstable();
            let next = candidates
                .into_iter()
                .find_map(|(_, _, f, at)| self.sea_route(net, pos, at).map(|p| (f, p)));
            let port = if let Some((f, path)) = next {
                if path.is_empty() {
                    if self.discharge(net, l, i, f, &mut loads, false) {
                        return;
                    }
                    continue;
                }
                self.sail(i, path);
                Some(f)
            } else {
                None
            };
            self.freight
                .trips
                .insert(i, Voyage::Delivery { port, loads });
            break;
        }
    }

    fn load_freight(&mut self, net: &Network, l: &mut Logistics, index: usize, lane: Lane) {
        let Some(at) = harbor(l, lane.to) else { return };
        let pos = self.vessels[index].position();
        let Some(route) = self.sea_route(net, pos, at) else {
            return;
        };
        let mut loads = Vec::new();
        self.freight.waiting.retain(|s| {
            if s.lane != lane || loads.len() == CAPACITY {
                return true;
            }
            if l.accepts(lane.to, s.cargo.item()) && s.still_wanted(net, l) {
                loads.push(*s);
            } else {
                s.cargo.store(l, lane.from);
            }
            false
        });
        if !loads.is_empty() {
            self.sail(index, route);
            self.freight.trips.insert(
                index,
                Voyage::Delivery {
                    port: Some(lane.to),
                    loads,
                },
            );
        }
    }

    /// Freight can turn around on each arrival. Leave one available hull
    /// for each ready expedition until the next harbor pulse, or a busy
    /// shuttle could keep stealing the only available ship indefinitely.
    fn expedition_hulls(&self, net: &Network, l: &Logistics) -> BTreeSet<usize> {
        let mut reserved = BTreeSet::new();
        for (&f, p) in &self.voyages.preparing {
            if !p.ready() || self.vessels.iter().any(|v| v.loading == Some(f)) {
                continue;
            }
            let at = l.store(f).position;
            let candidate = self
                .vessels
                .iter()
                .enumerate()
                .filter(|(i, v)| {
                    !reserved.contains(i)
                        && !self.busy(*i)
                        && !v.loading()
                        && !v.expedition
                        && !v.sailing()
                        && self.can_dock(net, v.position(), at)
                })
                .min_by_key(|(_, v)| territory::distance(net.base.world, v.position(), at));
            if let Some((i, _)) = candidate {
                reserved.insert(i);
            }
        }
        reserved
    }

    fn dispatch(&mut self, net: &Network, l: &mut Logistics) {
        let reserved = self.expedition_hulls(net, l);
        // Capacity promised to a pickup cannot summon another ship. Keep
        // first-request order across routes, then choose a nearby free hull.
        let mut covered = BTreeMap::<Lane, usize>::new();
        for t in self.freight.trips.values() {
            if let Voyage::Pickup(p) = t {
                *covered.entry(*p).or_default() += CAPACITY;
            }
        }
        self.freight.waiting.sort_by_key(|s| s.since);
        let mut requests = Vec::new();
        for s in &self.freight.waiting {
            let remaining = covered.entry(s.lane).or_default();
            if *remaining == 0 {
                requests.push(s.lane);
                *remaining = CAPACITY;
            }
            *remaining -= 1;
        }
        for lane in requests {
            let from = l.store(lane.from).position;
            let to = l.store(lane.to).position;
            let mut ships: Vec<_> = self
                .vessels
                .iter()
                .enumerate()
                .filter(|(i, v)| {
                    !reserved.contains(i)
                        && !self.busy(*i)
                        && !v.sailing()
                        && !v.loading()
                        && !v.expedition
                        && self.can_dock(net, v.position(), from)
                        && self.can_dock(net, v.position(), to)
                })
                .map(|(i, v)| (territory::distance(net.base.world, v.position(), from), i))
                .collect();
            ships.sort_unstable();
            for (_, i) in ships {
                let Some(route) = self.sea_route(net, self.vessels[i].position(), from) else {
                    continue;
                };
                if route.is_empty() {
                    self.load_freight(net, l, i, lane);
                } else {
                    self.sail(i, route);
                    self.freight.trips.insert(i, Voyage::Pickup(lane));
                }
                break;
            }
        }
    }
}
