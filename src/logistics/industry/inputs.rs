//! Production pull. The persisted consumer sets describe individual slots.
//! An offer from a store competes for its next porter, never for a carrier
//! or for a slot at an intermediate flag.
use super::*;
use std::cmp::Reverse;

/// Derived scheduling state. A cold read checks every material. A warm read can
/// omit those for which no additional match was possible. No order, age,
/// supplier choice or path survives here.
#[derive(Default, Debug)]
pub(in crate::logistics) struct InputWake {
    revision: Option<u64>,
    changed: u32,
    over_budget: u32,
    imports: BTreeMap<(FlagId, Material), u8>,
}

impl Clone for InputWake {
    fn clone(&self) -> Self {
        Self::default()
    }
}
impl PartialEq for InputWake {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for InputWake {}

impl InputWake {
    pub(in crate::logistics) fn material(&mut self, m: Material) {
        self.changed |= 1 << m as usize;
    }

    pub(in crate::logistics) fn store(&mut self, stock: &[u16; 31]) {
        for m in Material::ALL {
            if stock[m as usize] != 0 {
                self.material(m);
            }
        }
    }

    pub(in crate::logistics) fn imports(&mut self, incoming: BTreeMap<(FlagId, Material), u8>) {
        if self.imports != incoming {
            for ((_, m), _) in std::mem::replace(&mut self.imports, incoming) {
                if m == Material::Fish {
                    for &food in economy::FOOD {
                        self.material(food);
                    }
                } else {
                    self.material(m);
                }
            }
        }
    }

    pub(in crate::logistics) fn room(&self, b: &Building, m: Material) -> u8 {
        let arriving = self
            .imports
            .get(&(b.flag, m.input_group()))
            .copied()
            .unwrap_or(0);
        b.deficit(m).saturating_sub(arriving)
    }

    pub(in crate::logistics) fn network_changed(&mut self) {
        self.revision = None;
    }

    pub(in crate::logistics) fn cheaper_route(&mut self) {
        self.changed |= self.over_budget;
    }

    fn take(&mut self, revision: u64) -> u32 {
        let changed = std::mem::take(&mut self.changed);
        if self.revision.replace(revision) != Some(revision) {
            self.over_budget = 0;
            return u32::MAX;
        }
        if changed == 0 {
            return 0;
        }
        // Include previously blocked contenders in equal-rank rotation
        // whenever there is work, just as on a cold restore.
        changed | std::mem::take(&mut self.over_budget)
    }
}

impl Material {
    pub(in crate::logistics) fn input_group(self) -> Self {
        if economy::FOOD.contains(&self) {
            Material::Fish
        } else {
            self
        }
    }
}

impl Building {
    /// Keep the native per-food slots readable, including older mines
    /// already holding more than the new common meal target.
    pub(in crate::logistics) fn deficit(&self, m: Material) -> u8 {
        if !self.wants(m) {
            return 0;
        }
        let i = m as usize;
        if self.stage == Stage::Construction {
            return self.cost(m) - self.built[i] - self.stock[i] - self.inbound[i];
        }
        let slots = self.kind.capacity(m);
        if self.kind.size() == Size::Mine {
            return economy::FOOD.iter().fold(slots, |room, &meal| {
                let j = meal as usize;
                room.saturating_sub(self.stock[j] + self.inbound[j])
            });
        }
        slots - self.stock[i] - self.inbound[i]
    }
}

// A component number is a temporary lookup key only. It never orders work
// or breaks ties, and is not retained across an edit or a restore.
type Offers = BTreeMap<(usize, Material), BTreeMap<FlagId, u16>>;

impl Logistics {
    pub(in crate::logistics) fn wake_store(&mut self, f: FlagId) {
        let stock = self.store(f).stock.wares;
        self.works.wake.store(&stock);
    }

    pub(in crate::logistics) fn balance_inputs(&mut self, net: &Network) {
        let changed = self.works.wake.take(net.revision());
        if changed != 0 {
            self.match_inputs(net, changed);
        }
    }

    fn offers(&self, net: &Network, wanted: &[Material]) -> Offers {
        let mut free: BTreeMap<_, _> = self
            .depots()
            .filter(|d| !self.full(d.flag))
            .map(|d| (d.flag, d.stock.wares))
            .collect();
        for id in &self.requests {
            let w = &self.wares[id];
            if w.to_building
                && w.material != Material::Coin
                && self
                    .building(w.target)
                    .is_some_and(|b| b.stage == Stage::Ready && b.kind.capacity(w.material) > 0)
            {
                // One staged porter per gate. Earlier departures have no
                // bearing on what this store can offer next.
                free.remove(&w.source);
            } else if let Some(stock) = free.get_mut(&w.source) {
                stock[w.material as usize] -= 1;
            }
        }
        let mut offers = Offers::new();
        for (f, stock) in free {
            for &m in wanted {
                let n = stock[m as usize];
                if n != 0 {
                    offers
                        .entry((net.freight_component(f, &self.load), m))
                        .or_default()
                        .insert(f, n);
                }
            }
        }
        offers
    }

    fn input_supplier(
        &self,
        net: &Network,
        to: FlagId,
        stock: &BTreeMap<FlagId, u16>,
    ) -> Option<FlagId> {
        #[cfg(test)]
        let _timing = crate::profile::time("input_supplier");
        net.supplier(to, Mode::Ware, &self.load, stock.keys().copied())
    }

    fn match_inputs(&mut self, net: &Network, changed: u32) {
        #[cfg(test)]
        let _timing = crate::profile::time("request_inputs");
        let mut wanted = Material::ALL;
        let mut len = 0;
        for m in Material::ALL {
            if changed & (1 << m as usize) != 0
                && m != Material::Coin
                && !self.works.consumers[m as usize].is_empty()
            {
                wanted[len] = m;
                len += 1;
            }
        }
        let wanted = &wanted[..len];
        if wanted.is_empty() {
            return;
        }
        let mut offers = self.offers(net, wanted);
        if offers.is_empty() {
            return;
        }

        let mut orders = Vec::new();
        for &m in wanted {
            for &f in &self.works.consumers[m as usize] {
                if !offers.contains_key(&(net.freight_component(f, &self.load), m)) {
                    continue;
                }
                let b = &self.works.buildings[&f];
                let missing = self.works.wake.room(b, m);
                if b.stage != Stage::Ready || missing == 0 || !self.management().ordering(f) {
                    continue;
                }
                let blocked =
                    b.blocked == Some(Blocker::Missing(m)) || b.blocked == Some(Blocker::NoFood);
                let rank = (
                    missing < b.kind.capacity(m),
                    !b.staffed(),
                    Reverse(b.input_score(m, &self.works.priorities)),
                    !blocked,
                );
                orders.push((rank, f, m));
            }
        }

        // Protect unpaid construction costs without putting a site's
        // entire bill into the departure FIFO.
        for m in [Material::Board, Material::Stone] {
            if !orders.iter().any(|o| o.2 == m) {
                continue;
            }
            for &f in &self.works.consumers[m as usize] {
                let b = &self.works.buildings[&f];
                if b.stage != Stage::Construction {
                    continue;
                }
                let Some(stock) = offers.get_mut(&(net.freight_component(f, &self.load), m)) else {
                    continue;
                };
                let mut left = u16::from(b.deficit(m));
                while left > 0 && !stock.is_empty() {
                    let Some(source) = self.input_supplier(net, f, stock) else {
                        break;
                    };
                    let n = stock.get_mut(&source).unwrap();
                    let protected = left.min(*n);
                    left -= protected;
                    *n -= protected;
                    if *n == 0 {
                        stock.remove(&source);
                    }
                }
            }
            // An entirely protected supply must not affect rotation of
            // other goods when rebuilding the index from a cold save.
            orders.retain(|&(_, f, ware)| {
                ware != m || !offers[&(net.freight_component(f, &self.load), m)].is_empty()
            });
        }

        orders.sort_unstable();
        for equal in orders.chunk_by_mut(|a, b| a.0 == b.0) {
            let first = self.counts.dispatched as usize % equal.len();
            equal.rotate_left(first);
            for &(_, f, m) in equal.iter() {
                let component = net.freight_component(f, &self.load);
                let stock = &offers[&(component, m)];
                // An earlier grant may have taken the last shared meal.
                if stock.is_empty() || self.works.wake.room(&self.works.buildings[&f], m) == 0 {
                    continue;
                }
                let Some(source) = self.input_supplier(net, f, stock) else {
                    // Same component but outside the live cost budget.
                    // A change in traffic alone can make this route valid.
                    #[cfg(test)]
                    campaign::evaluation::record(self.depot.owner, |s| s.failed_supply += 1);
                    self.works.wake.over_budget |= 1 << m as usize;
                    continue;
                };
                let district = (component, Material::Log)..=(component, Material::Boat);
                for (_, stock) in offers.range_mut(district) {
                    stock.remove(&source);
                }
                self.reserve_delivery(source, f, m);
            }
        }
    }
}
