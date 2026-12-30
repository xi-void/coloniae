//! Local resource searches and work away from the building.
use super::*;
use crate::{
    sim::GameplayRng,
    world::{Ground, Layer},
};

// Visit the center separately. Gold continues to the first successful
// ring candidate even when the center satisfied the one-hit limit.
pub(super) fn nearby(
    world: &World,
    origin: Node,
    radius: usize,
) -> impl Iterator<Item = Node> + '_ {
    let mut at = origin;
    (1..=radius)
        .flat_map(|r| {
            std::iter::once(Direction::NorthWest)
                .chain(
                    Direction::ALL
                        .into_iter()
                        .flat_map(move |d| std::iter::repeat_n(d, r)),
                )
                .enumerate()
        })
        .filter_map(move |(step, d)| {
            at = world.neighbour(at, d);
            (step != 0).then_some(at)
        })
}
pub(super) fn extract(net: &mut Network, at: Node, k: BuildingKind, rng: &mut GameplayRng) -> bool {
    use BuildingKind::*;
    let deposit = match k {
        Well => 0x20,
        CoalMine => 0x40,
        IronMine => 0x48,
        GoldMine => 0x50,
        GraniteMine => 0x58,
        _ => return false,
    };
    let q = net.queries();
    #[cfg(test)]
    let _role = crate::profile::role(k.job());
    #[cfg(test)]
    let mut audit = crate::profile::search("extract", (at, k));
    let matches = |n: Node| {
        let v = q.resource(n);
        v & 0xf8 == deposit && v & 7 != 0
    };
    let center = matches(at);
    #[cfg(test)]
    if let Some(a) = &mut audit {
        a.nodes = 1;
    }
    let other = nearby(net.base.world, at, 2).find(|&n| {
        #[cfg(test)]
        if let Some(a) = &mut audit {
            a.nodes += 1;
        }
        matches(n)
    });
    if !center && other.is_none() {
        return false;
    }
    #[cfg(test)]
    if let Some(mut a) = audit {
        a.hit = true;
    }
    let roll = rng.draw();
    let n = if center && (other.is_none() || roll.is_multiple_of(2)) {
        at
    } else {
        other.unwrap()
    };
    if k != Well {
        let left = q.resource(n) - 1;
        net.state.resources.insert(n, left);
    }
    true
}

// Grow returns on odd ticks before the alternating field counter.
// The first three rows advance at ticks 2, 6, 8, even on a short map.
pub(super) const FIELD_PERIOD: u64 = 256 * 3;
pub(super) fn next_growth(row: i32, tick: u64) -> u64 {
    let y = row as u64;
    let first = 2 + 6 * (y / 2) + 4 * (y % 2);
    first + tick.saturating_sub(first).div_ceil(FIELD_PERIOD) * FIELD_PERIOD
}
pub(super) const QUARRY_RADIUS: usize = 8;
pub(super) const QUARRY_CHOICES: usize = 2;

pub(super) fn stone(obj: u16) -> bool {
    obj & 0xfc00 == 0xcc00 && obj & 7 != 0
}
fn ripe(obj: u16) -> bool {
    obj & 0xfc07 == 0xd003
}

impl Works {
    fn schedule_tree(&mut self, n: Node, tick: u64) {
        // Grow visits one tree row every two ticks, including absent rows.
        let first = 2 * (1 + n.y as u64);
        let due = first + tick.saturating_sub(first).div_ceil(512) * 512;
        self.saplings.entry(due).or_default().push(n);
    }
    pub(super) fn initial_fields(&mut self, world: &World) {
        for (n, kind) in world.animal_starts(false) {
            self.animals.entry(n).or_default().push(kind);
        }
        for (i, &hi) in world.plane(Layer::ObjectHigh).iter().enumerate() {
            if hi & 0xfc == 0xc4
                && world.plane(Layer::ObjectLow)[i] & 0x38 < 0x30
                && world.plane(Layer::ObjectLow)[i] & 8 == 0
            {
                let n = Node {
                    x: i as i32 % world.width(),
                    y: i as i32 / world.width(),
                };
                self.schedule_tree(n, 0);
            }
            if hi & 0xfc == 0xd0 && world.plane(Layer::ObjectLow)[i] & 7 < 3 {
                let n = Node {
                    x: i as i32 % world.width(),
                    y: i as i32 / world.width(),
                };
                self.fields.entry(next_growth(n.y, 0)).or_default().push(n);
            }
        }
    }
}

impl Logistics {
    #[cfg(test)]
    pub(crate) fn animal(&self, n: Node) -> Option<u8> {
        self.works.animals.get(&n)?.first().copied()
    }
    pub(super) fn repopulate(&mut self, net: &Network, rng: &mut GameplayRng) {
        self.works.wildlife_scan = self.works.wildlife_scan.wrapping_add(1);
        let cursor = self.works.wildlife_scan;
        // A 256-second sweep, even on smaller maps. Offset passes revisit
        // the same wood at regular intervals without adding a save clock.
        let passes = if cfg!(feature = "forest-wildlife") {
            8
        } else {
            1
        };
        for phase in 0..passes {
            self.visit_forest(net, rng, cursor.wrapping_add(phase * 32), phase);
        }
    }

    fn visit_forest(&mut self, net: &Network, rng: &mut GameplayRng, start: u8, phase: u8) {
        let w = net.base.world;
        let x = i32::from(start % 16) * 16;
        let y = i32::from(start / 16) * 16;
        if x >= w.width() || y >= w.height() {
            return;
        }
        let q = net.queries();
        let max_prey = if cfg!(feature = "forest-wildlife") {
            8
        } else {
            4
        };
        let mut trees = 0;
        let mut animals = 0;
        let mut first = None;
        for y in y..(y + 16).min(w.height()) {
            for x in x..(x + 16).min(w.width()) {
                let n = Node { x, y };
                if let Some(group) = self.works.animals.get(&n) {
                    animals += group
                        .iter()
                        .filter(|&&kind| self.works.scripts.huntable(kind))
                        .count();
                }
                if animals >= max_prey {
                    return;
                }
                if q.object(n) & 0xfc38 == 0xc430 {
                    trees += 1;
                    if first.is_none()
                        && (!cfg!(feature = "forest-wildlife")
                            || (!self.works.animals.contains_key(&n)
                                && !self.works.claims.contains(&n)))
                    {
                        first = Some(n);
                    }
                }
            }
        }
        if cfg!(feature = "forest-wildlife") {
            // Reuse the eight existing slots. Medium woods slow down once
            // half full. Dense woods sustain the fast rate all the way to eight.
            let visits = match trees {
                0..=31 => return,
                32..=64 if animals < 2 => 2,
                32..=64 => return,
                65..=127 if animals < 3 => 8,
                65..=127 if animals < 6 => 4,
                65..=127 => return,
                _ => 8,
            };
            if !phase.is_multiple_of(8 / visits) {
                return;
            }
        } else if trees < 65 {
            return;
        }
        if let Some(at) = first {
            let species = self.works.scripts.species[usize::from(rng.draw() & 7)];
            self.wildlife.add(at, species);
            self.works.animals.entry(at).or_default().push(species);
        }
    }

    pub(super) fn grow_fields(&mut self, net: &mut Network) {
        // Imported growth deadlines exist in each settlement. Only the
        // settlement that still owns the object advances a shared stage.
        if let Some(nodes) = self.works.saplings.remove(&self.tick) {
            for n in nodes {
                if net.state.foreign.scenery.contains_key(&n) {
                    continue;
                }
                let obj = net.queries().object(n);
                if obj & 0xfc08 == 0xc400 && obj & 0x30 != 0x30 {
                    net.set_object(n, obj + 0x10);
                    if obj & 0x30 != 0x20 {
                        self.works.schedule_tree(n, self.tick + 1)
                    }
                }
            }
        }
        if let Some(nodes) = self.works.fields.remove(&self.tick) {
            for n in nodes {
                if net.state.foreign.scenery.contains_key(&n) {
                    continue;
                }
                let obj = net.queries().object(n);
                if obj & 0xfc00 == 0xd000 && obj & 7 < 3 {
                    net.set_object(n, obj + 1);
                    if !ripe(obj + 1) {
                        self.works
                            .fields
                            .entry(self.tick + FIELD_PERIOD)
                            .or_default()
                            .push(n);
                    }
                }
            }
        }
    }

    pub(super) fn start_outside(
        &mut self,
        net: &Network,
        f: FlagId,
        id: WorkerId,
        rng: &mut GameplayRng,
    ) {
        use Outdoor::*;
        let full = self.full(f);
        let b = self.works.buildings.get_mut(&f).unwrap();
        if full && b.kind != BuildingKind::Forester {
            b.blocked = Some(Blocker::FullFlag);
            return;
        }
        let world = net.base.world;
        let gate = net.flag(f).unwrap().position;
        let q = net.queries();
        let same_land =
            |p| world.get(Layer::Continent, p) == world.get(Layer::Continent, b.position);
        #[cfg(test)]
        let _role = crate::profile::role(b.kind.job());
        let (mut work, radius, limit) = match b.kind {
            BuildingKind::Forester => (Plant, 6, 8),
            BuildingKind::Quarry => (Quarry, QUARRY_RADIUS, QUARRY_CHOICES),
            BuildingKind::Hunter => (Shoot(Direction::East), 21, 1),
            BuildingKind::Fishery => (Fish(Direction::East), 8, 3),
            BuildingKind::Farm => (Harvest, 2, 3),
            _ => unreachable!(),
        };
        #[cfg(test)]
        let mut audit = crate::profile::search("resource", b.position);
        // A hunter with no possible prey would visit all 1,386 positions.
        // Probe the live species index only while it is sparse. If the
        // probe cannot prove absence, use the complete ordered ring search.
        if matches!(work, Shoot(_)) && self.works.animals.len() <= radius {
            let mut kinds = self.works.animals.values().flatten();
            if !kinds
                .by_ref()
                .take(radius)
                .any(|&v| self.works.scripts.huntable(v))
                && kinds.next().is_none()
            {
                b.blocked = Some(Blocker::NoGame);
                return;
            }
        }
        let mut claimed_prey = false;
        let mut candidates: Vec<_> = nearby(world, b.position, radius)
            .filter(|&p| {
                #[cfg(test)]
                if let Some(a) = &mut audit {
                    a.nodes += 1;
                }
                if matches!(work, Fish(_)) {
                    let v = q.resource(p);
                    return v & 0x18 == 0 && v & 7 != 0 && q.terrain(p).0 == [Ground::Water; 6];
                }
                same_land(p)
                    && match work {
                        Plant => q.can_plant_tree(p, b.position),
                        Quarry => stone(q.object(p)),
                        Shoot(_) => self.works.animals.get(&p).is_some_and(|group| {
                            if !group.iter().any(|&v| self.works.scripts.huntable(v)) {
                                return false;
                            }
                            // A hunter only takes one candidate. In a shared
                            // wood, keep looking past another worker's claim.
                            if cfg!(feature = "forest-wildlife") && self.works.claims.contains(&p) {
                                claimed_prey = true;
                                return false;
                            }
                            true
                        }),
                        Harvest => ripe(q.object(p)),
                        _ => false,
                    }
            })
            .take(limit)
            .collect();
        if candidates.is_empty() {
            match work {
                Fish(_) | Quarry => {
                    if self.depot.owner == 0 && !b.exhausted {
                        self.mailbox.exhausted(self.tick, b);
                    }
                    b.mark_exhausted();
                    return;
                }
                Shoot(_) => {
                    b.blocked = Some(if claimed_prey {
                        Blocker::NoField
                    } else {
                        Blocker::NoGame
                    });
                    return;
                }
                Harvest => {
                    work = Sow;
                    candidates.extend(
                        nearby(world, b.position, 2)
                            .filter(|&n| {
                                #[cfg(test)]
                                if let Some(a) = &mut audit {
                                    a.nodes += 1;
                                }
                                same_land(n) && q.can_grow(n)
                            })
                            .take(4),
                    );
                }
                _ => {}
            }
        }
        candidates.retain(|p| !self.works.claims.contains(p));
        if candidates.is_empty() {
            b.blocked = Some(Blocker::NoField);
            return;
        }
        let target = candidates[usize::from(rng.draw()) % candidates.len()];
        #[cfg(test)]
        if let Some(mut a) = audit {
            a.hit = true;
        }
        let Some(mut path) = super::forestry::trail(net, gate, target) else {
            b.blocked = Some(Blocker::NoPath);
            return;
        };
        let stand = if matches!(work, Fish(_) | Shoot(_)) {
            let Some(d) = path.pop_back() else {
                b.blocked = Some(Blocker::NoPath);
                return;
            };
            work = if matches!(work, Shoot(_)) {
                Shoot(d)
            } else {
                Fish(d)
            };
            world.neighbour(target, d.opposite())
        } else {
            target
        };
        if matches!(work, Shoot(_)) {
            self.wildlife.reserve(target, &self.works.scripts);
        }
        self.works.claims.insert(target);
        b.home = false;
        b.started = Some(self.tick);
        b.blocked = None;
        let mut w = self.workers.remove(&id).unwrap();
        w.path = path;
        w.duty = Duty::Workplace(
            f,
            Task::Outside {
                target,
                stand,
                work,
                pose: None,
            },
        );
        self.walk(net, &mut w, Direction::SouthEast, true);
        self.workers.insert(id, w);
    }

    pub(super) fn outside(
        &mut self,
        net: &mut Network,
        w: &mut Worker,
        f: FlagId,
        task: Task,
        rng: &mut GameplayRng,
    ) {
        let Task::Outside {
            target,
            stand,
            work,
            pose,
        } = task
        else {
            unreachable!()
        };
        if !self.offroad(net, w, stand) {
            return;
        }
        let step = pose.map_or(0, |i| i + 1);
        if step == 0 {
            let q = net.queries();
            let valid = match work {
                Outdoor::Plant => q.can_plant_tree(target, self.works.buildings[&f].position),
                Outdoor::Sow => q.can_grow(target),
                Outdoor::Quarry => stone(q.object(target)),
                Outdoor::Shoot(_) | Outdoor::Dress => self
                    .works
                    .animals
                    .get(&target)
                    .is_some_and(|a| a.iter().any(|&v| self.works.scripts.huntable(v))),
                Outdoor::Harvest => ripe(q.object(target)),
                Outdoor::Fish(_) => q.resource(target) & 7 != 0,
            };
            if !valid {
                self.wildlife.release(target);
                self.works.claims.remove(&target);
                w.duty = Duty::Workplace(f, Task::Haul);
                return;
            }
            if matches!(work, Outdoor::Fish(_)) {
                let left = q.resource(target) - 1;
                net.state.resources.insert(target, left);
            }
        }
        if step < self.works.scripts.outside(work).len() {
            w.duty = Duty::Workplace(
                f,
                Task::Outside {
                    target,
                    stand,
                    work,
                    pose: Some(step),
                },
            );
            return;
        }
        if let Outdoor::Shoot(dir) = work {
            // The final step is made after the shot, before dressing the game.
            self.works.carcasses.insert(target);
            w.path.push_back(dir);
            w.duty = Duty::Workplace(
                f,
                Task::Outside {
                    target,
                    stand: target,
                    work: Outdoor::Dress,
                    pose: None,
                },
            );
            return;
        }
        self.works.claims.remove(&target);
        let cargo = match work {
            Outdoor::Plant => {
                let mut winner = None;
                let mut best = 0;
                for &kind in &self.works.scripts.plantable {
                    let roll = 1 + rng.draw() % 200;
                    if roll > best {
                        best = roll;
                        winner = Some(kind)
                    }
                }
                let hut = self.works.buildings[&f].position;
                if let Some(kind) = winner.filter(|_| net.queries().can_plant_tree(target, hut)) {
                    net.set_object(target, 0xc400 | (kind << 6) | (rng.draw() & 7));
                    self.works.schedule_tree(target, self.tick);
                    self.works.production.trees_planted += 1;
                }
                None
            }
            Outdoor::Quarry => {
                let obj = net.queries().object(target);
                if stone(obj) {
                    net.set_object(target, if obj & 7 == 1 { 0 } else { obj - 1 });
                    self.works.production.quarried += 1;
                    Some(Material::Stone)
                } else {
                    None
                }
            }
            Outdoor::Dress => {
                self.works.carcasses.remove(&target);
                let kind = self.wildlife.harvest(target);
                let group = self.works.animals.get_mut(&target).unwrap();
                let i = group
                    .iter()
                    .position(|&k| kind.map_or_else(|| self.works.scripts.huntable(k), |v| v == k))
                    .unwrap();
                group.remove(i);
                if group.is_empty() {
                    self.works.animals.remove(&target);
                }
                self.works.production.hunted += 1;
                Some(Material::Ham)
            }
            Outdoor::Shoot(_) => unreachable!(),
            Outdoor::Sow => {
                if net.queries().can_grow(target) {
                    net.set_object(target, 0xd000 | ((rng.draw() & 1) << 8));
                    self.works.production.planted += 1;
                    self.works
                        .fields
                        .entry(next_growth(target.y, self.tick))
                        .or_default()
                        .push(target);
                }
                None
            }
            Outdoor::Harvest => {
                let kind = (net.queries().object(target) >> 8) & 3;
                net.set_object(target, 0xd400 | (5 * 0x80) | (36 + kind * 5));
                let delay = (target.y as u64 + 256 - ((self.tick - 1) % 256)) % 256;
                self.works
                    .decaying
                    .entry(self.tick + delay)
                    .or_default()
                    .push(target);
                Some(Material::Grain)
            }
            Outdoor::Fish(_) => Some(Material::Fish),
        };
        if let Some(m) = cargo {
            self.make_cargo(w, m, None, f);
            self.works.production.produced[m as usize] += 1;
            self.history.output(m);
        }
        w.duty = Duty::Workplace(f, Task::Haul);
    }
}
