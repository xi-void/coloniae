//! A request reserves at one specific gate. A porter can return a blocked
//! load only to its source. Input demand is still indexed by destination.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HireError {
    Unavailable,
    NoPath,
    DoorBusy,
}

impl Logistics {
    pub fn depots(&self) -> impl Iterator<Item = &Depot> {
        std::iter::once(&self.depot).chain(self.stores.values())
    }
    pub fn depot_at(&self, n: Node) -> Option<&Depot> {
        if self.depot.position == n {
            return Some(&self.depot);
        }
        self.stores.get(self.works.at.get(&n)?)
    }
    pub(super) fn store(&self, f: FlagId) -> &Depot {
        if f == self.depot.flag {
            &self.depot
        } else {
            &self.stores[&f]
        }
    }
    pub(super) fn store_mut(&mut self, f: FlagId) -> &mut Depot {
        if f == self.depot.flag {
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
        self.depots()
            .filter(|d| accept(d))
            .filter_map(|d| Some((net.route(d.flag, to, Mode::Walk).ok()?.route?.cost, d.flag)))
            .min()
            .map(|(_, f)| f)
    }
    // An occupied exit can delay a real recruit even while another
    // depot is open. Only report a broken route if no candidate can walk.
    pub(super) fn hiring(&self, net: &Network, to: FlagId, job: Job) -> Result<FlagId, HireError> {
        let eligible = |d: &Depot| {
            d.stock.workers[job as usize] > 0
                || (job != Job::Private
                    && d.stock.helpers() > 0
                    && job.tool().is_none_or(|m| d.stock.wares[m as usize] > 0))
        };
        if let Some(f) = self.nearest(net, to, |d| d.gate.is_none() && eligible(d)) {
            Ok(f)
        } else if self
            .nearest(net, to, |d| d.gate.is_some() && eligible(d))
            .is_some()
        {
            Err(HireError::DoorBusy)
        } else if self.depots().any(eligible) {
            Err(HireError::NoPath)
        } else {
            Err(HireError::Unavailable)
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
        self.depots()
            .filter(|d| self.stock_left(d, m) > 0)
            .filter_map(|d| Some((net.freight(d.flag, to, &self.load)?.cost, d.flag)))
            .min()
            .map(|(_, f)| f)
    }
    pub(super) fn replenish_stores(&mut self) {
        let share = (usize::from(self.depot.land) / 200 / (1 + self.stores.len())) as u16;
        for depot in std::iter::once(&mut self.depot).chain(self.stores.values_mut()) {
            let (arrivals, trained) = depot.replenish(share);
            self.counts.arrivals += u64::from(arrivals);
            self.counts.trained += u64::from(trained);
            for m in [Material::Beer, Material::Sword, Material::Shield] {
                self.works.production.used[m as usize] += u64::from(trained);
            }
        }
    }

    pub(super) fn open_store(&mut self, f: FlagId, builder: WorkerId) {
        let b = self.works.buildings.get_mut(&f).unwrap();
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
        let home = self.nearest(net, f, |_| true);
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

    // Default, unthreatened occupation is 10% of capacity, minimum one.
    // Every Gold garrison holds fewer than ten, so the single resident
    // remains a real Worker. Promotion changes that worker in place.
    pub(super) fn promote(&mut self) {
        for &f in &self.works.garrisons {
            let b = self.works.buildings.get_mut(&f).unwrap();
            if b.training <= 20 {
                continue;
            }
            b.training = 0;
            let coin = Material::Coin as usize;
            if b.stock[coin] == 0 {
                continue;
            }
            let w = self.workers.get_mut(&b.assigned.unwrap()).unwrap();
            if let Some(&next) = Job::RANKS.get(w.job as usize + 1 - Job::Private as usize) {
                w.job = next;
                b.stock[coin] -= 1;
                self.works.production.used[coin] += 1;
                self.works.production.promotions += 1;
                b.fully_trained = next == Job::General;
                if b.fully_trained {
                    self.works.consumers[coin].remove(&f);
                } else {
                    self.works.consumers[coin].insert(f);
                }
            }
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
