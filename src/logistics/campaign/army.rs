use super::*;
use field::{path, road_path, Journey};
use territory::distance;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Battle {
    pub attacker: u8,
    pub defender: u8,
    pub origin: Node,
    pub target: Node,
    pub rank: u8,
    march: Journey,
    attack_hp: u8,
    defense_hp: u8,
    next_attack: bool,
}
impl Battle {
    /// Read-only presentation snapshot for the existing abstract encounter.
    pub fn exchange(&self) -> (u8, u8, bool) {
        (self.attack_hp, self.defense_hp, self.next_attack)
    }
    pub fn position(&self) -> Node {
        self.march.at
    }
    pub fn facing(&self) -> Direction {
        self.march.facing
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Reinforcement {
    side: u8,
    rank: u8,
    destination: Node,
    trip: Journey,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Military {
    pub battles: Vec<Battle>,
    inbound: Vec<Reinforcement>,
    ranks: BTreeMap<Node, Vec<u8>>,
    pub fallen: [u32; 7],
    shots: Vec<(u64, Node, u8)>,
}
impl Military {
    pub fn valid(&self, w: &World, count: usize) -> bool {
        let side = |s: u8| (s as usize) < count;
        self.ranks
            .iter()
            .all(|(&n, r)| w.wrap(n) == n && r.iter().all(|&v| v <= 4))
            && self.battles.iter().all(|b| {
                side(b.attacker)
                    && side(b.defender)
                    && b.attacker != b.defender
                    && b.rank <= 4
                    && b.attack_hp != 0
                    && b.attack_hp <= 7
                    && b.defense_hp <= 7
                    && b.march.valid(w)
                    && w.wrap(b.target) == b.target
            })
            && self
                .inbound
                .iter()
                .all(|r| side(r.side) && r.rank <= 4 && r.trip.valid(w))
            && self
                .shots
                .iter()
                .all(|&(_, n, s)| side(s) && w.wrap(n) == n)
    }
}
fn strongest(d: &Depot) -> Option<u8> {
    (0..5u8)
        .rev()
        .find(|&r| d.stock.workers[22 + r as usize] > 0)
}
fn strike(rng: &mut GameplayRng, a: u8, b: u8) -> bool {
    rng.draw() % 131 < 70 + 10 * u16::from(a) && rng.draw() % 161 >= 70 + 10 * u16::from(b)
}
fn available(count: usize, range: i32) -> usize {
    if !(0..=42).contains(&range) {
        return 0;
    }
    count.saturating_sub(1) * 50 * (55 - range as usize).min(42) / 42 / 100
}
fn strength(w: &World, n: Node, side: u8, cap: u8, posts: &BTreeMap<Node, (u8, u8)>) -> usize {
    let near = posts
        .iter()
        .filter(|&(&at, &(p, _))| {
            p != side && w.get(Layer::Continent, at) == w.get(Layer::Continent, n)
        })
        .map(|(&at, _)| distance(w, n, at))
        .min()
        .unwrap_or(24);
    let pct = if near < 18 {
        100
    } else if near < 24 {
        30
    } else {
        10
    };
    (usize::from(cap) * pct / 100).max(1)
}
impl Campaign {
    pub fn casualties(&self, player: usize) -> Option<u32> {
        self.military.fallen.get(player).copied()
    }
    pub fn reserves(&self, n: Node) -> usize {
        self.military.ranks.get(&n).map_or(0, Vec::len)
    }
    pub fn reinforcements(&self) -> impl Iterator<Item = (Node, u8, Direction)> + '_ {
        self.military
            .inbound
            .iter()
            .map(|r| (r.trip.at, r.rank, r.trip.facing))
    }
    pub(super) fn launch(
        &mut self,
        net: &Network,
        l: &Logistics,
        side: u8,
        target: Node,
    ) -> Result<(), &'static str> {
        let w = net.base.world;
        let &(other, radius) = self
            .domain
            .origins
            .get(&target)
            .ok_or("Select an occupied enemy post")?;
        if other == side
            || self.spec.actors[side as usize].allies & (1 << other) != 0
            || self.defeated & (1 << other) != 0
            || self.defeated & (1 << side) != 0
        {
            return Err("Allied or inactive");
        }
        if side == 0 && !self.seen(target) {
            return Err("Outside sight");
        }
        if self.military.battles.iter().any(|b| b.target == target) {
            return Err("Already under attack");
        }
        if !fields::nearby(w, target, radius as usize).any(|p| net.queries().border(p)) {
            return Err("Not on the frontier");
        }
        let army = if side == 0 {
            l
        } else {
            &self.rivals[side as usize - 1].economy
        };
        let mut sources: Vec<_> = army
            .buildings()
            .filter(|b| {
                b.kind.garrison() > 0
                    && b.staffed()
                    && w.get(Layer::Continent, b.position) == w.get(Layer::Continent, target)
            })
            .map(|b| (distance(w, b.position, target), b.position))
            .filter(|&(d, n)| available(self.reserves(n) + 1, d) > 0)
            .collect();
        sources.sort();
        for (_, origin) in sources {
            let Some(steps) = path(net, origin, target, 84, false) else {
                continue;
            };
            let ranks = self.military.ranks.get_mut(&origin).unwrap();
            ranks.sort();
            let rank = ranks.pop().unwrap();
            self.military.battles.push(Battle {
                target,
                origin,
                attacker: side,
                defender: other,
                rank,
                march: Journey::new(origin, steps),
                attack_hp: rank + 3,
                defense_hp: 0,
                next_attack: true,
            });
            self.signals += 1;
            return Ok(());
        }
        Err("No eligible sortie")
    }
    fn reinforce(&mut self, net: &Network, l: &mut Logistics) {
        for side in 0..=self.rivals.len() {
            let player = side as u8;
            if self.defeated & (1 << player) != 0 {
                continue;
            }
            let (mut top, army) = if side == 0 {
                (None, &mut *l)
            } else {
                let r = &mut self.rivals[side - 1];
                (Some(&mut r.topology), &mut r.economy)
            };
            if army.works.garrisons.is_empty() {
                continue;
            }
            let view = top.as_deref_mut().map(|t| Network {
                base: net.base,
                state: std::mem::take(t),
            });
            let roads = view.as_ref().unwrap_or(net);
            for &f in &army.works.garrisons {
                let b = &army.works.buildings[&f];
                let destination = b.position;
                if !b.staffed() || net.queries().owner(destination) != Some(player) {
                    continue;
                }
                let want = strength(
                    net.base.world,
                    destination,
                    player,
                    b.kind.garrison(),
                    &self.domain.origins,
                );
                let present = 1
                    + self.military.ranks.get(&destination).map_or(0, Vec::len)
                    + self
                        .military
                        .inbound
                        .iter()
                        .filter(|r| r.destination == destination)
                        .count();
                if present >= want {
                    continue;
                }
                let Some(src) =
                    army.nearest(roads, f, |d| d.gate.is_none() && strongest(d).is_some())
                else {
                    continue;
                };
                let Some(mut route) = road_path(roads, src, f) else {
                    continue;
                };
                route.push_front(roads.flag(src).unwrap().position);
                route.push_back(destination);
                let depot = army.store_mut(src);
                let rank = strongest(depot).unwrap();
                depot.stock.workers[22 + rank as usize] -= 1;
                self.military.inbound.push(Reinforcement {
                    side: player,
                    rank,
                    destination,
                    trip: Journey::new(depot.position, route),
                });
                break;
            }
            if let (Some(t), Some(view)) = (top, view) {
                *t = view.state
            }
        }
    }
    fn defender(&self, l: &Logistics, side: u8, at: Node) -> Option<u8> {
        let army = if side == 0 {
            l
        } else {
            &self.rivals[side as usize - 1].economy
        };
        if army.depot.position == at {
            return strongest(&army.depot);
        }
        self.military
            .ranks
            .get(&at)
            .and_then(|v| v.last().copied())
            .or_else(|| {
                army.building_at(at)
                    .filter(|b| b.kind.garrison() != 0)
                    .and_then(|b| army.resident(b))
                    .and_then(|j| (j as u8).checked_sub(22))
                    .filter(|&r| r < 5)
            })
    }
    fn casualty(&mut self, l: &mut Logistics, side: u8, at: Node, rank: u8) {
        let army = if side == 0 {
            l
        } else {
            &mut self.rivals[side as usize - 1].economy
        };
        if army.depot.position == at {
            army.depot.stock.workers[22 + rank as usize] -= 1
        } else if !self
            .military
            .ranks
            .get_mut(&at)
            .is_some_and(|r| r.pop().is_some())
        {
            if let Some(&f) = army.works.at.get(&at) {
                let b = army.works.buildings.get_mut(&f).unwrap();
                if let Some(id) = b.assigned.take() {
                    army.workers.remove(&id);
                }
                b.manned = false;
                b.home = false;
                b.training = 0;
                b.fully_trained = false;
                army.works.vacant.insert(f);
                army.works.index(f);
            }
        }
        self.military.fallen[side as usize] += 1;
    }
    fn conquer(&mut self, b: &Battle) {
        if self.spec.actors[b.defender as usize].hq == Some(b.target) {
            self.defeated |= 1 << b.defender;
        } else {
            self.domain.captured.insert(b.target, b.attacker);
        }
        self.military
            .ranks
            .entry(b.target)
            .or_default()
            .push(b.rank);
        self.signals += 1;
    }
    pub(super) fn war(
        &mut self,
        net: &mut Network,
        l: &mut Logistics,
        frame: u16,
        rng: &mut GameplayRng,
    ) {
        if frame % 32 == 28 {
            self.reinforce(net, l)
        }
        let w = net.base.world;
        let m = &mut self.military;
        m.inbound.retain_mut(|r| {
            if !r.trip.walk(w, 16) {
                return true;
            }
            if net.queries().owner(r.destination) != Some(r.side) {
                return true;
            }
            m.ranks.entry(r.destination).or_default().push(r.rank);
            false
        });
        if frame % 48 == 46 {
            for &f in l.works.at.values() {
                let b = l.works.buildings.get_mut(&f).unwrap();
                if b.kind != BuildingKind::Catapult || !b.staffed() || b.stock[2] == 0 {
                    continue;
                }
                if let Some((&at, &(owner, _))) =
                    self.domain.origins.iter().find(|&(&at, &(o, _))| {
                        o != 0
                            && distance(w, b.position, at) <= 12
                            && self.rivals[o as usize - 1]
                                .economy
                                .building_at(at)
                                .is_some_and(|s| s.kind.garrison() > 0)
                    })
                {
                    b.stock[2] -= 1;
                    l.works.production.used[2] += 1;
                    if rng.draw() % 101 <= 70 {
                        m.shots.push((l.tick + 16, at, owner))
                    } else {
                        rng.draw();
                    }
                    l.works.index(f);
                    break;
                }
            }
        }
        while self.military.shots.first().is_some_and(|s| s.0 <= l.tick) {
            let (_, n, p) = self.military.shots.remove(0);
            if net.queries().owner(n) == Some(p) {
                if let Some(rank) = self.defender(l, p, n) {
                    self.casualty(l, p, n, rank)
                }
            }
        }
        for side in 1..self.spec.players() {
            if l.tick % 40 == side as u64
                && self.defeated & (1 << side) == 0
                && self.spec.actors[side].allies & 1 == 0
            {
                let targets: Vec<_> = self
                    .domain
                    .origins
                    .iter()
                    .filter_map(|(&n, &(o, _))| (o == 0).then_some(n))
                    .collect();
                for n in targets {
                    if self.launch(net, l, side as u8, n).is_ok() {
                        break;
                    }
                }
            }
        }
        for mut b in std::mem::take(&mut self.military.battles) {
            if b.march.walk(w, 16) {
                let Some(rank) = self.defender(l, b.defender, b.target) else {
                    self.conquer(&b);
                    continue;
                };
                if b.defense_hp == 0 {
                    b.defense_hp = rank + 3;
                    b.next_attack = true
                } else if b.next_attack {
                    if strike(rng, b.rank, rank) {
                        b.defense_hp -= 1;
                        if b.defense_hp == 0 {
                            self.casualty(l, b.defender, b.target, rank);
                            if self.defender(l, b.defender, b.target).is_none() {
                                self.conquer(&b);
                                continue;
                            }
                        }
                    }
                } else if strike(rng, rank, b.rank) {
                    b.attack_hp -= 1;
                    if b.attack_hp == 0 {
                        self.military.fallen[b.attacker as usize] += 1;
                        continue;
                    }
                }
                b.next_attack = !b.next_attack;
                b.march.wait = 15;
            }
            self.military.battles.push(b);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strength_and_sorties_truncate_before_dispatch() {
        assert_eq!(available(1, 1), 0);
        assert_eq!(available(3, 13), 1);
        assert_eq!(available(3, 14), 0);
        assert_eq!(available(9, 43), 0);
        let mut a = GameplayRng::new(0);
        assert!(strike(&mut a, 0, 0));
        let mut b = GameplayRng::new(0);
        b.draw();
        b.draw();
        assert_eq!(a, b);
    }
}

#[test]
fn garrisons_contest_frontiers_and_a_sortie_must_march_before_capture() {
    super::tests::synthetic(|net, l, c| {
        let at = Node { x: 19, y: 14 };
        let target = Node { x: 27, y: 14 };
        let f = l.found_site(net, 0, at, BuildingKind::Guardhouse).unwrap();
        let post = l.works.buildings.get_mut(&f).unwrap();
        post.stage = Stage::Ready;
        post.manned = true;
        let rival = &mut c.rivals[0];
        let mut view = Network {
            base: net.base,
            state: std::mem::take(&mut rival.topology),
        };
        let f = rival
            .economy
            .found_site(&mut view, 1, target, BuildingKind::Guardhouse)
            .unwrap();
        rival.topology = view.state;
        let other = rival.economy.works.buildings.get_mut(&f).unwrap();
        other.stage = Stage::Ready;
        other.manned = true;
        c.borders(net, l);
        assert_eq!(net.queries().owner(at), Some(0));
        assert_eq!(net.queries().owner(target), Some(1));
        let midpoint = Node { x: 23, y: 14 };
        let before = net.queries().owner(midpoint);
        c.borders(net, l);
        assert_eq!(net.queries().owner(midpoint), before);
        assert!(c.command(Order::Attack(target), net, l).is_err());
        c.military.ranks.insert(at, vec![0, 4]);
        c.command(Order::Attack(target), net, l).unwrap();
        assert_eq!(c.reserves(at), 1);
        assert_eq!(c.armies()[0].rank, 4);
        assert_eq!(c.armies()[0].position(), at);
        let mut rng = GameplayRng::new(1234);
        for _ in 0..100 {
            c.war(net, l, 2, &mut rng)
        }
        assert_eq!(net.queries().owner(target), Some(1));
        for _ in 0..300 {
            c.war(net, l, 2, &mut rng)
        }
        c.borders(net, l);
        assert!(c.armies().is_empty());
        assert_eq!(net.queries().owner(target), Some(0));
        assert_eq!(c.reserves(target), 1);
    })
}

#[test]
fn marching_into_a_defended_hq_resolves_casualties_and_records_a_winner() {
    super::tests::synthetic(|net, l, c| {
        let target = c.rivals[0].economy.depot.position;
        c.rivals[0].economy.depot.stock.workers[22] = 1;
        let origin = Node { x: 19, y: 14 };
        let f = l
            .found_site(net, 0, origin, BuildingKind::Fortress)
            .unwrap();
        let b = l.works.buildings.get_mut(&f).unwrap();
        b.stage = Stage::Ready;
        b.manned = true;
        c.borders(net, l);
        c.domain.seen.insert(target);
        c.military.ranks.insert(origin, vec![4; 8]);
        let mut rng = GameplayRng::new(1234);
        for _ in 0..4 {
            c.command(Order::Attack(target), net, l).unwrap();
            assert!(c.command(Order::Attack(target), net, l).is_err());
            for _ in 0..5000 {
                c.war(net, l, 2, &mut rng);
                if c.armies().is_empty() {
                    break;
                }
            }
            if c.defeated != 0 {
                break;
            }
        }
        assert_eq!(c.casualties(1), Some(1));
        assert_eq!(c.rivals[0].economy.depot.stock.workers[22], 0);
        assert_eq!(c.defeated, 2);
        c.advance(net, l, 158, 159, &mut rng);
        assert_eq!(c.result(), ResultState::Victory);
        assert_eq!(c.unlocked(), 2);
    })
}
