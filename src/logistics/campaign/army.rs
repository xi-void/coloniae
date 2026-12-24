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
    pub(super) posts: Posts,
    pub fallen: [u32; 7],
    shots: Vec<(u64, Node, u8)>,
}
/// One alarm per incoming column. A declined sortie never suppresses
/// mandatory defense when the column reaches the door.
#[derive(Clone, Debug, Serialize, Deserialize, Default, PartialEq, Eq)]
pub(crate) struct Alarms(BTreeMap<Node, Option<(u8, Journey)>>);
impl Alarms {
    pub(super) fn valid(&self, w: &World, battles: &[Battle]) -> bool {
        self.0.iter().all(|(target, defense)| {
            battles.iter().any(|b| {
                b.defender == 0
                    && b.target == *target
                    && defense.as_ref().is_none_or(|(rank, trip)| {
                        *rank < 5
                            && trip.valid(w)
                            && trip.route.back().copied().unwrap_or(trip.at) == b.position()
                    })
            })
        })
    }
}
/// Keep the two consecutive v2 fields in wire order. A standalone
/// settlement has the same troop journeys without opponents or battles.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct Posts {
    inbound: Vec<Reinforcement>,
    pub(in crate::logistics) ranks: BTreeMap<Node, Vec<u8>>,
}
impl Posts {
    pub(crate) fn valid_local(&self, w: &World, l: &Logistics) -> bool {
        let cap = |at| {
            l.building_at(at)
                .filter(|b| b.staffed())
                .map_or(0, |b| b.kind.garrison() as usize)
        };
        self.ranks
            .iter()
            .all(|(&at, v)| cap(at) > v.len() && v.iter().all(|&rank| rank < 5))
            && self
                .inbound
                .iter()
                .all(|r| r.side == 0 && cap(r.destination) > 0 && r.rank < 5 && r.trip.valid(w))
    }
    pub(crate) fn arrivals(&self) -> impl Iterator<Item = (Node, u8, Direction)> + '_ {
        self.inbound
            .iter()
            .map(|r| (r.trip.at, r.rank, r.trip.facing))
    }
    fn march(&mut self, net: &Network, l: &mut Logistics) {
        let w = net.base.world;
        self.inbound.retain_mut(|r| {
            if r.side == 0
                && (net.queries().owner(r.destination) != Some(0)
                    || (r.trip.wait == 0 && !r.trip.road_intact(net)))
            {
                l.recover_field(net, r.trip.at, Job::RANKS[r.rank as usize], r.trip.facing);
                return false;
            }
            if !r.trip.walk(w, 16) {
                return true;
            }
            if net.queries().owner(r.destination) != Some(r.side) {
                return true;
            }
            self.ranks.entry(r.destination).or_default().push(r.rank);
            false
        });
    }
    fn adjust(
        &mut self,
        roads: &Network,
        army: &mut Logistics,
        origins: &BTreeMap<Node, (u8, u8)>,
    ) {
        let player = army.depot.owner;
        for f in army.works.garrisons.clone() {
            let b = &army.works.buildings[&f];
            let destination = b.position;
            if !b.staffed() || roads.queries().owner(destination) != Some(player) {
                continue;
            }
            let want = usize::from(
                army.occupation(f, threat(roads.base.world, destination, player, origins)),
            );
            if let Some(ranks) = self.ranks.get_mut(&destination) {
                if !ranks.is_empty() && ranks.len() >= want {
                    ranks.sort_unstable();
                    let rank = if army.management().military(1) >= 50 {
                        ranks.remove(0)
                    } else {
                        ranks.pop().unwrap()
                    };
                    let job = Job::RANKS[rank as usize];
                    army.recover_field(roads, destination, job, Direction::SouthEast);
                    break;
                }
            }
            let present = 1
                + self.ranks.get(&destination).map_or(0, Vec::len)
                + self
                    .inbound
                    .iter()
                    .filter(|r| r.destination == destination)
                    .count();
            if present >= want {
                continue;
            }
            let Ok(src) = army.hiring(roads, f, Job::RANKS[0]) else {
                continue;
            };
            let Some(mut route) = road_path(roads, src, f) else {
                continue;
            };
            route.push_front(roads.flag(src).unwrap().position);
            route.push_back(destination);
            let rank = army.pick_soldier(army.store(src)).unwrap() as u8 - 22;
            let depot = army.store_mut(src);
            depot.stock.workers[22 + rank as usize] -= 1;
            self.inbound.push(Reinforcement {
                side: player,
                rank,
                destination,
                trip: Journey::new(depot.position, route),
            });
            break;
        }
    }
    pub(crate) fn withdraw_post(&mut self, net: &Network, l: &mut Logistics, at: Node) {
        for rank in self.ranks.remove(&at).unwrap_or_default() {
            l.recover_field(net, at, Job::RANKS[rank as usize], Direction::SouthEast);
        }
        self.inbound.retain(|r| {
            if r.destination != at {
                return true;
            }
            l.recover_field(net, r.trip.at, Job::RANKS[r.rank as usize], r.trip.facing);
            false
        });
    }
}
impl Logistics {
    pub(crate) fn advance_posts(&mut self, net: &Network, frame: u16) {
        if self.contest
            || (self.local_posts.inbound.is_empty()
                && (self.works.garrisons.is_empty() || frame % 32 != 28))
        {
            return;
        }
        let mut posts = std::mem::take(&mut self.local_posts);
        if frame % 32 == 28 {
            posts.adjust(net, self, &BTreeMap::new());
        }
        posts.march(net, self);
        self.local_posts = posts;
    }
    pub(crate) fn local_ranks(&self, at: Node) -> &[u8] {
        self.local_posts.ranks.get(&at).map_or(&[], Vec::as_slice)
    }
}
impl Military {
    pub fn valid(&self, w: &World, count: usize) -> bool {
        let side = |s: u8| (s as usize) < count;
        self.posts
            .ranks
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
                .posts
                .inbound
                .iter()
                .all(|r| side(r.side) && r.rank <= 4 && r.trip.valid(w))
            && self
                .shots
                .iter()
                .all(|&(_, n, s)| side(s) && w.wrap(n) == n)
    }
}
fn strike(rng: &mut GameplayRng, a: u8, b: u8) -> bool {
    rng.draw() % 131 < 70 + 10 * u16::from(a) && rng.draw() % 161 >= 70 + 10 * u16::from(b)
}
fn available(count: usize, range: i32, percent: u8) -> usize {
    if !(0..=42).contains(&range) {
        return 0;
    }
    count.saturating_sub(1) * usize::from(percent) * (55 - range as usize).min(42) / 42 / 100
}
fn threat(w: &World, n: Node, side: u8, posts: &BTreeMap<Node, (u8, u8)>) -> u8 {
    let near = posts
        .iter()
        .filter(|&(&at, &(p, _))| {
            p != side && w.get(Layer::Continent, at) == w.get(Layer::Continent, n)
        })
        .map(|(&at, _)| distance(w, n, at))
        .min()
        .unwrap_or(24);
    if near < 18 {
        2
    } else if near < 24 {
        1
    } else {
        0
    }
}
type March = (Node, usize, VecDeque<Node>);
impl Campaign {
    pub fn casualties(&self, player: usize) -> Option<u32> {
        self.military.fallen.get(player).copied()
    }
    pub fn reserves(&self, n: Node) -> usize {
        self.military.posts.ranks.get(&n).map_or(0, Vec::len)
    }
    pub fn reinforcements(&self) -> impl Iterator<Item = (Node, u8, Direction)> + '_ {
        self.military
            .posts
            .inbound
            .iter()
            .map(|r| (r.trip.at, r.rank, r.trip.facing))
            .chain(
                self.alarms
                    .0
                    .values()
                    .flatten()
                    .map(|(r, t)| (t.at, *r, t.facing)),
            )
    }
    pub fn ranks(&self, n: Node) -> &[u8] {
        self.military.posts.ranks.get(&n).map_or(&[], Vec::as_slice)
    }
    pub fn attackers(&self, net: &Network, l: &Logistics, target: Node) -> u8 {
        if !self.visible(target) {
            return 0;
        }
        self.marches(net, l, 0, target).map_or(0, |(_, routes)| {
            routes.iter().map(|r| r.1).sum::<usize>().min(255) as u8
        })
    }
    pub fn enemy_post(&self, n: Node) -> bool {
        self.visible(n)
            && self.domain.origins.get(&n).is_some_and(|&(side, _)| {
                side != 0 && self.spec.actors[0].allies & (1 << side) == 0
            })
    }
    pub(super) fn launch(
        &mut self,
        net: &Network,
        l: &Logistics,
        side: u8,
        target: Node,
    ) -> Result<(), &'static str> {
        self.send(net, l, side, target, 1, true)
    }
    pub(super) fn sortie(
        &mut self,
        net: &Network,
        l: &Logistics,
        target: Node,
        count: u8,
        strong: bool,
    ) -> Result<(), &'static str> {
        if !self.visible(target) {
            return Err("Außer Sichtweite");
        }
        self.send(net, l, 0, target, count, strong)
    }
    fn marches(
        &self,
        net: &Network,
        l: &Logistics,
        side: u8,
        target: Node,
    ) -> Result<(u8, Vec<March>), &'static str> {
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
            .filter(|&(_, n)| net.queries().owner(n) == Some(side))
            .collect();
        sources.sort();
        let routes = sources
            .into_iter()
            .filter_map(|(d, n)| {
                let count = available(self.reserves(n) + 1, d, army.management().military(3));
                if count == 0 {
                    return None;
                }
                Some((n, count, path(net, n, target, 84, false)?))
            })
            .collect();
        Ok((other, routes))
    }
    fn send(
        &mut self,
        net: &Network,
        l: &Logistics,
        side: u8,
        target: Node,
        mut count: u8,
        strong: bool,
    ) -> Result<(), &'static str> {
        let (other, routes) = self.marches(net, l, side, target)?;
        if count == 0 || routes.iter().map(|r| r.1).sum::<usize>() < usize::from(count) {
            return Err("No eligible sortie");
        }
        for (origin, limit, steps) in routes {
            let ranks = self.military.posts.ranks.get_mut(&origin).unwrap();
            ranks.sort_unstable();
            for _ in 0..limit.min(usize::from(count)) {
                let rank = if strong {
                    ranks.pop().unwrap()
                } else {
                    ranks.remove(0)
                };
                self.military.battles.push(Battle {
                    target,
                    origin,
                    attacker: side,
                    defender: other,
                    rank,
                    march: Journey::new(origin, steps.clone()),
                    attack_hp: rank + 3,
                    defense_hp: 0,
                    next_attack: true,
                });
                count -= 1;
            }
            if count == 0 {
                break;
            }
        }
        self.signals += 1;
        Ok(())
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
            self.military
                .posts
                .adjust(roads, army, &self.domain.origins);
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
            return army.hq_defender();
        }
        self.military
            .posts
            .ranks
            .get(&at)
            .and_then(|v| {
                if army.management().military(1) >= 50 {
                    v.iter().max()
                } else {
                    v.iter().min()
                }
            })
            .copied()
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
            army.hq_casualty(rank)
        } else if !self.military.posts.ranks.get_mut(&at).is_some_and(|r| {
            if let Some(i) = r.iter().position(|&n| n == rank) {
                r.remove(i);
                true
            } else {
                false
            }
        }) {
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
            .posts
            .ranks
            .entry(b.target)
            .or_default()
            .push(b.rank);
        self.signals += 1;
    }
    fn respond(
        &mut self,
        net: &Network,
        l: &mut Logistics,
        b: &Battle,
        rng: &mut GameplayRng,
    ) -> Option<(u8, Journey)> {
        let w = net.base.world;
        // The target gets first refusal, followed by occupied nearby posts.
        let mut sources: Vec<_> = self
            .domain
            .origins
            .iter()
            .filter_map(|(&n, &(side, _))| {
                let d = distance(w, n, b.target);
                (side == 0 && (d == 0 || (2..12).contains(&d))).then_some((d, n))
            })
            .collect();
        sources.sort_unstable();
        let pct = l.management().military(2);
        for (_, n) in sources {
            let at_hq = n == l.depot.position;
            if !at_hq && self.reserves(n) == 0 {
                continue;
            }
            if rng.draw() % 101 > u16::from(pct) || pct == 0 {
                continue;
            }
            let Some(route) = path(net, n, b.position(), 42, false) else {
                continue;
            };
            let rank = if at_hq {
                let Some(job) = l.pick_soldier(l.depot()) else {
                    continue;
                };
                l.depot.stock.workers[job as usize] -= 1;
                job as u8 - 22
            } else {
                let ranks = self.military.posts.ranks.get_mut(&n).unwrap();
                ranks.sort_unstable();
                if l.management().military(1) >= 50 {
                    ranks.pop().unwrap()
                } else {
                    ranks.remove(0)
                }
            };
            return Some((rank, Journey::new(n, route)));
        }
        None
    }

    /// Keep the rendezvous on a real tile and resolve one exchange per beat.
    fn interception(
        &mut self,
        net: &Network,
        l: &mut Logistics,
        b: &mut Battle,
        rng: &mut GameplayRng,
    ) -> bool {
        let w = net.base.world;
        if b.defender != 0
            || distance(w, b.position(), w.neighbour(b.target, Direction::SouthEast)) >= 10
        {
            return false;
        }
        if !self.alarms.0.contains_key(&b.target) {
            let d = self.respond(net, l, b, rng);
            self.alarms.0.insert(b.target, d);
        }
        let Some(Some((rank, trip))) = self.alarms.0.get_mut(&b.target) else {
            return false;
        };
        if !trip.walk(w, 16) {
            return true;
        }
        if b.defense_hp == 0 {
            b.defense_hp = *rank + 3;
            b.next_attack = true;
        } else if b.next_attack {
            if strike(rng, b.rank, *rank) {
                b.defense_hp -= 1;
                if b.defense_hp == 0 {
                    self.military.fallen[0] += 1;
                    self.alarms.0.insert(b.target, None);
                    return true;
                }
            }
        } else if strike(rng, *rank, b.rank) {
            b.attack_hp -= 1;
            if b.attack_hp == 0 {
                self.military.fallen[b.attacker as usize] += 1;
                l.recover_field(net, trip.at, Job::RANKS[*rank as usize], trip.facing);
                self.alarms.0.remove(&b.target);
                return true;
            }
        }
        b.next_attack = !b.next_attack;
        trip.wait = 15;
        true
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
        self.military.posts.march(net, l);
        let m = &mut self.military;
        if frame % 48 == 46 {
            for &f in l.works.at.values() {
                if !l.management().producing(f) {
                    continue;
                }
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
        // Each post has one melee. Other attackers march and wait their turn.
        let mut engaged = BTreeSet::new();
        for mut b in std::mem::take(&mut self.military.battles) {
            let first = engaged.insert(b.target);
            if first && self.interception(net, l, &mut b, rng) {
                if b.attack_hp > 0 {
                    self.military.battles.push(b)
                }
                continue;
            }
            if b.march.walk(w, 16) {
                if self.domain.captured.get(&b.target) == Some(&b.attacker)
                    || self.defeated & (1 << b.defender) != 0
                {
                    self.military
                        .posts
                        .ranks
                        .entry(b.target)
                        .or_default()
                        .push(b.rank);
                    continue;
                }
                if !first {
                    self.military.battles.push(b);
                    continue;
                }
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
        self.alarms.0.retain(|n, _| {
            self.military
                .battles
                .iter()
                .any(|b| b.target == *n && b.defender == 0)
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strength_and_sorties_truncate_before_dispatch() {
        assert_eq!(available(1, 1, 50), 0);
        assert_eq!(available(3, 13, 50), 1);
        assert_eq!(available(3, 14, 50), 0);
        assert_eq!(available(9, 43, 50), 0);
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
        c.military.posts.ranks.insert(at, vec![0, 4]);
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
        c.military.posts.ranks.insert(origin, vec![4; 8]);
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

#[test]
fn quantity_rank_selection_and_post_withdrawal_are_conservative() {
    super::tests::synthetic(|net, l, c| {
        let at = Node { x: 19, y: 14 };
        let target = Node { x: 27, y: 14 };
        let f = l.found_site(net, 0, at, BuildingKind::Fortress).unwrap();
        let post = l.works.buildings.get_mut(&f).unwrap();
        post.stage = Stage::Ready;
        post.manned = true;
        let rival = &mut c.rivals[0];
        let mut view = Network {
            base: net.base,
            state: std::mem::take(&mut rival.topology),
        };
        let other = rival
            .economy
            .found_site(&mut view, 1, target, BuildingKind::Guardhouse)
            .unwrap();
        rival.topology = view.state;
        let b = rival.economy.works.buildings.get_mut(&other).unwrap();
        b.stage = Stage::Ready;
        b.manned = true;
        c.borders(net, l);
        c.military.posts.ranks.insert(at, vec![4, 1, 2, 0]);
        assert_eq!(c.attackers(net, l, target), 2);
        let before = c.clone();
        assert!(c.command(Order::Sortie(target, 3, true), net, l).is_err());
        assert_eq!(&before, c);
        c.command(Order::Sortie(target, 2, false), net, l).unwrap();
        assert_eq!(
            c.armies().iter().map(|b| b.rank).collect::<Vec<_>>(),
            [0, 1]
        );
        assert_eq!(c.ranks(at), [2, 4]);
        assert_eq!(c.attackers(net, l, target), 0);
        assert!(l.demolish(net, 0, at));
        c.removed(net, l, at, f);
        assert!(c.ranks(at).is_empty());
        assert_eq!(
            l.workers()
                .filter(|w| w.node == at && matches!(w.job, Job::Sergeant | Job::General))
                .count(),
            2
        );
        assert_eq!(c.armies().len(), 2);
    })
}

#[test]
fn field_defense_never_consumes_the_hq_reserve_or_skips_door_defense() {
    super::tests::synthetic(|net, l, c| {
        let at = l.depot.position;
        l.depot.stock.workers[22] = 2;
        l.initialize_reserve();
        l.fill_reserve();
        let origin = Node { x: 17, y: 14 };
        let mut assault = Battle {
            attacker: 1,
            defender: 0,
            origin,
            target: at,
            rank: 0,
            march: Journey::new(origin, path(net, origin, at, 30, false).unwrap()),
            attack_hp: 3,
            defense_hp: 0,
            next_attack: true,
        };
        let mut rng = GameplayRng::new(0);
        for _ in 0..4 {
            assert!(l.manage(0, Manage::Military(2, false)))
        }
        assert!(!c.interception(net, l, &mut assault, &mut rng));
        assert_eq!(c.defender(l, 0, at), Some(0));
        c.alarms.0.clear();
        assert!(l.manage(0, Manage::ResetMilitary));
        assert!(c.interception(net, l, &mut assault, &mut rng));
        assert_eq!(l.depot.stock.workers[22], 0);
        assert_eq!(l.management().reserve(0), (1, 1));
        assert_eq!(c.defender(l, 0, at), Some(0));
        c.military.battles.push(assault);
        assert!(c.alarms.valid(net.base.world, c.armies()));
        for _ in 0..3000 {
            c.war(net, l, 2, &mut rng);
            if c.armies().is_empty() {
                break;
            }
        }
        assert!(c.armies().is_empty() && c.alarms.0.is_empty());
        assert_eq!(
            usize::from(l.management().reserve(0).0)
                + l.workers().count()
                + c.casualties(0).unwrap() as usize,
            2
        );
    })
}
