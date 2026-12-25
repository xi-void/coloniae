use crate::roads::FlagId;
use crate::world::{Direction, Layer, Node, Queries, Size, World, WorldRules};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub(super) const BOARD: usize = 1;
pub(super) const HELPER: usize = 0;

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stock {
    Low,
    Normal,
    High,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Inventory {
    pub(crate) wares: [u16; 31],
    pub(crate) workers: [u16; 30],
}

impl Inventory {
    pub fn helpers(&self) -> u16 {
        self.workers[HELPER]
    }
    pub fn boards(&self) -> u16 {
        self.wares[BOARD]
    }
    /// Gold WARE_* and JOB_* indexes, including zero-stock types.
    pub fn wares(&self) -> &[u16; 31] {
        &self.wares
    }
    pub fn workers(&self) -> &[u16; 30] {
        &self.workers
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoldStart {
    pub(crate) priorities: super::Priorities,
    pub(crate) scripts: std::sync::Arc<crate::assets::Scripts>,
    pub(crate) inventory: Inventory,
    pub(crate) speeds: [[u8; 4]; 3],
}

impl GoldStart {
    pub fn inventory(&self) -> &Inventory {
        &self.inventory
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Depot {
    pub position: Node,
    pub flag: FlagId,
    pub owner: u8,
    pub stock: Inventory,
    pub(crate) gate: Option<super::WorkerId>,
    pub(crate) door_open: bool,
    pub(crate) land: u16,
    pub(super) logs: VecDeque<Option<Node>>,
}
impl Depot {
    pub fn land(&self) -> u16 {
        self.land
    }
    pub fn door_open(&self) -> bool {
        self.door_open
    }

    // TRANS::Recruit uses local kits and pre-arrival helpers. Truncate
    // after multiplying, so a lone kit waits at a 90% setting.
    pub(super) fn replenish(&mut self, share: u16, kits: u16, percent: u8) -> (u16, u16) {
        use super::{Job, Material};
        let s = &mut self.stock;
        let incoming = share.max(1).min(100u16.saturating_sub(s.helpers()));
        let possible = s.helpers().min(kits);
        let trained = ((u32::from(possible) * u32::from(percent)) / 100) as u16;
        let slot = &mut s.workers[Job::Private as usize];
        let trained = trained.min(u16::MAX - *slot);
        *slot += trained;
        for m in [Material::Beer, Material::Sword, Material::Shield] {
            s.wares[m as usize] -= trained;
        }
        s.workers[HELPER] = s.helpers() - trained + incoming;
        (incoming, trained)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlacementError {
    Occupied,
    InvalidSite,
    Contested,
    InsufficientSpace,
}

/// Equivalent to the single, uncontested HQ spread. Gold's initial ring
/// wraps, but Spread skips positions off the physical sheet (CURSOR::Walk).
pub(super) fn occupy(
    w: &mut World,
    rules: &WorldRules,
    at: Node,
    owner: u8,
) -> Result<u16, PlacementError> {
    found(w, rules, at, owner, false)
}

/// Original free maps can overlap influence disks (Tor an Tor). Protect
/// the building ring, but let Spread contest the outer ground. The shared
/// campaign territory pass then derives all borders and totals together.
pub(super) fn found(
    w: &mut World,
    rules: &WorldRules,
    at: Node,
    owner: u8,
    free: bool,
) -> Result<u16, PlacementError> {
    use Direction::*;
    let gate = w.neighbour(at, SouthEast);
    let mut ring = BTreeSet::new();
    for center in [at, gate] {
        ring.insert(center);
        ring.extend(Direction::ALL.map(|d| w.neighbour(center, d)));
    }
    if ring.len() != 10 {
        return Err(PlacementError::InsufficientSpace);
    }
    if ring.iter().any(|&p| w.owner(p).is_some()) {
        return Err(PlacementError::Occupied);
    }
    let q = Queries::new(w, rules);
    if !q.site(at).allows(Size::Small) || !q.site(gate).can_flag || q.has_road(gate) {
        return Err(PlacementError::InvalidSite);
    }
    let mut region = BTreeMap::from([(at, 10u8)]);
    let mut fringe = VecDeque::from([at]);
    while let Some(p) = fringe.pop_front() {
        let strength = region[&p];
        if strength < 2 {
            continue;
        }
        for dir in Direction::ALL {
            let next = p.adjacent(dir);
            if next != w.wrap(next) || region.contains_key(&next) {
                continue;
            }
            if w.owner(next).is_some() {
                if !free {
                    return Err(PlacementError::Contested);
                }
                let old = w.get(Layer::Territory, next);
                if old & 128 != 0 || old & 15 >= strength - 1 {
                    continue;
                }
            }
            region.insert(next, strength - 1);
            fringe.push_back(next);
        }
    }
    for &p in &ring {
        region.entry(p).or_insert(0);
    }
    let width = w.width();
    let index = |p: Node| (p.y * width + p.x) as usize;
    // The WLD player start records share their object class with live flags.
    for i in 0..w.plane(Layer::ObjectHigh).len() {
        if w.plane(Layer::ObjectHigh)[i] == 0x80 && w.plane(Layer::ObjectLow)[i] < 7 {
            w.plane_mut(Layer::ObjectLow)[i] = 0;
            w.plane_mut(Layer::ObjectHigh)[i] = 0;
        }
    }
    for (&p, &strength) in &region {
        let i = index(p);
        w.plane_mut(Layer::Owner)[i] = (w.plane(Layer::Owner)[i] & !7) | owner;
        w.plane_mut(Layer::Territory)[i] = strength | if ring.contains(&p) { 128 } else { 0 };
        w.plane_mut(Layer::Right)[i] &= 0x7f;
    }
    // A border edge has two owned endpoints and an outside third vertex.
    for &p in region.keys() {
        for d in [East, SouthEast, SouthWest] {
            let n = w.neighbour(p, d);
            if !region.contains_key(&n) {
                continue;
            }
            if [5, 1].iter().any(|offset| {
                !region.contains_key(&w.neighbour(p, Direction::ALL[(d as usize + offset) % 6]))
            }) {
                w.plane_mut(Layer::Territory)[index(p)] |= 16 << (d as u8);
                for end in [p, n] {
                    w.plane_mut(Layer::Right)[index(end)] |= 0x80;
                }
            }
        }
    }
    for d in [West, NorthWest, NorthEast] {
        let i = index(w.neighbour(at, d));
        w.plane_mut(Layer::Sites)[i] |= 0x80;
    }
    let i = index(at);
    w.plane_mut(Layer::ObjectLow)[i] = 0;
    w.plane_mut(Layer::ObjectHigh)[i] = 0x40;
    w.plane_mut(Layer::Roads)[i] = 0x44;
    Ok(region.len() as u16)
}

// The first resident expands the settlement. Propagate only through neutral
// or friendly nodes on the physical sheet. Recompute just the changed
// border and its neighbours, including seams for the drawn edge endpoints.
pub(super) fn extend(net: &mut crate::roads::Network, site: Node, player: u8, radius: u8) -> u16 {
    let world = net.base.world;
    let mut fringe = VecDeque::from([(site, radius)]);
    let mut seen = BTreeSet::from([site]);
    let mut dirty = BTreeSet::new();
    let mut gained = 0;
    while let Some((at, r)) = fringe.pop_front() {
        if net.queries().owner(at).is_none() {
            net.state.claims.insert(at, player);
            gained += 1;
            dirty.insert(at);
            for d in Direction::ALL {
                dirty.insert(world.neighbour(at, d));
            }
        }
        if r < 2 {
            continue;
        }
        for d in Direction::ALL {
            let p = at.adjacent(d);
            if p == world.wrap(p)
                && seen.insert(p)
                && net.queries().owner(p).is_none_or(|o| o == player)
            {
                fringe.push_back((p, r - 1));
            }
        }
    }
    let mut ends = dirty.clone();
    for &n in &dirty {
        let owned = |p| net.queries().owner(p) == Some(player);
        if !owned(n) {
            continue;
        }
        let mut edges = 0;
        for d in [Direction::East, Direction::SouthEast, Direction::SouthWest] {
            let next = world.neighbour(n, d);
            ends.insert(next);
            if owned(next)
                && [1, 5].iter().any(|offset| {
                    !owned(world.neighbour(n, Direction::ALL[(d as usize + offset) % 6]))
                })
            {
                edges |= 16 << (d as u8);
            }
        }
        net.state.edges.insert(n, edges);
    }
    for n in ends {
        let q = net.queries();
        if q.owner(n) != Some(player) {
            continue;
        }
        let border = q.border_edges(n) != 0
            || Direction::ALL[..3].iter().any(|d| {
                q.border_edges(world.neighbour(n, d.opposite())) & (16 << (*d as u8)) != 0
            });
        net.state.borders.insert(n, border);
    }
    gained
}
