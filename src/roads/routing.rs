//! Gold's bounded backward cost search. The key after cost is a temporary
//! discovery slot, not a flag ID. Slots are reused only after expansion.
use super::{Error, FlagId, Kind, Network, RoadId};
use std::collections::{BTreeMap, BTreeSet};

pub const FIND_LIMIT: u32 = 250;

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

struct Visit {
    cost: u32,
    slot: usize,
    via: Option<(FlagId, RoadId)>,
    closed: bool,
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
        self.traverse(from, to, mode, limit, load, mode == Mode::Ware)
    }

    /// There is no boat service yet. Keep ware weights on land.
    pub(crate) fn freight(&self, from: FlagId, to: FlagId, load: &Load) -> Option<Route> {
        self.traverse(from, to, Mode::Ware, FIND_LIMIT, load, false)
            .ok()?
            .route
    }

    fn traverse(
        &self,
        from: FlagId,
        to: FlagId,
        mode: Mode,
        limit: u32,
        load: &Load,
        water: bool,
    ) -> Result<Search, Error> {
        let owner = self.flag(from).ok_or(Error::MissingFlag)?.flag.owner;
        self.owned(owner, to)?;
        Ok(self.scan(to, mode, limit, load, water, |f, _| f == from))
    }

    /// Walk outwards from a producer. The first ten eligible destinations
    /// in range order compete. Equal adjusted scores keep the first hit.
    pub(crate) fn customer(
        &self,
        source: FlagId,
        load: &Load,
        mut priority: impl FnMut(FlagId) -> u32,
    ) -> Option<FlagId> {
        let mut best = None;
        let mut score = 0;
        let mut tries = 0;
        self.scan(source, Mode::Ware, 245, load, false, |f, cost| {
            let raw = priority(f);
            if raw != 0 {
                let adjusted = raw.saturating_sub(cost / 10).max(1);
                if adjusted > score {
                    best = Some(f);
                    score = adjusted;
                }
                tries += 1;
            }
            tries == 10
        });
        best
    }

    fn scan(
        &self,
        to: FlagId,
        mode: Mode,
        limit: u32,
        load: &Load,
        water: bool,
        mut stop: impl FnMut(FlagId, u32) -> bool,
    ) -> Search {
        let mut result = Search {
            revision: self.revision(),
            route: None,
            stats: Stats {
                peak_frontier: 1,
                ..Stats::default()
            },
        };
        let mut visits = BTreeMap::from([(
            to,
            Visit {
                cost: 0,
                slot: 0,
                via: None,
                closed: false,
            },
        )]);
        let mut open = BTreeSet::from([(0u32, 0usize, to)]);
        let mut free = BTreeSet::new();
        let mut next_slot = 1usize;
        while let Some((cost, slot, here)) = open.pop_first() {
            if stop(here, cost) {
                let mut path = Route {
                    flags: vec![here],
                    roads: Vec::new(),
                    cost,
                };
                let mut at = here;
                while let Some((next, road)) = visits[&at].via {
                    path.roads.push(road);
                    path.flags.push(next);
                    at = next;
                }
                result.route = Some(path);
                break;
            }
            visits.get_mut(&here).unwrap().closed = true;
            result.stats.expanded += 1;
            for &id in self.state.flags[&here].exits.iter().flatten() {
                let segment = &self.state.roads[&id];
                if !water && segment.kind == Kind::Water {
                    continue;
                }
                let next = segment.other(here).unwrap();
                if visits.get(&next).is_some_and(|v| v.closed) {
                    continue;
                }
                // The entered flag in a backward search is nearer the sender.
                let extra = if mode == Mode::Ware {
                    load.penalty(id, next)
                } else {
                    0
                };
                let weight = segment.steps.len() as u32 + extra;
                if weight > limit - cost {
                    result.stats.over_limit += 1;
                    continue;
                }
                let candidate = cost + weight;
                let rank = if let Some(old) = visits.get(&next) {
                    if candidate == old.cost {
                        result.stats.equal_cost += 1;
                    }
                    if candidate >= old.cost {
                        continue;
                    }
                    result.stats.improved += 1;
                    open.remove(&(old.cost, old.slot, next));
                    old.slot
                } else {
                    free.pop_first().unwrap_or_else(|| {
                        let s = next_slot;
                        next_slot += 1;
                        s
                    })
                };
                visits.insert(
                    next,
                    Visit {
                        cost: candidate,
                        slot: rank,
                        via: Some((here, id)),
                        closed: false,
                    },
                );
                open.insert((candidate, rank, next));
            }
            free.insert(slot);
            result.stats.peak_frontier = result.stats.peak_frontier.max(open.len());
        }
        result
    }
}

impl Load {
    pub(crate) fn consistent(&self, net: &Network, waiting: &BTreeMap<FlagId, u8>) -> bool {
        self.waiting == *waiting && self.busy.keys().all(|&id| net.road(id).is_some())
    }
}
