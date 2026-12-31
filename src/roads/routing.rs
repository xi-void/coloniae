//! Gold's bounded backward cost search. The key after cost is a temporary
//! discovery slot, not a flag ID. Slots are reused only after expansion.
use super::{Error, FlagId, Kind, Network, RoadId};
use std::{
    cell::Cell,
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap},
};

// The construction planner can inspect an unstaffed crossing. Economy
// searches require a deployed boat. Pedestrians never use either.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Water {
    Exclude,
    Planned,
    Staffed,
}
impl Water {
    fn for_service(mode: Mode) -> Self {
        match mode {
            Mode::Walk => Self::Exclude,
            Mode::Ware => Self::Staffed,
        }
    }
    pub(super) fn permits(self, road: RoadId, load: &Load) -> bool {
        match self {
            Self::Exclude => false,
            Self::Planned => true,
            Self::Staffed => load.staffed(road),
        }
    }
}

pub const FIND_LIMIT: u32 = 250;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Leg {
    pub cost: u32,
    pub road: Option<RoadId>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Walk,
    Ware,
}

/// Optional observed loads for a single search. No ware or worker is created.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Load {
    busy: BTreeMap<RoadId, u8>,
    waiting: BTreeMap<FlagId, u8>,
}

impl Load {
    pub(crate) fn staffed(&self, road: RoadId) -> bool {
        self.busy.contains_key(&road)
    }
    pub(crate) fn retire(&mut self, road: RoadId) {
        self.busy.remove(&road);
    }
    pub(crate) fn usage(&self, road: RoadId) -> u8 {
        self.busy.get(&road).copied().unwrap_or_default()
    }
    pub fn busy(&mut self, road: RoadId, usage: u8) {
        self.busy.insert(road, usage);
    }
    pub fn waiting(&mut self, flag: FlagId, count: u8) -> Result<(), Error> {
        if count > 8 {
            return Err(Error::Capacity);
        }
        if count == 0 {
            self.waiting.remove(&flag);
        } else {
            self.waiting.insert(flag, count);
        }
        Ok(())
    }
    fn penalty(&self, road: RoadId, entered: FlagId) -> u32 {
        let n = self.waiting.get(&entered).copied().unwrap_or(0);
        u32::from(self.busy.get(&road).copied().unwrap_or(10))
            + if n > 4 { u32::from(n - 3) } else { 0 }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub flags: Vec<FlagId>,
    pub roads: Vec<RoadId>,
    pub cost: u32,
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stats {
    pub expanded: usize,
    pub peak_frontier: usize,
    pub equal_cost: usize,
    pub improved: usize,
    pub over_limit: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Search {
    pub revision: u64,
    pub route: Option<Route>,
    pub stats: Stats,
}

#[derive(Default, Clone, Copy)]
struct Visit {
    epoch: u32,
    cost: u32,
    slot: usize,
    via: Option<(usize, RoadId)>,
    closed: bool,
}

#[derive(Default)]
struct Workspace {
    visits: Vec<Visit>,
    epoch: u32,
    open: BinaryHeap<Reverse<(u32, usize, usize)>>,
    free: BinaryHeap<Reverse<usize>>,
}
thread_local! {
    static WORK:Cell<Workspace>=Cell::default();
}
impl Workspace {
    fn begin(&mut self, n: usize) {
        self.open.clear();
        self.free.clear();
        if self.visits.len() < n {
            self.visits.resize(n, Visit::default());
        }
        self.epoch = self.epoch.wrapping_add(1);
        if self.epoch == 0 {
            self.visits.fill(Visit::default());
            self.epoch = 1;
        }
    }
}

enum Decision {
    Continue,
    Finish,
    Route,
}

impl super::Topology {
    pub(crate) fn walk_component(&self, flag: FlagId) -> usize {
        self.graph()
            .component(flag, Water::Exclude, &Load::default())
    }
}

impl Network<'_> {
    pub fn route(&self, from: FlagId, to: FlagId, mode: Mode) -> Result<Search, Error> {
        self.search(from, to, mode, FIND_LIMIT, &Load::default())
    }

    pub fn search(
        &self,
        from: FlagId,
        to: FlagId,
        mode: Mode,
        limit: u32,
        load: &Load,
    ) -> Result<Search, Error> {
        self.traverse(
            from,
            to,
            mode,
            limit,
            load,
            if mode == Mode::Ware {
                Water::Planned
            } else {
                Water::Exclude
            },
        )
    }

    /// Test a reservation without congestion costs. The walking cost
    /// metric counts steps, while Water::Staffed admits active crossings.
    pub(crate) fn freight_connected(&self, from: FlagId, to: FlagId, load: &Load) -> bool {
        self.shipment(from, to, Mode::Walk, load).is_some()
    }

    pub(crate) fn freight(&self, from: FlagId, to: FlagId, load: &Load) -> Option<Leg> {
        self.shipment(from, to, Mode::Ware, load)
    }

    // Freight is rerouted at the next flag. At the instant the sender
    // leaves the backward search queue its parent is already the chosen
    // first road. Do not build and discard two vectors of later legs.
    fn shipment(&self, from: FlagId, to: FlagId, mode: Mode, load: &Load) -> Option<Leg> {
        #[cfg(test)]
        let mut audit = crate::profile::search(
            if mode == Mode::Walk {
                "reservation"
            } else {
                "freight"
            },
            (from, to, FIND_LIMIT),
        );
        if !self.connected(from, to, Water::Staffed, load).ok()? {
            return None;
        }
        let mut leg = None;
        self.scan(
            to,
            mode,
            FIND_LIMIT,
            load,
            Water::Staffed,
            |f, cost, road| {
                #[cfg(test)]
                if let Some(a) = &mut audit {
                    a.nodes += 1;
                }
                if f == from {
                    leg = Some(Leg { cost, road });
                    Decision::Finish
                } else {
                    Decision::Continue
                }
            },
        );
        #[cfg(test)]
        if let Some(a) = &mut audit {
            a.hit = leg.is_some();
        }
        leg
    }

    #[cfg(test)]
    pub(crate) fn full_freight(&self, from: FlagId, to: FlagId, load: &Load) -> Option<Route> {
        self.traverse(from, to, Mode::Ware, FIND_LIMIT, load, Water::Staffed)
            .ok()?
            .route
    }

    fn connected(
        &self,
        from: FlagId,
        to: FlagId,
        water: Water,
        load: &Load,
    ) -> Result<bool, Error> {
        let owner = self.flag(from).ok_or(Error::MissingFlag)?.flag.owner;
        self.owned(owner, to)?;
        let g = self.state.graph();
        Ok(g.component(from, water, load) == g.component(to, water, load))
    }

    fn traverse(
        &self,
        from: FlagId,
        to: FlagId,
        mode: Mode,
        limit: u32,
        load: &Load,
        water: Water,
    ) -> Result<Search, Error> {
        #[cfg(test)]
        let mut audit = crate::profile::search(
            if mode == Mode::Walk {
                "walk"
            } else {
                "planned"
            },
            (from, to, limit),
        );
        if !self.connected(from, to, water, load)? {
            return Ok(Search {
                revision: self.revision(),
                route: None,
                stats: Stats::default(),
            });
        }
        let result = self.scan(to, mode, limit, load, water, |f, _, _| {
            #[cfg(test)]
            if let Some(a) = &mut audit {
                a.nodes += 1;
            }
            if f == from {
                Decision::Route
            } else {
                Decision::Continue
            }
        });
        #[cfg(test)]
        if let Some(a) = &mut audit {
            a.hit = result.route.is_some();
        }
        Ok(result)
    }

    /// Return the first qualifying walk back to the origin in range order.
    pub(crate) fn walk_from(
        &self,
        origin: FlagId,
        accept: impl Fn(FlagId) -> bool,
    ) -> Option<Route> {
        #[cfg(test)]
        let mut audit = crate::profile::search("overflow", origin);
        self.flag(origin)?;
        let result = self.scan(
            origin,
            Mode::Walk,
            FIND_LIMIT,
            &Load::default(),
            Water::Exclude,
            |f, _, _| {
                #[cfg(test)]
                if let Some(a) = &mut audit {
                    a.nodes += 1;
                }
                if accept(f) {
                    Decision::Route
                } else {
                    Decision::Continue
                }
            },
        );
        #[cfg(test)]
        if let Some(a) = &mut audit {
            a.hit = result.route.is_some();
        }
        result.route
    }

    /// For known settlement flags only. Compare within one graph revision.
    pub(crate) fn freight_component(&self, flag: FlagId, load: &Load) -> usize {
        self.state.graph().component(flag, Water::Staffed, load)
    }

    /// A carrier walking to a new segment cannot cross a water road.
    pub(crate) fn walk_component(&self, flag: FlagId) -> usize {
        self.state.walk_component(flag)
    }

    pub(crate) fn service_changed(&mut self) {
        if let Some(graph) = self.state.index.active() {
            graph.service_changed();
        }
    }

    /// The scoring rule for stores is (cost, persistent flag ID). Scan
    /// backwards once and finish the entire winning cost band. A temporary
    /// discovery slot breaks path ties, never supplier ties.
    pub(crate) fn supplier(
        &self,
        to: FlagId,
        mode: Mode,
        load: &Load,
        candidates: impl Iterator<Item = FlagId>,
    ) -> Option<FlagId> {
        #[cfg(test)]
        let mut audit = crate::profile::search(
            if mode == Mode::Walk {
                "staff"
            } else {
                "supply"
            },
            to,
        );
        let owner = self.flag(to)?.flag.owner;
        let g = self.state.graph();
        let water = Water::for_service(mode);
        let mut sources = candidates.filter(|&f| {
            self.owned(owner, f).is_ok()
                && g.component(f, water, load) == g.component(to, water, load)
        });
        let first = sources.next()?;
        let mut others: Vec<_> = sources.collect();
        others.sort_unstable();
        let mut best: Option<(u32, FlagId)> = None;
        self.scan(to, mode, FIND_LIMIT, load, water, |f, cost, _| {
            #[cfg(test)]
            if let Some(a) = &mut audit {
                a.nodes += 1;
            }
            if best.is_some_and(|(c, _)| cost > c) {
                return Decision::Finish;
            }
            if first == f || others.binary_search(&f).is_ok() {
                best = Some(best.map_or((cost, f), |prev| prev.min((cost, f))));
                if others.is_empty() || cost == 0 {
                    return Decision::Finish;
                }
            }
            Decision::Continue
        });
        #[cfg(test)]
        if let Some(a) = &mut audit {
            a.hit = best.is_some();
        }
        best.map(|(_, f)| f)
    }

    /// Walk outwards from a producer. The first ten eligible destinations
    /// in range order compete. Equal adjusted scores keep the first hit.
    pub(crate) fn customer(
        &self,
        source: FlagId,
        load: &Load,
        mut priority: impl FnMut(FlagId) -> u32,
    ) -> Option<FlagId> {
        #[cfg(test)]
        let mut audit = crate::profile::search("customer", source);
        let mut best = None;
        let mut score = 0;
        let mut tries = 0;
        self.scan(
            source,
            Mode::Ware,
            245,
            load,
            Water::Staffed,
            |f, cost, _| {
                #[cfg(test)]
                if let Some(a) = &mut audit {
                    a.nodes += 1;
                }
                let raw = priority(f);
                if raw != 0 {
                    let adjusted = raw.saturating_sub(cost / 10).max(1);
                    if adjusted > score {
                        best = Some(f);
                        score = adjusted;
                    }
                    tries += 1;
                }
                if tries == 10 {
                    Decision::Finish
                } else {
                    Decision::Continue
                }
            },
        );
        #[cfg(test)]
        if let Some(a) = &mut audit {
            a.hit = best.is_some();
        }
        best
    }

    fn scan(
        &self,
        to: FlagId,
        mode: Mode,
        limit: u32,
        load: &Load,
        water: Water,
        mut stop: impl FnMut(FlagId, u32, Option<RoadId>) -> Decision,
    ) -> Search {
        #[cfg(test)]
        let mut timing = crate::profile::time("road_search");
        let mut result = Search {
            revision: self.revision(),
            route: None,
            stats: Stats {
                peak_frontier: 1,
                ..Stats::default()
            },
        };
        let graph = self.state.graph();
        let start = graph.slots[&to];
        // Take and return scratch, so even nested queries from a scorer
        // get independent storage. A cold workspace is always equivalent.
        let mut work = WORK.take();
        work.begin(graph.nodes.len());
        let Workspace {
            visits,
            epoch,
            open,
            free,
        } = &mut work;
        visits[start] = Visit {
            epoch: *epoch,
            ..Visit::default()
        };
        open.push(Reverse((0, 0, start)));
        let mut next_slot = 1;
        let mut pending = 1;
        while let Some(Reverse((cost, slot, i))) = open.pop() {
            // A strict improvement leaves an obsolete heap entry. It must
            // neither invoke the customer callback nor free a slot twice.
            if visits[i].cost != cost {
                continue;
            }
            let node = &graph.nodes[i];
            match stop(node.flag, cost, visits[i].via.map(|(_, road)| road)) {
                Decision::Finish => break,
                Decision::Route => {
                    let mut path = Route {
                        flags: vec![node.flag],
                        roads: Vec::new(),
                        cost,
                    };
                    let mut at = i;
                    while let Some((next, road)) = visits[at].via {
                        path.roads.push(road);
                        path.flags.push(graph.nodes[next].flag);
                        at = next;
                    }
                    result.route = Some(path);
                    break;
                }
                Decision::Continue => {}
            }
            visits[i].closed = true;
            result.stats.expanded += 1;
            pending -= 1;
            for edge in node.exits.iter().flatten() {
                if edge.kind == Kind::Water && !water.permits(edge.road, load) {
                    continue;
                }
                let visit = &mut visits[edge.next];
                let known = visit.epoch == *epoch;
                if known && visit.closed {
                    continue;
                }
                // Enter the neighbour nearer the sender, not the current
                // flag. Both congestion terms are live for every search.
                let extra = if mode == Mode::Ware {
                    load.penalty(edge.road, graph.nodes[edge.next].flag)
                } else {
                    0
                };
                let weight = edge.steps + extra;
                if weight > limit - cost {
                    result.stats.over_limit += 1;
                    continue;
                }
                let candidate = cost + weight;
                let rank = if known {
                    if candidate == visit.cost {
                        result.stats.equal_cost += 1;
                    }
                    if candidate >= visit.cost {
                        continue;
                    }
                    result.stats.improved += 1;
                    visit.slot
                } else {
                    pending += 1;
                    free.pop().map(|Reverse(s)| s).unwrap_or_else(|| {
                        let s = next_slot;
                        next_slot += 1;
                        s
                    })
                };
                *visit = Visit {
                    epoch: *epoch,
                    cost: candidate,
                    slot: rank,
                    via: Some((i, edge.road)),
                    closed: false,
                };
                open.push(Reverse((candidate, rank, edge.next)));
            }
            free.push(Reverse(slot));
            result.stats.peak_frontier = result.stats.peak_frontier.max(pending);
        }
        WORK.set(work);
        #[cfg(test)]
        if let Some(span) = &mut timing {
            span.expanded(result.stats.expanded);
        }
        result
    }
}

impl Load {
    pub(crate) fn consistent(&self, net: &Network, waiting: &BTreeMap<FlagId, u8>) -> bool {
        self.waiting == *waiting && self.busy.keys().all(|&id| net.road(id).is_some())
    }
}

#[test]
fn epoch_wrap_clears_marks_beyond_the_current_network() {
    let mut w = Workspace::default();
    w.begin(24);
    w.visits[23].epoch = 1;
    w.visits[23].closed = true;
    w.epoch = u32::MAX;
    w.begin(2);
    assert_eq!(w.epoch, 1);
    assert_ne!(w.visits[23].epoch, w.epoch);
}
