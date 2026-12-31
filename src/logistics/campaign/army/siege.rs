//! Automatic catapult work and independent, position-bound flying stones.
use super::*;

pub(in crate::logistics::campaign) const RANGE: usize = 12;
// TRANS updates shots on the same tick as StartCatapult. A saved state
// at age zero has therefore already completed the first of 22 aim ticks.
const RELEASE: u64 = 22 - 1;
const IMPACT: u64 = RELEASE + 48;
const CLEAR: u64 = IMPACT + 4;
const WORK: u64 = 48;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Shot {
    started: u64,
    from: Node,
    target: Node,
    landing: Node,
    direction: Direction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Loading,
    Flying(u8),
    Impact(u8),
    Reloading,
}

impl Shot {
    fn phase(self, now: u64) -> Phase {
        let age = now - self.started;
        if age < RELEASE {
            Phase::Loading
        } else if age < IMPACT {
            Phase::Flying((age - RELEASE) as u8)
        } else if age < CLEAR {
            Phase::Impact((age - IMPACT) as u8)
        } else {
            Phase::Reloading
        }
    }
}

// One committed stone per (settlement, entrance). The two subsequent
// building passes advance and finish work, then the third can start again.
// Keep even a demolished launcher's shot until its independent flight ends.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Siege(BTreeMap<(u8, FlagId), Shot>);

fn cycle() -> u64 {
    WORK * (1 + u64::from(BuildingKind::Catapult.steps()))
}

// HexDir uses doubled odd-row coordinates and horizontal ties. Use the
// nearest image at seams, consistent with the renderer's wrapped flight.
fn facing(w: &World, from: Node, to: Node) -> Direction {
    use Direction::*;
    let near = |d: i32, period: i32| (d + period / 2).rem_euclid(period) - period / 2;
    let dx = near(
        2 * (to.x - from.x) + (to.y & 1) - (from.y & 1),
        2 * w.width(),
    );
    let dy = 2 * near(to.y - from.y, w.height());
    match (dx < 0, dy.abs() > dx.abs(), dy < 0) {
        (false, false, _) => East,
        (true, false, _) => West,
        (false, true, false) => SouthEast,
        (true, true, false) => SouthWest,
        (true, true, true) => NorthWest,
        (false, true, true) => NorthEast,
    }
}

impl Siege {
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(in crate::logistics::campaign) fn valid(
        &self,
        net: &Network,
        rivals: &[Rival],
        now: u64,
    ) -> bool {
        let w = net.base.world;
        let mut sources = BTreeSet::new();
        self.0.iter().all(|(&(owner, gate), s)| {
            let topology = if owner == 0 {
                &net.state
            } else if let Some(r) = rivals.get(usize::from(owner) - 1) {
                &r.topology
            } else {
                return false;
            };
            sources.insert((owner, s.from))
                && now.checked_sub(s.started).is_some_and(|age| age < cycle())
                && [s.from, s.target, s.landing]
                    .into_iter()
                    .all(|n| w.wrap(n) == n)
                && topology.historical_flag(gate, w.neighbour(s.from, Direction::SouthEast))
                && (1..=RANGE as i32).contains(&distance(w, s.from, s.target))
                && distance(w, s.target, s.landing) <= 1
                && s.direction == facing(w, s.from, s.landing)
        })
    }
}

// Only evaluate loaded weapons on a work pass. Look up the bounded disk
// in the live settlement indexes, including occupations earlier this tick.
// No dependence on team membership, visible tiles or conventional orders.
fn acquire(
    w: &World,
    from: Node,
    mut eligible: impl FnMut(Node) -> bool,
    rng: &mut GameplayRng,
    targets: &mut Vec<Node>,
) -> Option<Node> {
    targets.clear();
    for at in fields::nearby(w, from, RANGE) {
        if at != from && eligible(at) && !targets.contains(&at) {
            targets.push(at);
        }
    }
    if targets.is_empty() {
        return None;
    }
    // PickSpot draws even for one candidate. Retain the ring traversal
    // order, with no truncation and no own buildings in the draw.
    Some(targets[usize::from(rng.draw()) % targets.len()])
}

impl Campaign {
    pub(crate) fn catapult_pose(
        &self,
        owner: u8,
        gate: FlagId,
        now: u64,
    ) -> Option<(Direction, usize)> {
        let shot = self.siege.0.get(&(owner, gate))?;
        let pose = now.checked_sub(shot.started)?.div_ceil(2);
        (pose < 28).then_some((shot.direction, pose as usize))
    }

    pub(crate) fn projectiles(
        &self,
        now: u64,
    ) -> impl Iterator<Item = (Node, Node, Direction, u8)> + '_ {
        self.siege.0.values().filter_map(move |shot| {
            let time = match shot.phase(now) {
                Phase::Flying(t) => t,
                Phase::Impact(t) => 48 + t,
                _ => return None,
            };
            Some((shot.from, shot.landing, shot.direction, time))
        })
    }

    fn fire(&mut self, w: &World, home: &mut Logistics, rng: &mut GameplayRng) {
        let now = home.tick;
        let mut targets = Vec::new();
        let mut decisions = Vec::new();
        for l in std::iter::once(&*home).chain(self.opponents()) {
            let owner = l.depot.owner;

            for b in l.buildings().filter(|b| b.kind == BuildingKind::Catapult) {
                let key = (owner, b.flag);
                if self.siege.0.contains_key(&key)
                    || b.stage != Stage::Ready
                    || !b.staffed()
                    || !b.home
                    || !l.management().producing(b.flag)
                {
                    continue;
                }
                if b.stock[Material::Stone as usize] == 0 {
                    decisions.push((key, Err(Blocker::Missing(Material::Stone))));
                    continue;
                }
                let from = b.position;
                let eligible = |at| {
                    std::iter::once(&*home).chain(self.opponents()).any(|e| {
                        e.depot.owner != owner
                            && e.building_at(at).is_some_and(|p| {
                                p.stage == Stage::Ready && p.staffed() && p.kind.garrison() > 0
                            })
                    })
                };
                let Some(target) = acquire(w, from, eligible, rng, &mut targets) else {
                    decisions.push((key, Err(Blocker::NoTarget)));
                    continue;
                };
                // RANDOM::Chance(n) is inclusive. A drift costs the same
                // stone and is also resolved against the live landing tile.
                let landing = if rng.draw() % 101 > 70 {
                    w.neighbour(target, Direction::ALL[usize::from(rng.draw() % 6)])
                } else {
                    target
                };
                decisions.push((
                    key,
                    Ok(Shot {
                        started: now,
                        from,
                        target,
                        landing,
                        direction: facing(w, from, landing),
                    }),
                ));
            }
        }
        for ((owner, gate), result) in decisions {
            let l = if owner == 0 {
                &mut *home
            } else {
                &mut self.rivals[owner as usize - 1].economy
            };
            match result {
                Ok(shot) => {
                    #[cfg(test)]
                    evaluation::event(
                        owner,
                        now,
                        "shot",
                        shot.target,
                        usize::from(shot.target == shot.landing),
                    );
                    #[cfg(test)]
                    if evaluation::siege_trace() {
                        evaluation::event(
                            owner,
                            now,
                            &format!("launch:{}:{}", shot.from.x, shot.from.y),
                            shot.landing,
                            1,
                        );
                    }
                    l.consume_ammunition(gate);
                    self.siege.0.insert((owner, gate), shot);
                }
                Err(reason) => l.works.buildings.get_mut(&gate).unwrap().blocked = Some(reason),
            }
        }
    }

    pub(super) fn bombard(
        &mut self,
        net: &mut Network,
        home: &mut Logistics,
        frame: u16,
        rng: &mut GameplayRng,
    ) {
        let now = home.tick;
        self.siege.0.retain(|_, s| now - s.started < cycle());
        if frame % 48 == 46 {
            self.fire(net.base.world, home, rng);
        }

        // Old saves only know a successful shot's due tick and original
        // target owner. Preserve the existing deadline and ownership guard.
        while self.military.shots.first().is_some_and(|s| s.0 <= now) {
            let (_, at, owner) = self.military.shots.remove(0);
            if net.queries().owner(at) == Some(owner) {
                self.siege_impact(net, home, 0, at);
            }
        }

        // Resolve in stable owner and gate order. Other shots in the
        // volley see the effects of earlier impacts, never stale IDs.
        let mut hits = Vec::new();
        for (&(owner, _), s) in &self.siege.0 {
            if s.phase(now) == Phase::Impact(0) {
                hits.push((owner, s.landing));
            }
        }
        for (owner, at) in hits {
            self.siege_impact(net, home, owner, at);
        }
    }
}

#[cfg(test)]
mod tests;
