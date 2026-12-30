//! Player decisions belong to the simulation. UI page, selection and pressed
//! state stay on the host. See docs/M012_MANAGEMENT.md for the Gold traces.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StockItem {
    Ware(Material),
    Worker(Job),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Policy {
    Stop,
    Export,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Manage {
    Production(FlagId, bool),
    Coins(FlagId, bool),
    /// Change one of the seven military percentages by one Gold step.
    Military(u8, bool),
    ResetMilitary,
    /// Move from one position to another by adjacent swaps.
    Transport(u8, u8),
    ResetTransport,
    Storage(FlagId, StockItem, Policy),
    /// Old recordings derived the next value from the current page bits.
    StoragePage(FlagId, bool, Policy),
    /// Rank zero is the private. This setting is local to the HQ.
    Reserve(u8, bool),
    /// Gold's per-window "all" button sends an explicit value on each press.
    /// Append to retain the discriminants of previously saved commands.
    SetStoragePage(FlagId, bool, Policy, bool),
    DeleteMail(u64),
    ReadMail(u64),
    RemindSave {
        hour: bool,
    },
}

impl Manage {
    pub fn flag(self) -> Option<FlagId> {
        match self {
            Self::Production(f, _)
            | Self::Coins(f, _)
            | Self::Storage(f, ..)
            | Self::StoragePage(f, ..)
            | Self::SetStoragePage(f, ..) => Some(f),
            _ => None,
        }
    }
}

const GROUPS: usize = 14;
const WARES: u64 = (1 << Material::ALL.len()) - 1;
const WORKERS: u64 = ((1 << Job::ALL.len()) - 1) << Material::ALL.len();

impl StockItem {
    fn bit(self) -> u64 {
        1 << match self {
            Self::Worker(j) => Material::ALL.len() + j as usize,
            Self::Ware(m) => m as usize,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Storage {
    stop: u64,
    export: u64,
    next_worker: bool,
}

impl Storage {
    fn apply(&mut self, policy: Policy, mask: u64, value: Option<bool>) -> u64 {
        let flags = match policy {
            Policy::Stop => &mut self.stop,
            Policy::Export => &mut self.export,
        };
        let before = *flags;
        if value.unwrap_or(before & mask != mask) {
            *flags |= mask;
        } else {
            *flags &= !mask;
        }
        let changed = before ^ *flags;
        if self.export == 0 {
            self.next_worker = false;
        }
        changed
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Management {
    stopped: BTreeSet<FlagId>,
    no_coins: BTreeSet<FlagId>,
    storage: BTreeMap<FlagId, Storage>,
    military: [u8; 7],
    order: Option<[u8; GROUPS]>,
    held: [u8; 5],
    wanted: [u8; 5],
}

impl Default for Management {
    fn default() -> Self {
        Self {
            stopped: BTreeSet::new(),
            no_coins: BTreeSet::new(),
            storage: BTreeMap::new(),
            military: [100, 50, 100, 50, 10, 30, 100],
            order: None,
            held: [0; 5],
            wanted: [0; 5],
        }
    }
}

impl Management {
    /// The original seven percentages are always rebound from the
    /// scenario. Save only orders the native controller may issue.
    pub(crate) fn computer_orders(&self) -> Self {
        Self {
            stopped: self.stopped.clone(),
            no_coins: self.no_coins.clone(),
            held: self.held,
            wanted: self.wanted,
            ..Default::default()
        }
    }

    pub(super) fn computer_mood(&mut self, settings: [u8; 7]) {
        self.military = settings;
    }

    pub fn producing(&self, f: FlagId) -> bool {
        !self.stopped.contains(&f)
    }
    pub fn coins(&self, f: FlagId) -> bool {
        !self.no_coins.contains(&f)
    }
    pub(crate) fn ordering(&self, f: FlagId) -> bool {
        self.producing(f) && self.coins(f)
    }
    pub fn military(&self, i: u8) -> u8 {
        self.military.get(i as usize).copied().unwrap_or_default()
    }
    pub(crate) fn occupation_settings(&self) -> [u8; 3] {
        [self.military[4], self.military[5], self.military[6]]
    }

    pub(super) fn prefer_strong(&self) -> bool {
        self.military[1] >= 50
    }

    pub fn reserve(&self, rank: u8) -> (u8, u8) {
        let i = rank as usize;
        self.held.get(i).map_or((0, 0), |&n| (n, self.wanted[i]))
    }
    pub fn policy(&self, f: FlagId, item: StockItem, policy: Policy) -> bool {
        self.storage.get(&f).is_some_and(|s| {
            let flags = match policy {
                Policy::Stop => s.stop,
                Policy::Export => s.export,
            };
            flags & item.bit() != 0
        })
    }
    fn receiving(&self, f: FlagId, offered: u64) -> u64 {
        self.storage
            .get(&f)
            .map_or(offered, |s| offered & !(s.stop | s.export))
    }
    pub(super) fn accepts(&self, f: FlagId, item: StockItem) -> bool {
        self.receiving(f, item.bit()) != 0
    }
}

fn step(i: usize) -> u8 {
    if (1..=3).contains(&i) {
        25
    } else {
        10
    }
}

impl Works {
    /// Completion and conquest start a new owner's orders. Construction
    /// needs an open entrance, and a restored post already has a switch.
    pub(super) fn register_garrison(&mut self, f: FlagId) {
        self.garrisons.insert(f);
        self.management.no_coins.insert(f);
    }
}

impl Logistics {
    pub fn management(&self) -> &Management {
        &self.works.management
    }

    /// New Gold games request one of each rank. Existing snapshots without
    /// this feature keep all soldiers available until the player opts in.
    pub fn initialize_reserve(&mut self) {
        self.works.management.wanted = [1; 5];
    }

    fn controls_building(&self, f: FlagId, coins: bool) -> bool {
        self.building(f).is_some_and(|b| {
            b.stage == Stage::Ready
                && !b.kind.store()
                && b.kind != BuildingKind::Lookout
                && (b.kind.garrison() != 0) == coins
        })
    }

    pub(super) fn controls_store(&self, f: FlagId) -> bool {
        (self.has_headquarters() && self.depot.flag == f) || self.stores.contains_key(&f)
    }

    pub(super) fn clear_controls(&mut self, f: FlagId) {
        let m = &mut self.works.management;
        m.no_coins.remove(&f);
        m.stopped.remove(&f);
        m.storage.remove(&f);
    }

    pub fn restore_management(&mut self, value: Management) -> bool {
        if value
            .stopped
            .iter()
            .any(|&f| !self.controls_building(f, false))
            || value
                .no_coins
                .iter()
                .any(|&f| !self.controls_building(f, true))
            || value.storage.iter().any(|(&f, s)| {
                !self.controls_store(f)
                    || (s.stop | s.export) & !(WARES | WORKERS) != 0
                    || s.stop | s.export == 0
                    || (s.next_worker && s.export == 0)
            })
            || value
                .military
                .iter()
                .enumerate()
                .any(|(i, &n)| n > 100 || !n.is_multiple_of(step(i)))
            || value.order.is_some_and(|mut order| {
                order.sort_unstable();
                order.into_iter().ne(0..GROUPS as u8)
            })
            || value
                .held
                .iter()
                .zip(value.wanted)
                .enumerate()
                .any(|(i, (&held, wanted))| {
                    held > wanted
                        || wanted > 15
                        || self.depot.stock.workers[Job::RANKS[i] as usize]
                            .checked_add(u16::from(held))
                            .is_none()
                })
        {
            return false;
        }
        self.works.management = value;
        true
    }

    pub fn manage(&mut self, player: u8, order: Manage) -> bool {
        if player != self.depot.owner {
            return false;
        }
        match order {
            Manage::DeleteMail(id) => return self.mailbox.delete(id),
            Manage::ReadMail(id) => return self.mailbox.read(id),
            Manage::RemindSave { hour } => {
                self.mailbox.post(
                    self.tick,
                    super::mail::Notice::SaveDue { hour },
                    None,
                    None,
                    0,
                );
                return true;
            }
            Manage::Production(f, on) | Manage::Coins(f, on) => {
                let coins = matches!(order, Manage::Coins(..));
                if !self.controls_building(f, coins) {
                    return false;
                }
                let set = if coins {
                    &mut self.works.management.no_coins
                } else {
                    &mut self.works.management.stopped
                };
                if on {
                    set.remove(&f);
                    self.works.index(f);
                } else {
                    set.insert(f);
                    // A porter that has left already owns a physical load.
                    self.cancel_requests(|v, _| v.to_building && v.target == f);
                }
            }
            Manage::Storage(f, _, policy)
            | Manage::StoragePage(f, _, policy)
            | Manage::SetStoragePage(f, _, policy, _) => {
                if !self.controls_store(f) {
                    return false;
                }
                let page = |people| if people { WORKERS } else { WARES };
                let (mask, value) = match order {
                    Manage::Storage(_, item, _) => (item.bit(), None),
                    Manage::StoragePage(_, people, _) => (page(people), None),
                    Manage::SetStoragePage(_, people, _, on) => (page(people), Some(on)),
                    _ => unreachable!(),
                };
                let storage = &mut self.works.management.storage;
                let entry = storage.entry(f).or_default();
                let changed = entry.apply(policy, mask, value);
                if entry.stop | entry.export == 0 {
                    storage.remove(&f);
                }
                if changed & WARES != 0 {
                    self.wake_store(f);
                }
                // Reopening a door can unblock a returning worker even
                // though no road changed, so retry on the next step.
                if policy == Policy::Stop && changed & WORKERS != 0 {
                    for w in self.workers.values_mut().filter(|w| {
                        w.duty == Duty::Returning && changed & StockItem::Worker(w.job).bit() != 0
                    }) {
                        w.retry_revision = None;
                    }
                }
            }
            Manage::Military(i, up) => {
                let i = i as usize;
                let Some(v) = self.works.management.military.get_mut(i) else {
                    return false;
                };
                *v = if up {
                    (*v + step(i)).min(100)
                } else {
                    v.saturating_sub(step(i))
                };
            }
            Manage::ResetMilitary => {
                self.works.management.military = Management::default().military
            }
            Manage::Transport(from, to) => {
                let (from, to) = (from as usize, to as usize);
                if from >= GROUPS || to >= GROUPS {
                    return false;
                }
                if from == to {
                    return true;
                }
                let mut order = self.transport_order();
                let group = order.remove(from);
                order.insert(to, group);
                self.works.management.order =
                    Some(order.try_into().expect("fixed number of groups"));
            }
            Manage::ResetTransport => self.works.management.order = None,
            Manage::Reserve(_, _) if !self.has_headquarters() => return false,
            Manage::Reserve(rank, up) => {
                let i = rank as usize;
                let m = &mut self.works.management;
                let Some(n) = m.wanted.get_mut(i) else {
                    return false;
                };
                if up {
                    *n = (*n + 1).min(15);
                    self.fill_reserve();
                } else {
                    *n = n.saturating_sub(1);
                    if m.held[i] > *n {
                        m.held[i] -= 1;
                        self.depot.stock.workers[Job::RANKS[i] as usize] += 1;
                    }
                }
            }
        }
        true
    }

    /// Default rank comes from the user's executable. Synthetic inventories
    /// with tied ranks use the group number as a stable UI tie breaker.
    pub fn transport_order(&self) -> Vec<u8> {
        if let Some(order) = self.management().order {
            return order.to_vec();
        }
        let mut rank = [u8::MAX; GROUPS];
        for m in Material::ALL {
            let r = &mut rank[m.group() as usize];
            *r = (*r).min(self.works.priorities.rank[m as usize]);
        }
        let mut order: Vec<u8> = (0..GROUPS as u8).collect();
        order.sort_by_key(|&g| rank[g as usize]);
        order
    }

    pub(super) fn transport_rank(&self, m: Material) -> u8 {
        match self.management().order {
            None => self.works.priorities.rank[m as usize],
            Some(order) => order
                .iter()
                .position(|&g| g == m.group())
                .expect("validated permutation") as u8,
        }
    }

    pub(super) fn release_reserve(&mut self) -> [u8; 5] {
        let management = &mut self.works.management;
        management.wanted = [0; 5];
        std::mem::take(&mut management.held)
    }

    pub(super) fn fill_reserve(&mut self) {
        let m = &mut self.works.management;
        for (i, j) in Job::RANKS.into_iter().enumerate() {
            let free = &mut self.depot.stock.workers[j as usize];
            if m.held[i] < m.wanted[i] && *free > 0 {
                *free -= 1;
                m.held[i] += 1;
            }
        }
    }

    pub(super) fn preferred_ranks(&self) -> impl Iterator<Item = Job> {
        let mut ranks = Job::RANKS;
        if self.management().prefer_strong() {
            ranks.reverse();
        }
        ranks.into_iter()
    }

    pub(crate) fn hq_defender(&self) -> Option<u8> {
        self.pick_soldier(&self.depot)
            .map(|job| job as u8 - Job::Private as u8)
            .or_else(|| {
                self.management()
                    .held
                    .iter()
                    .position(|&n| n > 0)
                    .map(|i| i as u8)
            })
    }
    pub(crate) fn hq_casualty(&mut self, rank: u8) {
        let i = rank as usize;
        let free = &mut self.depot.stock.workers[Job::RANKS[i] as usize];
        if *free > 0 {
            *free -= 1;
        } else {
            self.works.management.held[i] -= 1;
        }
    }
    /// The workplace and arrived reinforcements form one garrison. Keep
    /// arrival order and the resident ID out of rank comparisons.
    pub(crate) fn stationed(&self, b: &Building, reinforcements: &[u8]) -> [usize; 5] {
        let mut counts = [0; Job::RANKS.len()];
        if let Some(job) = self.resident(b) {
            if let Some(i) = Job::RANKS.iter().position(|&j| j == job) {
                counts[i] += 1;
            }
        }
        for &rank in reinforcements {
            counts[usize::from(rank)] += 1;
        }
        counts
    }

    pub fn occupation(&self, f: FlagId, threat: u8) -> u8 {
        let Some(cap) = self
            .building(f)
            .map(|b| b.kind.garrison())
            .filter(|&n| n != 0)
        else {
            return 0;
        };
        self.occupation_for(cap, threat)
    }

    pub(super) fn occupation_for(&self, cap: u8, threat: u8) -> u8 {
        let percent = self.management().military(4 + threat.min(2));
        ((u16::from(cap) * u16::from(percent) / 100) as u8).max(1)
    }

    pub(super) fn accepts(&self, f: FlagId, item: StockItem) -> bool {
        self.controls_store(f) && self.management().accepts(f, item)
    }

    // Gold sends before looking for a destination. Native transfers check
    // first so a refused worker stays in stock. Preserve job order among
    // eligible workers, checking each receiving depot's route at most once.
    fn worker_transfer(&self, net: &Network, from: FlagId, mask: u64) -> Option<(Job, FlagId)> {
        let stock = &self.store(from).stock;
        let mut offered = mask & WORKERS;
        for j in Job::ALL {
            if stock.workers[j as usize] == 0 {
                offered &= !StockItem::Worker(j).bit();
            }
        }
        if offered == 0 {
            return None;
        }
        self.depots()
            .filter(|d| d.flag != from)
            .filter_map(|d| {
                let accepted = self.management().receiving(d.flag, offered) >> Material::ALL.len();
                if accepted == 0 {
                    return None;
                }
                let cost = net.route(d.flag, from, Mode::Walk).ok()?.route?.cost;
                Some((accepted.trailing_zeros() as usize, cost, d.flag))
            })
            .min()
            .map(|(index, _, to)| (Job::ALL[index], to))
    }

    fn export_ware(&mut self, net: &Network, from: FlagId, mask: u64) {
        // A pending reservation already owns this goods turn. No stock at
        // this source is reserved once this guard passes.
        let offered = mask & WARES;
        if offered == 0
            || self.full(from)
            || self.requests.iter().any(|id| self.wares[id].source == from)
        {
            return;
        }
        let receiving = self.depots().filter(|d| d.flag != from).fold(0, |bits, d| {
            bits | self.management().receiving(d.flag, offered)
        });
        let stock = &self.store(from).stock;
        let mut candidates: Vec<_> = Material::ALL
            .into_iter()
            .filter(|&m| {
                let bit = StockItem::Ware(m).bit();
                offered & bit != 0
                    && stock.wares[m as usize] != 0
                    && (receiving & bit != 0 || !self.works.consumers[m as usize].is_empty())
            })
            .collect();
        candidates.sort_unstable_by_key(|&m| (self.transport_rank(m), m as usize));
        for m in candidates {
            if let Some(to) = self.destination(net, from, m) {
                self.reserve_delivery(from, to, m);
                break;
            }
        }
    }

    pub(super) fn freight_departed(&mut self, from: FlagId) {
        if let Some(s) = self.works.management.storage.get_mut(&from) {
            s.next_worker = s.export & WORKERS != 0;
        }
    }

    /// Keep a ready porter’s turn until the regular order phase actually
    /// releases it. A blocked or empty goods queue cannot hold the door.
    fn goods_turn(&mut self, net: &Network, from: FlagId, mask: u64) -> bool {
        if self.full(from) {
            return false;
        }
        self.export_ware(net, from, mask);
        self.requests.iter().any(|id| {
            let w = &self.wares[id];
            w.source == from && net.freight(from, w.target, &self.load).is_some()
        })
    }

    pub(super) fn process_transfers(&mut self, net: &Network, goods_due: bool) {
        #[cfg(test)]
        let _timing = crate::profile::time("transfers");
        let active: Vec<_> = self
            .management()
            .storage
            .iter()
            .filter_map(|(&f, s)| {
                (s.export != 0 && (goods_due || s.export & WORKERS != 0)).then_some((
                    f,
                    s.export,
                    s.next_worker,
                ))
            })
            .collect();
        for (from, mask, worker) in active {
            if self.exit_busy(from) {
                continue;
            }
            if !worker && self.goods_turn(net, from, mask) {
                continue;
            }
            if mask & WORKERS != 0 {
                if let Some((job, to)) = self.worker_transfer(net, from, mask) {
                    let id = self.send_from(net, from, Duty::Transfer(to), None);
                    self.workers.get_mut(&id).unwrap().job = job;
                    self.store_mut(from).stock.workers[job as usize] -= 1;
                    self.works
                        .management
                        .storage
                        .get_mut(&from)
                        .unwrap()
                        .next_worker = false;
                    continue;
                }
            }
            if worker {
                self.export_ware(net, from, mask);
            }
        }
    }
}
