//! Local resource searches and work away from the building.
use super::*;
use crate::{
    sim::GameplayRng,
    world::{Ground, Layer},
};

// Visit the center separately. Gold continues to the first successful
// ring candidate even when the center satisfied the one-hit limit.
fn nearby(world: &World, origin: Node, radius: usize) -> impl Iterator<Item = Node> + '_ {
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
    let matches = |n: Node| {
        let v = q.resource(n);
        v & 0xf8 == deposit && v & 7 != 0
    };
    let center = matches(at);
    let other = nearby(net.base.world, at, 2).find(|&n| matches(n));
    if !center && other.is_none() {
        return false;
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
const FIELD_PERIOD: u64 = 256 * 3;
fn next_growth(row: i32, tick: u64) -> u64 {
    let y = row as u64;
    let first = 2 + 6 * (y / 2) + 4 * (y % 2);
    first + tick.saturating_sub(first).div_ceil(FIELD_PERIOD) * FIELD_PERIOD
}
fn ripe(obj: u16) -> bool {
    obj & 0xfc07 == 0xd003
}

impl Works {
    pub(super) fn initial_fields(&mut self, world: &World) {
        for (i, &hi) in world.plane(Layer::ObjectHigh).iter().enumerate() {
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
    pub(super) fn grow_fields(&mut self, net: &mut Network) {
        if let Some(nodes) = self.works.fields.remove(&self.tick) {
            for n in nodes {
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
        if full {
            b.blocked = Some(Blocker::FullFlag);
            return;
        }
        let fish = b.kind == BuildingKind::Fishery;
        let world = net.base.world;
        let gate = net.flag(f).unwrap().position;
        let q = net.queries();
        let same_land =
            |p| world.get(Layer::Continent, p) == world.get(Layer::Continent, b.position);
        let mut work = if fish { Fish(Direction::East) } else { Harvest };
        let mut candidates: Vec<_> = nearby(world, b.position, if fish { 8 } else { 2 })
            .filter(|&p| {
                if fish {
                    let v = q.resource(p);
                    v & 0x18 == 0 && v & 7 != 0 && q.terrain(p).0 == [Ground::Water; 6]
                } else {
                    same_land(p) && ripe(q.object(p))
                }
            })
            .take(3)
            .collect();
        if candidates.is_empty() {
            if fish {
                b.blocked = Some(Blocker::Exhausted);
                b.exhausted = true;
                return;
            }
            work = Sow;
            candidates.extend(
                nearby(world, b.position, 2)
                    .filter(|&n| same_land(n) && q.site(n).can_grow)
                    .take(4),
            );
        }
        candidates.retain(|p| !self.works.claims.contains(p));
        if candidates.is_empty() {
            b.blocked = Some(Blocker::NoField);
            return;
        }
        let target = candidates[usize::from(rng.draw()) % candidates.len()];
        let Some(mut path) = super::forestry::trail(net, gate, target) else {
            b.blocked = Some(Blocker::NoPath);
            return;
        };
        let stand = if fish {
            let Some(d) = path.pop_back() else {
                b.blocked = Some(Blocker::NoPath);
                return;
            };
            work = Fish(d);
            world.neighbour(target, d.opposite())
        } else {
            target
        };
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
                Outdoor::Sow => q.site(target).can_grow,
                Outdoor::Harvest => ripe(q.object(target)),
                Outdoor::Fish(_) => q.resource(target) & 7 != 0,
            };
            if !valid {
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
        self.works.claims.remove(&target);
        let cargo = match work {
            Outdoor::Sow => {
                if net.queries().site(target).can_grow {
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
                    .stumps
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
        }
        w.duty = Duty::Workplace(f, Task::Haul);
    }
}
