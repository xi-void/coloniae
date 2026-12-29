//! A class is a small index over ordinary workplace journeys. The workers,
//! their physical positions and the building's input slots own all state.
use super::*;

const COIN: usize = Material::Coin as usize;
const RANKS: usize = 4;
pub const ACADEMY_CAPACITY: u8 = 12;

fn target(orders: &BTreeMap<FlagId, u8>, f: FlagId) -> u8 {
    orders.get(&f).copied().unwrap_or(ACADEMY_CAPACITY)
}

fn vacancy(counts: [u8; RANKS], available: [bool; RANKS]) -> Option<usize> {
    (0..RANKS)
        .filter(|&i| available[i])
        .min_by_key(|&i| counts[i])
}

/// One resident per starting rank. Visit the destination before its
/// source so nobody who advanced can be selected again this round.
pub(super) fn promotion_pass(mut advance: impl FnMut(usize) -> bool) -> u8 {
    let mut ranks = 0;
    for i in (0..RANKS).rev() {
        if advance(i) {
            ranks |= 1 << i;
        }
    }
    ranks
}

impl Production {
    pub(super) fn charge_training(&mut self, b: &mut Building, ranks: u8, _side: u8, _tick: u64) {
        if ranks == 0 {
            return;
        }
        b.stock[COIN] -= 1;
        self.used[COIN] += 1;
        self.promotions += u64::from(ranks.count_ones());
        #[cfg(test)]
        {
            use campaign::evaluation::{event, record};
            for i in 0..RANKS {
                if ranks & (1 << i) != 0 {
                    event(_side, _tick, "promotion", b.position, i + 1);
                }
            }
            if ranks & 8 != 0 {
                record(_side, |s| {
                    s.generals += 1;
                    s.first.general.get_or_insert(_tick);
                });
            }
        }
    }
}

impl Logistics {
    pub(super) fn restore_classes(&mut self) -> Result<(), &'static str> {
        let classes = &mut self.works.academies;
        classes.clear();
        for (&f, b) in &self.works.buildings {
            if b.kind == BuildingKind::Academy && b.stage == Stage::Ready {
                if b.assigned.is_some()
                    || b.exhausted
                    || b.fully_trained
                    || b.started.is_some()
                    || b.pending_output().is_some()
                {
                    return Err("invalid academy");
                }
                classes.insert(f, BTreeSet::new());
            }
        }
        if self
            .works
            .academy_targets
            .iter()
            .any(|(f, &n)| n >= ACADEMY_CAPACITY || !classes.contains_key(f))
        {
            return Err("invalid academy target");
        }
        if classes.is_empty() {
            return Ok(());
        }
        for (&id, w) in &self.workers {
            if let Duty::Workplace(f, _) = w.duty {
                if let Some(class) = classes.get_mut(&f) {
                    if class.len() >= usize::from(target(&self.works.academy_targets, f)) {
                        return Err("academy over capacity");
                    }
                    class.insert(id);
                }
            }
        }
        for (&f, class) in classes.iter() {
            let present = class
                .iter()
                .any(|id| self.workers[id].duty == Duty::Workplace(f, Task::Inside));
            let b = &self.works.buildings[&f];
            if b.manned != present || b.home != present {
                return Err("invalid academy occupancy");
            }
            // Earlier v18 saves omit a staffed Academy from coin demand
            // when its two slots were full, including coins still en route.
            if present && b.stock[COIN].checked_add(b.inbound[COIN]) == Some(2) {
                self.works.consumers[COIN].insert(f);
            }
        }
        Ok(())
    }

    pub fn academy_target(&self, f: FlagId) -> u8 {
        target(&self.works.academy_targets, f)
    }

    pub(crate) fn set_academy_target(
        &mut self,
        net: &Network,
        player: u8,
        f: FlagId,
        places: u8,
    ) -> bool {
        if places > ACADEMY_CAPACITY
            || self.depot.owner != player
            || !self.works.academies.contains_key(&f)
            || net
                .flag(f)
                .is_none_or(|j| net.queries().owner(j.position) != Some(player))
        {
            return false;
        }
        if places == ACADEMY_CAPACITY {
            self.works.academy_targets.remove(&f);
        } else {
            self.works.academy_targets.insert(f, places);
        }
        if places == 0 {
            self.cancel_requests(|v, _| v.to_building && v.target == f);
        }
        // Keep a mix of ranks and prefer those already inside. An order
        // changes the destination of a walker, never their position.
        while self.works.academies[&f].len() > usize::from(places) {
            let (here, incoming) = self.trainees(f);
            let id = *self.works.academies[&f]
                .iter()
                .max_by_key(|&&id| {
                    let w = &self.workers[&id];
                    let i = w.job as usize - Job::Private as usize;
                    (
                        here[i] + incoming[i],
                        w.duty != Duty::Workplace(f, Task::Inside),
                        std::cmp::Reverse(i),
                        id,
                    )
                })
                .unwrap();
            let inside = self.workers[&id].duty == Duty::Workplace(f, Task::Inside);
            self.dismiss(net, id);
            if inside {
                self.leave_class(net, f, id);
            }
        }
        true
    }

    fn leave_class(&mut self, net: &Network, f: FlagId, id: WorkerId) {
        let mut w = self.workers.remove(&id).unwrap();
        if let Some(home) = self.return_depot(net, f, w.job) {
            w.home = home;
        }
        w.duty = Duty::Returning;
        self.walk(net, &mut w, Direction::SouthEast, true);
        self.workers.insert(id, w);
    }

    /// Present and ordered soldiers, separately, in ascending rank order.
    pub fn trainees(&self, f: FlagId) -> ([u8; 4], [u8; 4]) {
        let (mut inside, mut incoming) = ([0; 4], [0; 4]);
        for id in self.works.academies.get(&f).into_iter().flatten() {
            let w = &self.workers[id];
            let group = if w.duty == Duty::Workplace(f, Task::Inside) {
                &mut inside
            } else {
                &mut incoming
            };
            group[w.job as usize - Job::Private as usize] += 1;
        }
        (inside, incoming)
    }

    pub(super) fn update_class(&mut self, f: FlagId) {
        let present = self.works.academies[&f]
            .iter()
            .any(|id| self.workers[id].duty == Duty::Workplace(f, Task::Inside));
        let b = self.works.buildings.get_mut(&f).unwrap();
        b.manned = present;
        b.home = present;
        self.works.index(f);
    }

    // Complete a four-rank core before distributing extra trainees.
    // Rank ties include walkers. Enrollment and coin delivery can overlap.
    pub(super) fn enroll(&mut self, net: &Network) -> bool {
        let mut candidates = Vec::new();
        for (&f, class) in &self.works.academies {
            if class.len() >= usize::from(self.academy_target(f)) || !self.management().producing(f)
            {
                continue;
            }
            let b = &self.works.buildings[&f];
            if self.contest && net.queries().owner(b.position) != Some(self.depot.owner) {
                continue;
            }
            let unfunded = b.stock[COIN] + b.inbound[COIN] == 0;
            candidates.push((class.len().saturating_sub(RANKS - 1), unfunded, f));
        }
        candidates.sort_unstable();
        for (_, unfunded, f) in candidates {
            let (inside, incoming) = self.trainees(f);
            let district = net.walk_component(f);
            // A newly recruited private can reach the warehouse between
            // two reserve passes. Honor outstanding HQ orders as well as
            // those already moved into the separate reserve.
            let spare = |d: &Depot, i: usize| {
                let (held, wanted) = self.management().reserve(i as u8);
                let due = if self.has_headquarters() && d.flag == self.depot.flag {
                    wanted - held
                } else {
                    0
                };
                d.stock.workers[Job::RANKS[i] as usize] > u16::from(due)
            };
            let mut available = [false; RANKS];
            for d in self
                .depots()
                .filter(|d| net.walk_component(d.flag) == district)
            {
                for (i, free) in available.iter_mut().enumerate() {
                    *free |= spare(d, i);
                }
            }
            let Some(i) = vacancy(std::array::from_fn(|i| inside[i] + incoming[i]), available)
            else {
                continue;
            };
            let job = Job::RANKS[i];
            let Some(source) = self.nearest(net, f, |d| spare(d, i)) else {
                continue;
            };
            if self.exit_busy(source) {
                continue;
            }
            if unfunded && self.works.academies[&f].is_empty() {
                if let Some(store) = self.supply(net, f, Material::Coin) {
                    self.reserve_delivery(store, f, Material::Coin);
                }
            }
            self.take_employee(source, job);
            let id = self.send_from(net, source, Duty::Workplace(f, Task::Approach), None);
            self.workers.get_mut(&id).unwrap().job = job;
            self.works.academies.get_mut(&f).unwrap().insert(id);
            return true;
        }
        false
    }

    pub(super) fn train_academies(&mut self, net: &Network) {
        if self.works.academies.is_empty() {
            return;
        }
        let mut changed = Vec::new();
        for (&f, class) in &mut self.works.academies {
            let b = self.works.buildings.get_mut(&f).unwrap();
            if !self.works.management.producing(f) {
                continue;
            }
            #[cfg(test)]
            {
                let inside = class
                    .iter()
                    .filter(|id| self.workers[id].duty == Duty::Workplace(f, Task::Inside))
                    .count();
                campaign::evaluation::event(
                    self.depot.owner,
                    self.tick,
                    "class",
                    b.position,
                    inside
                        + 16 * class.len()
                        + 256 * usize::from(b.stock[COIN] != 0)
                        + 512 * usize::from(target(&self.works.academy_targets, f)),
                );
            }
            if !b.staffed() || b.training <= 20 {
                continue;
            }
            b.training = 0;
            if b.stock[COIN] == 0 {
                continue;
            }
            let mut graduate = None;
            let ranks = promotion_pass(|i| {
                let Some(&id) = class.iter().find(|id| {
                    let w = &self.workers[id];
                    w.duty == Duty::Workplace(f, Task::Inside) && w.job == Job::RANKS[i]
                }) else {
                    return false;
                };
                let w = self.workers.get_mut(&id).unwrap();
                w.job = Job::RANKS[i + 1];
                if w.job == Job::General {
                    graduate = Some(id);
                }
                true
            });
            self.works
                .production
                .charge_training(b, ranks, self.depot.owner, self.tick);
            #[cfg(test)]
            campaign::evaluation::event(
                self.depot.owner,
                self.tick,
                "academy_pass",
                b.position,
                ranks as usize,
            );
            if let Some(id) = graduate {
                class.remove(&id);
            }
            changed.push((f, graduate));
        }
        for (f, graduate) in changed {
            if let Some(id) = graduate {
                self.leave_class(net, f, id);
            }
            self.update_class(f);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_rosters_match_the_earliest_manual_graduation_schedule() {
        for roster in 0..=u16::MAX {
            let mut stock: [u8; 4] = std::array::from_fn(|i| ((roster >> (i * 4)) & 15) as u8);
            let mut class = [0; 4];
            let mut spent = 0;
            let mut earliest = 0;
            for (i, n) in stock.into_iter().enumerate().rev() {
                for _ in 0..n {
                    earliest = (earliest + 1).max(4 - i);
                    loop {
                        while class.iter().sum::<u8>() < ACADEMY_CAPACITY {
                            let Some(r) = vacancy(class, stock.map(|n| n > 0)) else {
                                break;
                            };
                            stock[r] -= 1;
                            class[r] += 1;
                        }
                        let ranks = promotion_pass(|r| {
                            if class[r] == 0 {
                                return false;
                            }
                            class[r] -= 1;
                            if r < 3 {
                                class[r + 1] += 1;
                            }
                            true
                        });
                        assert_ne!(ranks, 0);
                        spent += 1;
                        if ranks & 8 != 0 {
                            break;
                        }
                    }
                    assert_eq!(spent, earliest, "roster {roster:04x}");
                }
            }
            assert_eq!((class, stock), ([0; 4], [0; 4]));
        }
    }
}
