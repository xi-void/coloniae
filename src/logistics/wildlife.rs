//! A single population belongs to the world, not to each rival's road network.
//! The species index in Works is retained for local searches and old saves.
use super::*;
use crate::sim::GameplayRng;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Animal {
    pub kind: u8,
    pub node: Node,
    pub facing: Direction,
    pub motion: Option<Motion>,
    pub rest: u8,
    pub frame: u8,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Wildlife {
    next: u64,
    actors: BTreeMap<u64, Animal>,
    hunted: BTreeMap<Node, u64>,
}

impl Wildlife {
    pub(super) fn initial(owner: u8, groups: &BTreeMap<Node, Vec<u8>>) -> Self {
        let mut herd = Self::default();
        if owner == 0 {
            for (&n, kinds) in groups {
                for &kind in kinds {
                    herd.add(n, kind);
                }
            }
        }
        herd
    }

    pub(super) fn add(&mut self, node: Node, kind: u8) {
        self.actors.insert(
            self.next,
            Animal {
                kind,
                node,
                facing: Direction::East,
                motion: None,
                rest: 0,
                frame: 0,
            },
        );
        self.next += 1;
    }

    pub(super) fn reserve(&mut self, n: Node, scripts: &crate::assets::Scripts) {
        if let Some((&id, _)) = self
            .actors
            .iter()
            .find(|(_, a)| a.node == n && scripts.huntable(a.kind))
        {
            self.hunted.insert(n, id);
        }
    }

    pub(super) fn release(&mut self, n: Node) {
        self.hunted.remove(&n);
    }

    pub(super) fn harvest(&mut self, n: Node) -> Option<u8> {
        let id = self.hunted.remove(&n)?;
        Some(self.actors.remove(&id)?.kind)
    }
}

impl Logistics {
    /// GAMEFILE::LoadMap rolls a rabbit coat once, in WLD record order.
    /// Keep the raw map and explicit RTX species intact for save deltas.
    pub(crate) fn roll_map_rabbits(
        &mut self,
        world: &World,
        records: usize,
        rng: &mut GameplayRng,
    ) {
        if !world.animals[..records].iter().any(|&(_, kind)| kind == 1) {
            return;
        }
        let mut offsets = BTreeMap::<Node, usize>::new();
        for (at, kind) in world.animal_starts(false).take(records) {
            let index = offsets.entry(at).or_default();
            if kind == 1 && rng.draw() & 1 == 0 {
                self.works.animals.get_mut(&at).unwrap()[*index] = 2;
            }
            *index += 1;
        }
        self.wildlife = Wildlife::initial(0, &self.works.animals);
    }

    pub fn wildlife(&self) -> impl Iterator<Item = (u64, &Animal)> {
        self.wildlife.actors.iter().map(|(&id, a)| (id, a))
    }

    pub(crate) fn carcass(&self, n: Node, id: u64) -> bool {
        self.works.carcasses.contains(&n) && self.wildlife.hunted.get(&n) == Some(&id)
    }

    pub(super) fn restore_wildlife(
        &mut self,
        world: &World,
        legacy_animals: bool,
    ) -> Result<(), &'static str> {
        if self.depot.owner != 0 {
            return if self.wildlife == Wildlife::default() {
                Ok(())
            } else {
                Err("duplicate world wildlife")
            };
        }
        let targets: BTreeSet<_> = self
            .workers
            .values()
            .filter_map(|w| match w.duty {
                Duty::Workplace(
                    _,
                    Task::Outside {
                        target,
                        work: Outdoor::Shoot(_) | Outdoor::Dress,
                        ..
                    },
                ) => Some(target),
                _ => None,
            })
            .collect();
        if self.wildlife == Wildlife::default() {
            // v1-v5 stored species by node, without identity or motion.
            self.wildlife = Wildlife::initial(0, &self.works.animals);
            for &n in &targets {
                self.wildlife.reserve(n, &self.works.scripts);
            }
        }
        let herd = &self.wildlife;
        if herd.next > i64::MAX as u64
            || !herd.hunted.keys().copied().eq(targets)
            || herd.hunted.iter().any(|(n, id)| {
                herd.actors
                    .get(id)
                    .is_none_or(|a| a.node != *n || !self.works.scripts.huntable(a.kind))
            })
        {
            return Err("invalid wildlife claim");
        }
        let mut population = self.works.animals.clone();
        for (&id, a) in &herd.actors {
            if id >= herd.next
                || world.wrap(a.node) != a.node
                || a.rest > 100
                || a.motion.is_some_and(|m| {
                    a.rest != 0
                        || m.speed == 0
                        || m.speed > 31
                        || m.remaining == 0
                        || m.direction != a.facing
                        || m.from != world.neighbour(a.node, a.facing.opposite())
                        || (256 - u16::from(m.remaining)) % u16::from(m.speed) != 0
                })
            {
                return Err("invalid wildlife motion");
            }
            if !remove(&mut population, a.node, a.kind) {
                return Err("unexpected animal");
            }
        }
        if !population.is_empty() {
            return Err("missing animal");
        }
        // Bears cannot be hunted or repopulated. Bind an old delta against
        // its original population first, then append the omitted orders once.
        // On WLD maps preserve the saved huntable population and RNG instead
        // of rolling fresh coats or injecting new prey into an ongoing game.
        let starts = world.animals.iter().filter(|&&(_, kind)| kind == 0);
        let limit = starts.clone().count();
        let bears = herd.actors.values().filter(|a| a.kind == 0).count();
        if bears > limit
            || (legacy_animals && (bears != 0 || herd.next + limit as u64 > i64::MAX as u64))
        {
            return Err("invalid polar bear population");
        }
        if legacy_animals {
            for &(n, kind) in starts {
                self.wildlife.add(n, kind);
                self.works.animals.entry(n).or_default().push(kind);
            }
        }
        Ok(())
    }

    pub(super) fn roam(&mut self, net: &Network, rng: &mut GameplayRng) {
        if self.wildlife.actors.is_empty() {
            return;
        }
        let world = net.base.world;
        let q = net.queries();
        let held = &self.wildlife.hunted;
        let groups = &mut self.works.animals;
        let mut occupied = None;
        self.wildlife.actors.retain(|id, a| {
            if let Some(m) = &mut a.motion {
                m.remaining = m.remaining.saturating_sub(m.speed);
                a.frame = a.frame.wrapping_add(1);
                if m.remaining == 0 {
                    a.motion = None;
                }
                return true;
            }
            let at = a.node;
            if held.get(&at) == Some(id) {
                return true;
            }
            if a.rest != 0 {
                a.rest -= 1;
                if a.rest != 0 {
                    return true;
                }
            }
            if rng.draw() & 7 == 7 {
                a.rest = (10 + rng.draw() % 91) as u8;
                a.frame = 0;
                return true;
            }
            let figures = occupied.get_or_insert_with(|| {
                self.workers
                    .values()
                    .map(|w| w.node)
                    .collect::<BTreeSet<_>>()
            });
            let (bias, slow) = self.works.scripts.animal_gait[a.kind as usize];
            let terrain = q.terrain(at);
            // Walk around the hex from NE. Weight choices without Gold's
            // fixed 20-lot buffer, which overflows near mature trees.
            let mut lots = [0u8; 6];
            let mut fallback = [0u8; 6];
            for i in 0..6 {
                let d = Direction::ALL[(i + 5) % 6];
                let to = world.neighbour(at, d);
                // RunAnimal tests the destination's six incident triangles
                // before flags, obstacles, edge tests or meadow preferences.
                if a.kind == 0 {
                    if !q.terrain(to).0.contains(&crate::world::Ground::Snow) {
                        continue;
                    }
                } else if net.flag_at(to).is_some() {
                    continue;
                } else if a.kind == 6 {
                    if !terrain.edge(d).swim {
                        continue;
                    }
                } else {
                    if !terrain.edge(d).walk || !q.can_pass(to) {
                        continue;
                    }
                    if !q.terrain(to).meadow()
                        || net.road_byte(to) != 0
                        || groups.contains_key(&to)
                        || figures.contains(&to)
                    {
                        fallback[i] = 1;
                        continue;
                    }
                }
                let turn = (d as usize + 6 - a.facing as usize) % 6;
                lots[i] = if matches!(turn, 1 | 5) { 7 } else { 1 };
                if q.object(to) & 0xfc38 == 0xc430 {
                    lots[i] += bias;
                }
            }
            if lots == [0; 6] {
                lots = fallback;
            }
            let total = lots.iter().sum::<u8>();
            let removed = remove(groups, at, a.kind);
            debug_assert!(removed);
            if total == 0 {
                return false;
            }
            let mut ticket = (rng.draw() % u16::from(total)) as u8;
            let index = lots
                .iter()
                .position(|&n| {
                    if ticket < n {
                        true
                    } else {
                        ticket -= n;
                        false
                    }
                })
                .unwrap();
            let d = Direction::ALL[(index + 5) % 6];
            a.node = world.neighbour(at, d);
            a.facing = d;
            groups.entry(a.node).or_default().push(a.kind);
            let delta = i16::from(q.elevation(a.node)) - i16::from(q.elevation(at));
            let speed = slope_speed(&self.speeds, &mut self.phase, delta) / slow;
            a.motion = Some(Motion {
                from: at,
                direction: d,
                speed,
                remaining: 0u8.wrapping_sub(speed),
            });
            true
        });
    }
}

fn remove(groups: &mut BTreeMap<Node, Vec<u8>>, at: Node, kind: u8) -> bool {
    let Some(group) = groups.get_mut(&at) else {
        return false;
    };
    let Some(i) = group.iter().position(|&v| v == kind) else {
        return false;
    };
    group.remove(i);
    if group.is_empty() {
        groups.remove(&at);
    }
    true
}
