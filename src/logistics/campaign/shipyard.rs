//! A ship is a map object until the shipwright completes the last work script.
//! The workplace owns one worker. Departure, travel, cargo and recovery use the
//! regular employee pass, including the southeast entrance and return through it.
use super::*;
use field::{water, Journey};
use mail::Notice;
use ships::Fleet;

const BOARD: usize = Material::Board as usize;
const HULL: u16 = 0xe400;

// Keep the M009 wire order. An old trip already paid its board at dispatch.
// With no legacy trip, the last bit remembers a switch back to boat mode.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Yard {
    shore: Node,
    legacy_boards: u8,
    legacy_trip: Option<Journey>,
    boats: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::logistics) enum YardEvent {
    Start(FlagId),
    Launch { yard: Node, at: Node },
}

fn hull(boards: u8) -> u16 {
    debug_assert!((1..=12).contains(&boards));
    let work = u16::from(boards - 1);
    HULL | (work / 4) | ((work % 4) << 4)
}

pub(crate) fn hull_boards(object: u16) -> Option<u8> {
    let stage = object & 3;
    (object & !0x33 == HULL && stage < 3).then_some((1 + stage * 4 + ((object >> 4) & 3)) as u8)
}

fn launch_water(net: &Network, shore: Node) -> Option<Node> {
    let w = net.base.world;
    // NewShip visits NW first, then the five remaining neighbors clockwise.
    let mut at = w.neighbour(shore, Direction::NorthWest);
    for d in Direction::ALL {
        if water(net, at) {
            return Some(at);
        }
        at = w.neighbour(at, d);
    }
    None
}

fn available(net: &Network, shore: Node) -> bool {
    let q = net.queries();
    q.flag(shore).is_none() && q.can_pass(shore) && launch_water(net, shore).is_some()
}

impl Campaign {
    pub fn ship_selection(&self) -> bool {
        !self.world_mode() && !self.is_free()
    }

    pub fn building_ships(&self, n: Node) -> bool {
        self.maritime.yards.get(&n).is_some_and(|y| !y.boats)
    }

    pub(super) fn advance_yards(
        &mut self,
        net: &mut Network,
        l: &mut Logistics,
        rng: &mut GameplayRng,
    ) {
        for event in std::mem::take(&mut l.yard_events) {
            match event {
                YardEvent::Start(f) => self.maritime.start_board(net, l, f, rng),
                YardEvent::Launch { yard, at } => {
                    if let Some(y) = self.maritime.yards.get_mut(&yard) {
                        y.shore = yard;
                    }
                    self.maritime.launch(at);
                    l.mailbox.located(l.tick, Notice::ShipBuilt, at);
                    self.signals += 1;
                }
            }
        }
    }
}

impl Fleet {
    pub(super) fn toggle_yard(&mut self, l: &mut Logistics, n: Node) -> Result<(), &'static str> {
        if !l
            .building_at(n)
            .is_some_and(|b| b.kind == BuildingKind::Shipyard && b.stage == Stage::Ready)
        {
            return Err("Select a completed shipyard");
        }
        let y = self.yards.entry(n).or_insert(Yard {
            // The building itself is never a legal shore.
            shore: n,
            legacy_boards: 0,
            legacy_trip: None,
            boats: true,
        });
        y.boats = !y.boats;
        if y.boats {
            l.shipyards.remove(&n);
        } else {
            l.shipyards.insert(n);
        }
        Ok(())
    }

    fn find_shore(
        &self,
        net: &Network,
        l: &Logistics,
        yard: Node,
        gate: Node,
        rng: &mut GameplayRng,
    ) -> Option<Node> {
        let w = net.base.world;
        #[cfg(test)]
        let _role = crate::profile::role(Job::Shipwright);
        let continent = w.get(Layer::Continent, yard);
        let candidates: Vec<_> = fields::nearby(w, yard, 8)
            .filter(|&p| {
                w.get(Layer::Continent, p) == continent
                    && available(net, p)
                    && !l.works.claims.contains(&p)
                    && !self.yards.values().any(|other| other.shore == p)
                    && forestry::trail(net, gate, p).is_some()
            })
            .take(5)
            .collect();
        if candidates.is_empty() {
            return None;
        }
        Some(candidates[usize::from(rng.draw()) % candidates.len()])
    }

    fn start_board(&mut self, net: &Network, l: &mut Logistics, f: FlagId, rng: &mut GameplayRng) {
        let Some(b) = l.building(f) else { return };
        let Some(id) = b.assigned.filter(|_| b.home && b.staffed()) else {
            return;
        };
        let n = b.position;
        let shore = self.yards[&n].shore;
        let gate = net.flag(f).unwrap().position;
        let started = hull_boards(net.queries().object(shore)).is_some();
        #[cfg(test)]
        let _role = crate::profile::role(Job::Shipwright);
        let route = if started || available(net, shore) {
            forestry::trail(net, gate, shore)
        } else {
            None
        };
        let Some(path) = route else {
            if started {
                // A temporary obstruction must not abandon the paid hull.
                l.works.buildings.get_mut(&f).unwrap().blocked = Some(Blocker::NoPath);
            } else if let Some(p) = self.find_shore(net, l, n, gate, rng) {
                self.yards.get_mut(&n).unwrap().shore = p;
            } else {
                self.yards.remove(&n);
                l.shipyards.remove(&n);
                l.mailbox.post(
                    l.tick,
                    Notice::NoShore,
                    Some(n),
                    Some(BuildingKind::Shipyard as u8),
                    0,
                );
            }
            return;
        };
        let b = l.works.buildings.get_mut(&f).unwrap();
        if b.stock[BOARD] == 0 {
            b.blocked = Some(Blocker::Missing(Material::Board));
            return;
        }
        if !l.works.claims.insert(shore) {
            return;
        }
        b.stock[BOARD] -= 1;
        b.started = Some(l.tick);
        b.work_since = None;
        b.step = 0;
        b.blocked = None;
        b.home = false;
        b.shipwright_work();
        l.works.index(f);
        let mut w = l.workers.remove(&id).unwrap();
        l.make_cargo(&mut w, Material::Board, None, f);
        w.path = path;
        w.duty = Duty::Workplace(
            f,
            Task::Shipwright {
                target: shore,
                pose: None,
            },
        );
        l.walk(net, &mut w, Direction::SouthEast, true);
        l.workers.insert(id, w);
    }

    pub(super) fn valid_yards(&self, w: &World, l: &Logistics) -> bool {
        let mut shores = BTreeSet::new();
        self.yards.iter().all(|(&n, y)| {
            n == w.wrap(n)
                && y.shore == w.wrap(y.shore)
                && (y.shore == n || shores.insert(y.shore))
                && y.legacy_boards < 13
                && y.legacy_trip
                    .as_ref()
                    .is_none_or(|t| t.wait < 16 && t.valid(w))
                && l.building_at(n)
                    .is_some_and(|b| b.kind == BuildingKind::Shipyard && b.stage == Stage::Ready)
        }) && l.workers.values().all(|w| {
            let Duty::Workplace(f, Task::Shipwright { target, .. }) = w.duty else {
                return true;
            };
            l.building(f)
                .and_then(|b| self.yards.get(&b.position))
                .is_some_and(|y| y.shore == target && y.legacy_trip.is_none())
        })
    }

    pub(super) fn bind_yards(
        &mut self,
        net: &mut Network,
        l: &mut Logistics,
    ) -> Result<(), &'static str> {
        l.shipyards.clear();
        for (&yard, y) in &mut self.yards {
            if y.legacy_boards > 0 {
                // The old hull was a visual overlay. Do not overwrite a later
                // building, flag or fire while migrating it into the map.
                if !net.queries().can_pass(y.shore) || net.queries().flag(y.shore).is_some() {
                    return Err("occupied legacy hull");
                }
                net.set_object(y.shore, hull(std::mem::take(&mut y.legacy_boards)));
            }
            if let Some(trip) = y.legacy_trip.take() {
                let f = l.building_at(yard).unwrap().flag;
                let b = l.works.buildings.get_mut(&f).unwrap();
                let id = b.assigned.ok_or("missing legacy shipwright")?;
                let mut w = l.workers.remove(&id).ok_or("missing legacy shipwright")?;
                if w.job != Job::Shipwright || w.cargo.is_some() || !b.home {
                    return Err("invalid legacy shipwright");
                }
                b.started = Some(l.tick);
                b.work_since = None;
                b.home = false;
                w.node = trip.at;
                w.facing = trip.facing;
                w.motion = (trip.wait != 0).then(|| Motion {
                    from: net.base.world.neighbour(trip.at, trip.facing.opposite()),
                    direction: trip.facing,
                    remaining: trip.wait * 16,
                    speed: 16,
                });
                w.duty = if std::mem::take(&mut y.boats) {
                    Duty::Workplace(f, Task::Haul)
                } else {
                    // Undo the old debit to account for the carried board until
                    // arrival. Never take another board from building stock.
                    let used = &mut l.works.production.used[BOARD];
                    *used = used.checked_sub(1).ok_or("unpaid legacy board")?;
                    l.make_cargo(&mut w, Material::Board, None, f);
                    l.works.claims.insert(y.shore);
                    Duty::Workplace(
                        f,
                        Task::Shipwright {
                            target: y.shore,
                            pose: None,
                        },
                    )
                };
                l.workers.insert(id, w);
            }
            if !y.boats {
                l.shipyards.insert(yard);
            }
        }
        Ok(())
    }
}

impl Logistics {
    pub(in crate::logistics) fn shipwright(
        &mut self,
        net: &mut Network,
        w: &mut Worker,
        f: FlagId,
        target: Node,
        pose: Option<usize>,
    ) {
        if !self.offroad(net, w, target) {
            return;
        }
        let count = hull_boards(net.queries().object(target)).unwrap_or(0);
        // Old saves could place the paid hull two nodes away. Only an
        // existing hull gets that wider launch search.
        let launch = launch_water(net, target).or_else(|| {
            (count > 0)
                .then(|| fields::nearby(net.base.world, target, 2).find(|&at| water(net, at)))
                .flatten()
        });
        if let Some(at) = launch.filter(|_| count > 0 || available(net, target)) {
            if pose.is_none() {
                let id = w.cargo.take().expect("assigned board");
                self.wares.remove(&id);
                self.works.production.used[BOARD] += 1;
            }
            let step = pose.map_or(0, |i| i + 1);
            if step < self.works.scripts.shipwright.len() {
                w.duty = Duty::Workplace(
                    f,
                    Task::Shipwright {
                        target,
                        pose: Some(step),
                    },
                );
                return;
            }
            if count == 12 {
                net.set_object(target, 0);
                self.yard_events.push(YardEvent::Launch {
                    yard: self.works.buildings[&f].position,
                    at,
                });
            } else {
                net.set_object(target, hull(count + 1));
            }
        }
        self.works.claims.remove(&target);
        w.duty = Duty::Workplace(f, Task::Haul);
    }
}

#[cfg(test)]
mod tests;
