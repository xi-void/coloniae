//! Test-only observation. No clock or measurement enters a gameplay decision.
//! Run one tournament per test thread. The observer never borrows a live replay
//! during a decision, and the optional home controller is owned by the runner.
use super::*;
use crate::{profile::cpu_ns, sim::replay::Replay};
use std::cell::{Cell, RefCell};

mod report;
mod tournament;

thread_local! {
    static PLAYERS: RefCell<Vec<Metrics>> = const { RefCell::new(Vec::new()) };
    static CURRENT: Cell<Option<u8>> = const { Cell::new(None) };
}

#[derive(Default)]
struct Timing {
    count: u64,
    total: u64,
    worst: u64,
}

#[derive(Default, Serialize, Deserialize)]
pub(in crate::logistics) struct First {
    timber: Option<u64>,
    mine: Option<u64>,
    meals: Option<u64>,
    expansion: Option<u64>,
    recruit: Option<u64>,
    promotion: Option<u64>,
    pub(in crate::logistics) general: Option<u64>,
    attack: Option<u64>,
    stagnant: Option<u64>,
    recovery: Option<u64>,
}

#[derive(Default, Serialize, Deserialize)]
pub(in crate::logistics) struct Metrics {
    pub(in crate::logistics) first: First,
    pub(in crate::logistics) sent: BTreeMap<WareId, u64>,
    pub(in crate::logistics) generals: u64,
    pub(in crate::logistics) failed_supply: u64,
    pub(super) siege_kills: u64,
    pub(super) intent: Option<BuildingKind>,
    placed: BTreeMap<Node, u64>,
    pending: BTreeSet<Node>,
    attacks: u64,
    failed: u64,
    captured: u64,
    razed: u64,
    lost: u64,
    latency: u64,
    arrivals: u64,
    build_time: u64,
    completed: u64,
    paths: usize,
    misses: usize,
    nodes: usize,
    sites: usize,
    last_change: u64,
    progress: u64,
    initial_land: u16,
    last_meal: u64,
    meal_count: u64,
    streak: u8,
    #[serde(skip)]
    build: Timing,
    #[serde(skip)]
    attack: Timing,
    #[serde(skip)]
    events: Vec<String>,
}

pub(in crate::logistics) fn record(side: u8, update: impl FnOnce(&mut Metrics)) {
    PLAYERS.with_borrow_mut(|players| {
        if let Some(stats) = players.get_mut(side as usize) {
            update(stats);
        }
    });
}

pub(crate) fn deciding() -> bool {
    CURRENT.get().is_some()
}

pub(crate) fn search(kind: &str, nodes: usize, hit: bool) {
    if let Some(side) = CURRENT.get() {
        record(side, |s| {
            if kind == "ai_sites" {
                s.sites += nodes;
            } else {
                s.paths += 1;
                s.misses += usize::from(!hit);
                s.nodes += nodes;
            }
        });
    }
}

pub(super) enum Category {
    Build,
    Attack,
}
pub(super) struct Decision(Category, u64);

pub(super) fn decision(side: u8, category: Category) -> Option<Decision> {
    if PLAYERS.with_borrow(Vec::is_empty) {
        return None;
    }
    assert!(CURRENT.replace(Some(side)).is_none());
    Some(Decision(category, cpu_ns()))
}

impl Drop for Decision {
    fn drop(&mut self) {
        let duration = cpu_ns() - self.1;
        record(CURRENT.take().unwrap(), |s| {
            let time = match self.0 {
                Category::Build => &mut s.build,
                Category::Attack => &mut s.attack,
            };
            time.count += 1;
            time.total += duration;
            time.worst = time.worst.max(duration);
        });
    }
}

pub(super) fn event(side: u8, tick: u64, action: &str, n: Node, value: usize) {
    record(side, |s| {
        s.events
            .push(format!("{tick},{side},{action},{},{},{value}", n.x, n.y))
    });
}

pub(super) fn placed(l: &Logistics, at: Node, kind: BuildingKind, steps: usize) {
    record(l.depot.owner, |s| {
        s.placed.insert(at, l.tick);
        s.events.push(format!(
            "{},{},found_{kind:?},{},{},{steps}",
            l.tick, l.depot.owner, at.x, at.y
        ));
    });
}

pub(in crate::logistics) fn completed(side: u8, tick: u64, b: &Building) {
    record(side, |s| {
        let elapsed = tick - s.placed.remove(&b.position).unwrap_or_default();
        s.build_time += elapsed;
        s.completed += 1;
        s.events.push(format!(
            "{tick},{side},ready_{:?},{},{},{elapsed}",
            b.kind, b.position.x, b.position.y
        ));
        if b.kind.size() == crate::world::Size::Mine {
            s.first.mine.get_or_insert(tick);
        }
    });
}

pub(in crate::logistics) fn delivered(side: u8, tick: u64, id: WareId) {
    record(side, |s| {
        if let Some(start) = s.sent.remove(&id) {
            s.latency += tick - start;
            s.arrivals += 1;
        }
    });
}

pub(super) fn attack(side: u8, tick: u64, target: Node, count: u8) {
    record(side, |s| {
        s.attacks += 1;
        s.first.attack.get_or_insert(tick);
        s.pending.insert(target);
    });
    event(side, tick, "attack", target, count.into());
}

pub(super) fn capture(side: u8, owner: u8, tick: u64, at: Node) {
    record(side, |s| {
        s.captured += 1;
        s.pending.remove(&at);
    });
    record(owner, |s| s.lost += 1);
    event(side, tick, "capture", at, owner.into());
}

pub(super) fn destroy_hq(side: u8, owner: u8, tick: u64, at: Node) {
    record(side, |s| {
        s.razed += 1;
        s.pending.remove(&at);
    });
    record(owner, |s| s.lost += 1);
    event(side, tick, "hq_destroyed", at, owner.into());
}

pub(in crate::logistics) fn loss(side: u8, tick: u64, at: Node, stage: Stage) {
    record(side, |s| {
        s.lost += u64::from(stage == Stage::Ready);
        s.placed.remove(&at);
    });
    event(
        side,
        tick,
        "removed",
        at,
        usize::from(stage == Stage::Ready),
    );
}

// Exact first-event ticks, independent of the selected CSV interval. Only
// monotone counters and outstanding attacks are inspected each step.
impl Metrics {
    fn observe(&mut self, l: &Logistics, c: &Campaign) {
        let t = l.tick;
        let p = l.production_stats();
        let first = &mut self.first;
        if t == 0 {
            self.initial_land = l.depot.land;
        }
        if l.economy().fresh_sawn > 0 {
            first.timber.get_or_insert(t);
        }
        if l.counts.trained > 0 {
            first.recruit.get_or_insert(t);
        }
        if p.promotions > 0 {
            first.promotion.get_or_insert(t);
        }
        if l.depot.land > self.initial_land {
            first.expansion.get_or_insert(t);
        }
        let meals = economy::FOOD
            .iter()
            .map(|&m| p.produced[m as usize])
            .sum::<u64>();
        if meals > self.meal_count {
            if t - self.last_meal > 960 {
                self.streak = 0;
            }
            self.streak = self.streak.saturating_add(1);
            self.meal_count = meals;
            self.last_meal = t;
            if self.streak >= 3 {
                first.meals.get_or_insert(t);
            }
        }
        let progress = p.produced.iter().sum::<u64>() + p.donkeys + l.economy().built;
        if progress != self.progress {
            if t - self.last_change > 4800 {
                first.recovery.get_or_insert(t);
                self.events.push(format!(
                    "{t},{},recovery,,,{}",
                    l.depot.owner,
                    t - self.last_change
                ));
            }
            self.last_change = t;
            self.progress = progress;
        } else if t - self.last_change == 4800 {
            first.stagnant.get_or_insert(t);
            self.events
                .push(format!("{t},{},stagnant,,,4800", l.depot.owner));
        }
        self.pending.retain(|&target| {
            if c.armies()
                .iter()
                .any(|b| b.attacker == l.depot.owner && b.target == target)
            {
                true
            } else {
                self.failed += 1;
                self.events.push(format!(
                    "{t},{},no_capture,{},{},0",
                    l.depot.owner, target.x, target.y
                ));
                false
            }
        });
    }
}

fn observe(run: &Replay) {
    let c = run.campaign().unwrap();
    for l in std::iter::once(run.logistics().unwrap()).chain(c.opponents()) {
        record(l.depot.owner, |s| s.observe(l, c));
    }
}

/// Alternate two replays on one test thread without sharing observer data.
/// Compare scheduled reviews, search counts, intents and ordered events.
/// Timing samples depend on the host and never enter the comparison.
pub(crate) struct DecisionLog(Vec<Metrics>);

impl DecisionLog {
    pub(crate) fn new(players: usize) -> Self {
        Self((0..players).map(|_| Metrics::default()).collect())
    }

    pub(crate) fn observing<T>(&mut self, step: impl FnOnce() -> T) -> T {
        assert!(PLAYERS.replace(std::mem::take(&mut self.0)).is_empty());
        let result = step();
        self.0 = PLAYERS.take();
        result
    }

    pub(crate) fn compare(&self, other: &Self) -> usize {
        assert_eq!(self.0.len(), other.0.len());
        let mut events = 0;
        for (a, b) in self.0.iter().zip(&other.0) {
            assert_eq!(a.build.count, b.build.count);
            assert_eq!(a.attack.count, b.attack.count);
            assert_eq!(a.events, b.events);
            assert!(bincode::serialize(a).unwrap() == bincode::serialize(b).unwrap());
            events += a.events.len();
        }
        events
    }
}
