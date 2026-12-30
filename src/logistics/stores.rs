//! A request reserves at one specific gate. A porter can return a blocked
//! load only to its source. Input demand is still indexed by destination.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HireError {
    Unavailable,
    NoPath,
    DoorBusy,
}

impl Depot {
    /// FoundWareDest favors stores with an imbalance in the three
    /// recruiting goods. Route cost and tie breaking are applied later.
    pub(super) fn storage_score(&self, m: Material) -> u32 {
        use Material::{Beer, Shield, Sword};
        let pair = match m {
            Beer => [Sword, Shield],
            Sword => [Beer, Shield],
            Shield => [Beer, Sword],
            _ => return 5,
        };
        let stock = |m| u32::from(self.stock.wares[m as usize]);
        let average = pair.into_iter().map(stock).sum::<u32>() / 2;
        (5 + 5 * average.saturating_sub(stock(m))).min(100)
    }
}

impl Logistics {
    /// INVENTORY::CanMake falls back through the ranks in the chosen
    /// direction. No soldier is ever created by issuing a tool.
    pub(crate) fn pick_soldier(&self, d: &Depot) -> Option<Job> {
        self.preferred_ranks()
            .find(|&j| d.stock.workers[j as usize] > 0)
    }

    pub fn depots(&self) -> impl Iterator<Item = &Depot> {
        self.has_headquarters()
            .then_some(&self.depot)
            .into_iter()
            .chain(self.stores.values())
    }
    pub fn depot_at(&self, n: Node) -> Option<&Depot> {
        if self.has_headquarters() && self.depot.position == n {
            return Some(&self.depot);
        }
        self.stores.get(self.works.at.get(&n)?)
    }
    pub(super) fn store(&self, f: FlagId) -> &Depot {
        if f == self.depot.flag && !self.stores.contains_key(&f) {
            &self.depot
        } else {
            &self.stores[&f]
        }
    }
    pub(super) fn store_mut(&mut self, f: FlagId) -> &mut Depot {
        if f == self.depot.flag && !self.stores.contains_key(&f) {
            &mut self.depot
        } else {
            self.stores.get_mut(&f).expect("permanent depot")
        }
    }
    pub(super) fn nearest(
        &self,
        net: &Network,
        to: FlagId,
        accept: impl Fn(&Depot) -> bool,
    ) -> Option<FlagId> {
        #[cfg(test)]
        let _timing = crate::profile::time("worker_source");
        net.supplier(
            to,
            Mode::Walk,
            &self.load,
            self.depots().filter(|d| accept(d)).map(|d| d.flag),
        )
    }
    pub(super) fn can_hire(&self, d: &Depot, job: Job) -> bool {
        if Job::RANKS.contains(&job) {
            return self.pick_soldier(d).is_some();
        }
        d.stock.workers[job as usize] > 0
            || (job != Job::Donkey
                && d.stock.helpers() > 0
                && job.tool().is_none_or(|m| self.stock_left(d, m) > 0))
    }

    // Gold starts the order at the first flag and switches ends on a
    // failed search. Check the fallback in the same orders pass. The gate
    // will debit both units together, never reserving a boat in isolation.
    pub(super) fn boat_supplier(
        &self,
        net: &Network,
        road: &crate::roads::Segment,
    ) -> Result<(FlagId, Option<FlagId>), HireError> {
        #[cfg(test)]
        let _role = crate::profile::role(Job::Helper);
        let eligible = |d: &Depot| d.stock.helpers() > 0 && self.stock_left(d, Material::Boat) > 0;
        for end in [road.from, road.to] {
            if let Some(source) = self.nearest(net, end, eligible) {
                if self.exit_busy(source) {
                    return Err(HireError::DoorBusy);
                }
                return Ok((source, Some(end)));
            }
        }
        Err(if self.depots().any(eligible) {
            HireError::NoPath
        } else {
            HireError::Unavailable
        })
    }

    // An occupied exit can delay a real recruit even while another
    // depot is open. Only report a broken route if no candidate can walk.
    pub(super) fn hiring(&self, net: &Network, to: FlagId, job: Job) -> Result<FlagId, HireError> {
        #[cfg(test)]
        let _role = crate::profile::role(job);
        let eligible = |d: &Depot| self.can_hire(d, job);
        // RANGE::FindFigure ranks stocked sources before SendFigure
        // tests the chosen exit. A busy door cannot lengthen a route.
        if let Some(f) = self.nearest(net, to, eligible) {
            if self.exit_busy(f) {
                Err(HireError::DoorBusy)
            } else {
                Ok(f)
            }
        } else if self.depots().any(eligible) {
            Err(HireError::NoPath)
        } else {
            Err(HireError::Unavailable)
        }
    }

    /// Called only after source, supply and departure have been checked.
    /// A returned professional takes precedence over another conversion.
    pub(super) fn take_employee(&mut self, source: FlagId, job: Job) {
        let stock = &mut self.store_mut(source).stock;
        if stock.workers[job as usize] > 0 {
            stock.workers[job as usize] -= 1;
        } else {
            stock.workers[HELPER] -= 1;
            if let Some(tool) = job.tool() {
                stock.wares[tool as usize] -= 1;
                self.works.production.equipped[tool as usize] += 1;
            }
            self.works.stats.converted += 1;
        }
    }

    pub(super) fn stock_left(&self, d: &Depot, m: Material) -> usize {
        let held = self
            .requests
            .iter()
            .filter(|id| {
                let ware = &self.wares[id];
                ware.source == d.flag && ware.material == m
            })
            .count();
        usize::from(d.stock.wares[m as usize]) - held
    }
    pub(super) fn supply(&self, net: &Network, to: FlagId, m: Material) -> Option<FlagId> {
        #[cfg(test)]
        let _timing = crate::profile::time("ware_source");
        net.supplier(
            to,
            Mode::Ware,
            &self.load,
            self.depots()
                .filter(|d| self.stock_left(d, m) > 0)
                .map(|d| d.flag),
        )
    }
    pub(super) fn replenish_stores(&mut self) {
        let share = (usize::from(self.depot.land) / 200 / self.depots().count().max(1)) as u16;
        let percent = self.management().military(0);
        // A queued porter still owns the reserved units at its departure gate.
        // Count them once for the whole recruitment pulse.
        let mut held = BTreeMap::<FlagId, [u16; 3]>::new();
        const KIT: [Material; 3] = [Material::Beer, Material::Sword, Material::Shield];
        for id in &self.requests {
            let ware = &self.wares[id];
            if let Some(i) = KIT.iter().position(|&m| m == ware.material) {
                held.entry(ware.source).or_default()[i] += 1;
            }
        }
        for depot in self
            .has_headquarters()
            .then_some(&mut self.depot)
            .into_iter()
            .chain(self.stores.values_mut())
        {
            let reserved = held.get(&depot.flag).copied().unwrap_or_default();
            let complete = KIT
                .into_iter()
                .zip(reserved)
                .map(|(m, n)| depot.stock.wares[m as usize] - n)
                .min()
                .unwrap();
            #[cfg(test)]
            let before = (
                KIT.map(|m| depot.stock.wares[m as usize]),
                depot.stock.helpers(),
            );
            let (arrivals, trained) = depot.replenish(share, complete, percent);
            #[cfg(test)]
            campaign::evaluation::record(depot.owner, |s| {
                let free = std::array::from_fn(|i| before.0[i] - reserved[i]);
                campaign::evaluation::military::stock(s, depot, self.tick, free, before.1, percent);
                s.military
                    .pulse(free, before.1, trained, reserved != [0; 3]);
            });
            self.counts.arrivals += u64::from(arrivals);
            self.counts.trained += u64::from(trained);
            #[cfg(test)]
            if trained != 0 {
                campaign::evaluation::event(
                    depot.owner,
                    self.tick,
                    "recruited",
                    depot.position,
                    usize::from(trained),
                );
            }
            for m in KIT {
                self.works.production.used[m as usize] += u64::from(trained);
            }
        }
    }

    pub(super) fn open_store(&mut self, f: FlagId, builder: WorkerId) {
        let b = self.works.buildings.get_mut(&f).unwrap();
        if self.depot.owner == 0 {
            self.mailbox
                .building(self.tick, mail::Notice::StoreReady, b);
        }
        b.manned = true;
        b.home = true;
        self.stores.insert(
            f,
            Depot {
                position: b.position,
                flag: f,
                owner: self.depot.owner,
                stock: Inventory::default(),
                gate: None,
                door_open: false,
                land: 0,
                logs: Default::default(),
            },
        );
        // The builder is already at the new entrance. Walk indoors before
        // making that worker available to recruit again.
        self.workers.get_mut(&builder).unwrap().home = f;
    }

    pub(super) fn breed(&mut self, net: &Network, f: FlagId) {
        let home = self.nearest(net, f, |d| {
            !self
                .management()
                .policy(d.flag, StockItem::Worker(Job::Donkey), Policy::Stop)
        });
        let b = self.works.buildings.get_mut(&f).unwrap();
        let Some(home) = home else {
            b.step -= 1;
            b.blocked = Some(Blocker::NoDestination);
            return;
        };
        b.started = None;
        b.step = 0;
        b.blocked = None;
        let pos = b.position;
        let id = self.depart(net, home, f, pos, Duty::Returning, None);
        self.workers.get_mut(&id).unwrap().job = Job::Donkey;
        self.works.production.donkeys += 1;
    }

    pub(super) fn promote(&mut self) {
        // Campaign::advance supplies the other ranks on this same tick.
        if !self.contest {
            let mut ranks = std::mem::take(&mut self.local_posts.ranks);
            self.promote_garrisons(&mut ranks, |_| None);
            self.local_posts.ranks = ranks;
        }
    }

    /// Gold's GARRISON::Promote trains one resident of each eligible rank
    /// with a single coin. Descending order rules out double promotions.
    pub(super) fn promote_garrisons(
        &mut self,
        reserves: &mut BTreeMap<Node, Vec<u8>>,
        gate_defender: impl Fn(Node) -> Option<u8>,
    ) {
        let coin = Material::Coin as usize;
        let mut reindex = Vec::new();
        for &f in &self.works.garrisons {
            let b = self.works.buildings.get_mut(&f).unwrap();
            let Some(actor) = b.assigned.filter(|_| b.staffed()) else {
                continue;
            };
            let w = self.workers.get_mut(&actor).unwrap();
            let ranks = reserves
                .get_mut(&b.position)
                .map_or(&mut [][..], Vec::as_mut_slice);
            let mut promoted = 0;
            if b.training > 20 {
                b.training = 0;
                if b.stock[coin] > 0 {
                    let outside = gate_defender(b.position);
                    promoted = academy::promotion_pass(|i| {
                        // Only train a soldier of the defender's rank if a
                        // second one is actually inside. Ties are fungible.
                        if outside == Some(i as u8)
                            && usize::from(w.job == Job::RANKS[i])
                                + ranks.iter().filter(|&&r| r == i as u8).count()
                                < 2
                        {
                            return false;
                        }
                        if w.job == Job::RANKS[i] {
                            w.job = Job::RANKS[i + 1];
                        } else if let Some(rank) = ranks.iter_mut().find(|r| **r == i as u8) {
                            *rank += 1;
                        } else {
                            return false;
                        }
                        true
                    });
                }
            }
            self.works
                .production
                .charge_training(b, promoted, self.depot.owner, self.tick);
            let trained = w.job == Job::General && ranks.iter().all(|&rank| rank == 4);
            if promoted != 0 || trained != b.fully_trained {
                b.fully_trained = trained;
                reindex.push(f);
            }
        }
        for f in reindex {
            self.works.index(f);
        }
    }

    pub fn resident(&self, b: &Building) -> Option<Job> {
        if !b.staffed() {
            return None;
        }
        self.workers.get(&b.assigned?).map(|w| w.job)
    }
    pub fn sight_at(&self, n: Node) -> bool {
        self.works.revealed.contains(&n)
    }
}
