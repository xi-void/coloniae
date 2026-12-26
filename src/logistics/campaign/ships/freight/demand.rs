//! Gold first asks reachable stores. Only a shortfall creates a harbor
//! request, and only the ordinary land network can feed a departure dock.
use super::*;

#[derive(Clone, Copy)]
struct Need {
    gate: FlagId,
    item: StockItem,
    units: usize,
    priority: u8,
}

type Key = (FlagId, usize);
fn key(gate: FlagId, item: StockItem) -> Key {
    let kind = match item {
        StockItem::Ware(m) => m as usize,
        // Occupation requests are interchangeable, passengers are not.
        StockItem::Worker(j) => {
            Material::ALL.len()
                + if Job::RANKS.contains(&j) {
                    Job::Private as usize
                } else {
                    j as usize
                }
        }
    };
    (gate, kind)
}

fn land(net: &Network, l: &Logistics, from: FlagId, to: FlagId, item: StockItem) -> Option<u32> {
    match item {
        StockItem::Ware(_) => Some(net.freight(from, to, &l.load)?.cost),
        StockItem::Worker(_) => Some(net.route(from, to, Mode::Walk).ok()?.route?.cost),
    }
}

fn local(l: &Logistics, net: &Network, gate: FlagId, item: StockItem) -> bool {
    match item {
        StockItem::Ware(m) => l.supply(net, gate, m).is_some(),
        StockItem::Worker(j) => l.nearest(net, gate, |d| l.can_hire(d, j)).is_some(),
    }
}

impl Shipment {
    pub(super) fn still_wanted(&self, net: &Network, l: &Logistics) -> bool {
        let item = self.cargo.item();
        if self.export {
            return l.management().policy(self.lane.from, item, Policy::Export);
        }
        if self.target == self.lane.to {
            return true;
        }
        if land(net, l, self.lane.to, self.target, item).is_none() {
            return false;
        }
        match item {
            StockItem::Ware(m) => {
                l.building(self.target).is_some_and(|b| b.deficit(m) > 0)
                    && l.management().ordering(self.target)
            }
            StockItem::Worker(Job::Helper | Job::Donkey) => true,
            StockItem::Worker(j) => l.building(self.target).is_some_and(|b| {
                (l.works.vacant.contains(&self.target) && b.job() == j)
                    || (b.kind.garrison() > 0 && Job::RANKS.contains(&j))
            }),
        }
    }
}

impl Fleet {
    fn needs(&mut self, l: &Logistics, net: &Network) -> Vec<Need> {
        let mut wanted = BTreeMap::<Key, Need>::new();
        let mut ask = |gate, item, units, priority| {
            let need = wanted.entry(key(gate, item)).or_insert(Need {
                gate,
                item,
                units: 0,
                priority,
            });
            need.units += units;
        };
        for &gate in &l.works.vacant {
            let b = &l.works.buildings[&gate];
            if net.queries().owner(b.position) == Some(l.depot.owner) {
                ask(gate, StockItem::Worker(b.job()), 1, 100);
            }
        }
        for &r in &l.needed {
            if let Some(road) = net.road(r) {
                ask(road.from, StockItem::Worker(Job::Helper), 1, 100);
            }
        }
        for &r in &net.state.usage.improved {
            if !l.donkeys.contains_key(&r) && l.load.staffed(r) {
                ask(
                    net.road(r).unwrap().from,
                    StockItem::Worker(Job::Donkey),
                    1,
                    100,
                );
            }
        }
        for (f, units) in std::mem::take(&mut self.freight.reinforcements) {
            ask(f, StockItem::Worker(Job::Private), units, 100);
        }
        for (f, item, units) in self.expedition_needs() {
            // A preparation can already have reserved the last available
            // boards at an inland warehouse. Do not book them again.
            let coming = match item {
                StockItem::Ware(m) => l
                    .wares
                    .values()
                    .filter(|v| v.to_building && v.target == f && v.material == m)
                    .count(),
                StockItem::Worker(_) => 0,
            };
            if units > coming {
                ask(f, item, units - coming, 100);
            }
        }
        for m in Material::ALL {
            let i = m as usize;
            for &f in &l.works.consumers[i] {
                let b = &l.works.buildings[&f];
                if !l.management().ordering(f) {
                    continue;
                }
                let units = b.deficit(m);
                if units == 0 {
                    continue;
                }
                let priority = match (b.stage, m) {
                    (Stage::Construction, Material::Board) => l.works.priorities.boards,
                    (Stage::Construction, _) => 100,
                    _ => l.works.priorities.weight(b.kind, m),
                };
                ask(f, StockItem::Ware(m), usize::from(units), priority);
            }
        }
        wanted.into_values().collect()
    }

    /// Keep incoming reservations and dock inventory separate. A failed
    /// order cannot reappear as available cargo or cancel a moving carrier.
    pub(super) fn balance(&mut self, net: &Network, l: &mut Logistics) {
        let q = &mut self.freight;
        if self.vessels.is_empty() || l.stores.len() < 2 {
            q.reinforcements.clear();
            q.pending_since.clear();
            return;
        }
        let ports: Vec<_> = l
            .stores
            .keys()
            .copied()
            .filter(|&f| harbor(l, f).is_some())
            .collect();
        if ports.len() < 2 {
            q.reinforcements.clear();
            q.pending_since.clear();
            return;
        }

        // A dedicated hold cannot serve automatic orders, even at rest.
        // If the last carrier was taken over, also release unclaimed stock
        // on its lanes. Deliveries already aboard still run to completion.
        let mut lanes = Vec::new();
        let mut withdrawn = BTreeSet::new();
        for &from in &ports {
            let a = l.store(from).position;
            if self.managed_sea(net, a) {
                continue;
            }
            for &to in &ports {
                let b = l.store(to).position;
                if from == to || !self.same_sea(net, a, b) {
                    continue;
                }
                let serves = |i: usize| {
                    let v = &self.vessels[i];
                    !v.expedition
                        && !v.loading()
                        && self.can_dock(net, v.position(), a)
                        && self.can_dock(net, v.position(), b)
                };
                if (0..self.vessels.len()).any(|i| !self.trade.manual.contains_key(&i) && serves(i))
                {
                    lanes.push(Lane { from, to });
                } else if self.trade.manual.keys().copied().any(serves) {
                    withdrawn.insert(Lane { from, to });
                }
            }
        }

        let needs = self.needs(l, net);
        // Food alternatives remain separate supply candidates but debit
        // one budget, including cargo already on a vessel or at a dock.
        let budget = |gate, item| match item {
            StockItem::Ware(m) => key(gate, StockItem::Ware(m.input_group())),
            _ => key(gate, item),
        };
        let mut open: BTreeMap<_, _> = needs
            .iter()
            .map(|r| (budget(r.gate, r.item), r.units))
            .collect();
        let mut claim = |s: &Shipment| {
            if withdrawn.contains(&s.lane) {
                return false;
            }
            if s.export {
                return true;
            }
            if let Some(n) = open.get_mut(&budget(s.target, s.cargo.item())) {
                if *n > 0 {
                    *n -= 1;
                    return true;
                }
            }
            false
        };
        for trip in self.freight.trips.values() {
            if let Voyage::Delivery { loads, .. } = trip {
                for s in loads {
                    claim(s);
                }
            }
        }
        self.freight.waiting.retain(|s| {
            if l.accepts(s.lane.to, s.cargo.item()) && s.still_wanted(net, l) && claim(s) {
                return true;
            }
            s.cargo.store(l, s.lane.from);
            false
        });
        self.freight.retain_inland(l, |s, l| {
            l.accepts(s.lane.to, s.cargo.item()) && s.still_wanted(net, l) && claim(s)
        });

        if lanes.is_empty() {
            return;
        }

        let pending = &mut self.freight.pending_since;
        pending.retain(|k, _| open.get(k).is_some_and(|&n| n > 0));
        let mut eligible = Vec::new();
        for need in &needs {
            let k = budget(need.gate, need.item);
            let available = || {
                if matches!(need.item, StockItem::Ware(m) if economy::FOOD.contains(&m)) {
                    economy::FOOD
                        .iter()
                        .any(|&food| local(l, net, need.gate, StockItem::Ware(food)))
                } else {
                    local(l, net, need.gate, need.item)
                }
            };
            if open[&k] == 0 || available() {
                pending.remove(&k);
            } else {
                let since = *pending.entry(k).or_insert(l.tick);
                eligible.push(((since, std::cmp::Reverse(need.priority), k), need));
            }
        }
        eligible.sort_by_key(|&(order, _)| order);
        // No road load changes during allocation. Cache only the legs used
        // this pulse, separately for weighted freight and walking workers.
        let mut costs = BTreeMap::new();
        for ((_, _, k), need) in eligible {
            let count = open[&k];
            if count == 0 {
                continue;
            }
            let mut travel = |a, b| {
                *costs
                    .entry((a, b, matches!(need.item, StockItem::Ware(_))))
                    .or_insert_with(|| land(net, l, a, b, need.item))
            };
            let mut candidates = Vec::new();
            for &lane in &lanes {
                let Some(last) = travel(lane.to, need.gate) else {
                    continue;
                };
                for d in l.depots() {
                    let actual = match need.item {
                        StockItem::Ware(m) if l.stock_left(d, m) > 0 => need.item,
                        StockItem::Worker(j) if l.can_hire(d, j) => {
                            StockItem::Worker(if j == Job::Private {
                                l.pick_soldier(d).unwrap()
                            } else {
                                j
                            })
                        }
                        _ => continue,
                    };
                    if !l.accepts(lane.to, actual)
                        || (d.flag != lane.from && !l.accepts(lane.from, actual))
                    {
                        continue;
                    }
                    if matches!(actual, StockItem::Worker(_))
                        && d.flag != lane.from
                        && l.exit_busy(d.flag)
                    {
                        continue;
                    }
                    let Some(first) = travel(d.flag, lane.from) else {
                        continue;
                    };
                    let distance = territory::distance(
                        net.base.world,
                        l.store(lane.from).position,
                        l.store(lane.to).position,
                    );
                    candidates.push(((first + last, distance, lane, d.flag), actual));
                }
            }
            candidates.sort_by_key(|&(k, _)| k);
            let Some((lane, source, actual, spare)) =
                candidates
                    .into_iter()
                    .find_map(|((_, _, lane, source), actual)| {
                        let d = l.store(source);
                        let mut spare = match actual {
                            StockItem::Ware(m) => l.stock_left(d, m),
                            StockItem::Worker(j) => usize::from(d.stock.workers[j as usize]).max(1),
                        };
                        // Protect unmet local demand, then try another source if
                        // the nearest stock has no surplus.
                        for other in &needs {
                            if key(other.gate, other.item) == key(other.gate, actual)
                                && travel(source, other.gate).is_some()
                            {
                                spare = spare.saturating_sub(other.units);
                                if spare == 0 {
                                    return None;
                                }
                            }
                        }
                        Some((lane, source, actual, spare))
                    })
            else {
                continue;
            };
            self.freight.pending_since.remove(&k);
            // An inland supplier starts one transfer per deficit and pulse.
            // Already available dock stock can sail together.
            if source == lane.from {
                *open.get_mut(&k).unwrap() -= count.min(spare);
                for _ in 0..count.min(spare) {
                    self.freight.stage(l, lane, need.gate, actual, false);
                }
            } else {
                *open.get_mut(&k).unwrap() -= 1;
                let cargo = match actual {
                    StockItem::Ware(m) => {
                        let id = l.reserve(m, lane.from, true, l.tick);
                        l.wares.get_mut(&id).unwrap().source = source;
                        Cargo::Ware(id, m, None)
                    }
                    StockItem::Worker(j) => {
                        l.take_employee(source, j);
                        let id = l.send_from(net, source, Duty::Transfer(lane.from), None);
                        l.workers.get_mut(&id).unwrap().job = j;
                        Cargo::Worker(id, j)
                    }
                };
                self.freight.inland.insert(
                    cargo.id(),
                    Shipment {
                        lane,
                        target: need.gate,
                        cargo,
                        since: l.tick,
                        export: false,
                    },
                );
            }
        }
        // Explicit warehouse exports use normal roads first. A disconnected
        // exporting harbor can also send to an admitting overseas store.
        for f in ports {
            let mut offers: Vec<_> = Material::ALL
                .into_iter()
                .filter(|&m| l.stock_left(l.store(f), m) > 0)
                .map(StockItem::Ware)
                .chain(
                    Job::ALL
                        .into_iter()
                        .filter(|&j| l.store(f).stock.workers[j as usize] > 0)
                        .map(StockItem::Worker),
                )
                .filter(|&item| l.management().policy(f, item, Policy::Export))
                .collect();
            offers.sort_by_key(|item| match item {
                StockItem::Ware(m) => l.transport_rank(*m),
                _ => 0,
            });
            for offer in offers {
                if l.depots().any(|d| {
                    d.flag != f
                        && l.accepts(d.flag, offer)
                        && land(net, l, f, d.flag, offer).is_some()
                }) {
                    continue;
                }
                if let Some(&lane) = lanes.iter().find(|p| p.from == f && l.accepts(p.to, offer)) {
                    self.freight.stage(l, lane, lane.to, offer, true);
                }
            }
        }
    }
}

impl Freight {
    pub(super) fn stage(
        &mut self,
        l: &mut Logistics,
        lane: Lane,
        target: FlagId,
        item: StockItem,
        export: bool,
    ) {
        let cargo = Self::withdraw(l, lane.from, item);
        self.waiting.push(Shipment {
            lane,
            target,
            cargo,
            since: l.tick,
            export,
        });
    }
}

impl Freight {
    pub(super) fn withdraw(l: &mut Logistics, from: FlagId, item: StockItem) -> Cargo {
        match item {
            StockItem::Ware(m) => {
                let id = WareId(l.next_ware);
                l.next_ware += 1;
                let d = l.store_mut(from);
                d.stock.wares[m as usize] -= 1;
                let tree = if m == Material::Log {
                    d.logs.pop_front().flatten()
                } else {
                    None
                };
                Cargo::Ware(id, m, tree)
            }
            StockItem::Worker(j) => {
                let id = WorkerId(l.next_worker);
                l.next_worker += 1;
                l.take_employee(from, j);
                Cargo::Worker(id, j)
            }
        }
    }
}
