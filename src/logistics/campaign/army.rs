use super::*;
use field::{path, road_path, Journey};
use territory::distance;
mod combat;
mod defense;
pub(crate) use defense::FieldDefense;
mod impact;
mod offense;
pub(crate) use offense::Offensives;
mod siege;
pub(crate) use combat::{Combat, Fighter, Pose};
pub(crate) use siege::Siege;
pub(super) use siege::RANGE as CATAPULT_RANGE;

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
    /// Authoritative health and the current striker.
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
impl Journey {
    fn military_motion(&self, world: &World) -> Motion {
        let direction = self.facing;
        let speed = (256 / u16::from(REINFORCEMENT_TICKS)) as u8;
        Motion {
            from: world.neighbour(self.at, direction.opposite()),
            direction,
            remaining: self.wait.saturating_mul(speed),
            speed,
        }
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Military {
    pub battles: Vec<Battle>,
    pub(super) posts: Posts,
    pub fallen: [u32; 7],
    shots: Vec<(u64, Node, u8)>,
}
/// One alarm for the lead attacker at each target. A decline never suppresses
/// mandatory defense when the column reaches the door.
#[derive(Clone, Debug, Serialize, Deserialize, Default, PartialEq, Eq)]
pub(crate) struct Alarms(BTreeMap<Node, Option<(u8, Journey)>>);
impl Alarms {
    pub(super) fn valid(&self, w: &World, battles: &[Battle]) -> bool {
        self.0.iter().all(|(target, defense)| {
            battles
                .iter()
                .find(|b| b.target == *target)
                .is_some_and(|b| {
                    defense.as_ref().is_none_or(|(rank, trip)| {
                        *rank < 5
                            && trip.wait < REINFORCEMENT_TICKS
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
    #[serde(skip)]
    field: FieldDefense,
    pub(in crate::logistics) ranks: BTreeMap<Node, Vec<u8>>,
}
const REINFORCEMENT_TICKS: u8 = 16;

fn review_due(frame: u16) -> bool {
    frame % 16 == 12
}

impl Posts {
    fn arrivals_in_progress(&self) -> impl Iterator<Item = &Reinforcement> {
        self.inbound.iter().chain(&self.field.returning)
    }

    pub(in crate::logistics) fn travelling(&self, side: u8) -> impl Iterator<Item = u8> + '_ {
        self.arrivals_in_progress()
            .filter(move |r| r.side == side)
            .map(|r| r.rank)
    }

    pub(crate) fn valid_local(&self, w: &World, l: &Logistics) -> bool {
        let cap = |at| {
            l.building_at(at)
                .filter(|b| b.staffed())
                .map_or(0, |b| b.kind.garrison() as usize)
        };
        self.ranks
            .iter()
            .all(|(&at, v)| cap(at) > v.len() && v.iter().all(|&rank| rank < 5))
            && self.inbound.iter().all(|r| {
                r.side == 0
                    && cap(r.destination) > 0
                    && r.rank < 5
                    && r.trip.wait < REINFORCEMENT_TICKS
                    && r.trip.valid(w)
            })
    }
    /// Journey registers at the next node on the first tick of an edge.
    /// Expose the residual fraction just like a walking worker, including
    /// the tick at zero before the arrival is processed.
    pub(crate) fn arrivals<'a>(
        &'a self,
        world: &'a World,
    ) -> impl Iterator<Item = (Node, u8, Job, Motion)> + 'a {
        self.arrivals_in_progress().map(move |r| {
            (
                r.trip.at,
                r.side,
                Job::RANKS[usize::from(r.rank)],
                r.trip.military_motion(world),
            )
        })
    }
    fn march(&mut self, net: &mut Network, l: &mut Logistics) {
        let w = net.base.world;
        self.march_defenders(net, l);
        self.inbound.retain_mut(|r| {
            if r.side != l.depot.owner {
                return true;
            }
            if net.queries().owner(r.destination) != Some(r.side)
                || (r.trip.wait == 0 && !r.trip.road_intact(net))
            {
                l.recover_field(net, r.trip.at, Job::RANKS[r.rank as usize], r.trip.facing);
                return false;
            }
            // The first step away from a flag enlists the reinforcement
            // on a land segment. Exclude both building entrances.
            if r.trip.wait == 0 && net.flag_at(r.trip.at).is_some() {
                if let Some(road) = r.trip.route.front().and_then(|&n| net.road_at(n)) {
                    net.count_use(road, &l.load);
                }
            }
            if !r.trip.walk(w, REINFORCEMENT_TICKS) {
                return true;
            }
            #[cfg(test)]
            if r.rank == 4 {
                evaluation::record(r.side, |s| s.landings.push(r.destination));
            }
            self.ranks.entry(r.destination).or_default().push(r.rank);
            false
        });
    }
    fn preferred(ranks: &[usize; 5], strong: bool) -> Option<u8> {
        let mut present = ranks.iter();
        if strong {
            present.rposition(|&n| n != 0)
        } else {
            present.position(|&n| n != 0)
        }
        .map(|i| i as u8)
    }

    // The gate fighter stays on the native roster until the fall or return.
    // Gold removes that rank from the pool when the defender steps out.
    fn inside(&self, army: &Logistics, post: &Building, outside: Option<u8>) -> [usize; 5] {
        let extra = self
            .ranks
            .get(&post.position)
            .map_or(&[][..], Vec::as_slice);
        let mut ranks = army.stationed(post, extra);
        if let Some(rank) = outside {
            // In older saves the defender may have been promoted in combat.
            if let Some(i) = Self::defending_rank(&ranks, rank, army.management().prefer_strong()) {
                ranks[usize::from(i)] -= 1;
            }
        }
        ranks
    }

    fn defending_rank(ranks: &[usize; 5], rank: u8, strong: bool) -> Option<u8> {
        (ranks[usize::from(rank)] > 0)
            .then_some(rank)
            .or_else(|| Self::preferred(ranks, strong))
    }

    fn select(&self, army: &Logistics, at: Node, strong: bool, outside: Option<u8>) -> Option<u8> {
        Self::preferred(&self.inside(army, army.building_at(at)?, outside), strong)
    }

    pub(super) fn committed(&self, side: u8, at: Node) -> usize {
        1 + self.ranks.get(&at).map_or(0, Vec::len)
            + self.field.sources.values().filter(|&&n| n == at).count()
            + self
                .arrivals_in_progress()
                .filter(|r| r.side == side && r.destination == at)
                .count()
    }

    /// Take one selected rank. Prefer an unnumbered reinforcement on a tie.
    /// If the workplace soldier leaves, their ID goes with them. An already
    /// stationed reinforcement assumes the workplace without a depot order.
    fn take(&mut self, army: &mut Logistics, at: Node, rank: u8) -> Option<Worker> {
        let extra = self.ranks.entry(at).or_default();
        if let Some(i) = extra.iter().position(|&r| r == rank) {
            extra.remove(i);
            return None;
        }
        let f = army.works.at[&at];
        let id = army.works.buildings[&f]
            .assigned
            .expect("selected resident");
        let soldier = army.workers.remove(&id).unwrap();
        debug_assert_eq!(soldier.job, Job::RANKS[rank as usize]);
        let replacement = extra.pop().map(|r| {
            army.new_worker(
                soldier.home,
                at,
                Job::RANKS[r as usize],
                Direction::NorthWest,
                Duty::Workplace(f, Task::Inside),
            )
            .id
        });
        let b = army.works.buildings.get_mut(&f).unwrap();
        b.assigned = replacement;
        if replacement.is_none() {
            b.manned = false;
            b.home = false;
            b.training = 0;
            b.fully_trained = false;
            army.works.vacant.insert(f);
            army.works.index(f);
        }
        Some(soldier)
    }

    fn withdraw(
        &mut self,
        roads: &Network,
        army: &mut Logistics,
        f: FlagId,
        at: Node,
        outside: Option<u8>,
    ) -> bool {
        let Some(rank) = self.select(army, at, !army.management().prefer_strong(), outside) else {
            return false;
        };
        let job = Job::RANKS[usize::from(rank)];
        let Some(home) = army.return_depot(roads, f, job) else {
            return false;
        };
        if let Some(mut soldier) = self.take(army, at, rank) {
            soldier.home = home;
            soldier.duty = Duty::Returning;
            soldier.goal = None;
            soldier.walk = None;
            soldier.path.clear();
            army.walk(roads, &mut soldier, Direction::SouthEast, true);
            army.workers.insert(soldier.id, soldier);
        } else {
            let id = army.depart(roads, home, f, at, Duty::Returning, None);
            army.workers.get_mut(&id).unwrap().job = job;
        }
        true
    }

    // Journeys have no WorkerId. Derive their use of a store's exit
    // directly from the first edge, including after loading an old save.
    pub(in crate::logistics) fn departing(
        &self,
        world: &World,
        army: &Logistics,
    ) -> BTreeSet<FlagId> {
        self.inbound
            .iter()
            .filter(|r| r.side == army.depot.owner && r.trip.facing == Direction::SouthEast)
            .filter_map(|r| army.depot_at(world.neighbour(r.trip.at, Direction::NorthWest)))
            .map(|d| d.flag)
            .collect()
    }

    fn adjust(
        &mut self,
        roads: &Network,
        army: &mut Logistics,
        enemies: &[Node],
        changed: [bool; 3],
        combat: Option<&Combat>,
    ) {
        let player = army.depot.owner;
        let mut coming = BTreeMap::<Node, usize>::new();
        let mut departing = self.departing(roads.base.world, army);
        // Gold counts both the outgoing defender and their return as
        // coming. Keep their place until a loss, detachment or arrival.
        for &at in self.field.sources.values() {
            *coming.entry(at).or_default() += 1;
        }
        for r in self.arrivals_in_progress() {
            if r.side == player {
                *coming.entry(r.destination).or_default() += 1;
            }
        }
        let mut requests = Vec::new();
        let reinforce_frontier = player != 0
            && army.management().prefer_strong()
            && army.depots().any(|d| {
                [Job::Officer, Job::General]
                    .into_iter()
                    .any(|j| d.stock.workers[j as usize] > 0)
            });
        for f in army.works.garrisons.clone() {
            let b = &army.works.buildings[&f];
            let at = b.position;
            if !b.staffed() || roads.queries().owner(at) != Some(player) {
                continue;
            }
            let band = threat(roads.base.world, at, enemies);
            if !changed[usize::from(band)] {
                continue;
            }
            let want = usize::from(army.occupation(f, band));
            let here = 1 + self.ranks.get(&at).map_or(0, Vec::len);
            let total = here + coming.get(&at).copied().unwrap_or_default();
            let outside = combat.and_then(|c| c.gate_defender(at));
            let inside = here - usize::from(outside.is_some());
            if want < inside {
                // Gold counts inbound orders when computing the excess, but
                // only releases present soldiers and always leaves one.
                for _ in 0..(total - want).min(inside.saturating_sub(1)) {
                    if !self.withdraw(roads, army, f, at, outside) {
                        break;
                    }
                }
            } else if want > total {
                // The normal flag band is visible to the owner. Prefer
                // urgent vacancies when a trained reserve is ready, using
                // the same strength preference and warehouse gate.
                let urgent = if reinforce_frontier { band } else { 0 };
                // With equally exposed and equally staffed vacancies, use
                // the experienced soldier at the larger frontier post.
                let fortress = urgent > 0 && b.kind == BuildingKind::Fortress;
                requests.push((std::cmp::Reverse(urgent), total, !fortress, f));
            }
        }
        // Each free warehouse can start a physical journey. Under
        // contention serve the least staffed posts first, then flag ID.
        // Unfilled demand is recalculated from live counts on the next pass.
        requests.sort_unstable();
        for (_, _, _, f) in requests {
            let Ok(src) = army.hiring(roads, f, Job::Private) else {
                continue;
            };
            if departing.contains(&src) {
                continue;
            }
            let Some(mut route) = road_path(roads, src, f) else {
                continue;
            };
            let destination = army.works.buildings[&f].position;
            route.push_front(roads.flag(src).unwrap().position);
            route.push_back(destination);
            let job = army.pick_soldier(army.store(src)).unwrap();
            let depot = army.store_mut(src);
            depot.stock.workers[job as usize] -= 1;
            self.inbound.push(Reinforcement {
                side: player,
                rank: job as u8 - Job::Private as u8,
                destination,
                trip: Journey::new(depot.position, route),
            });
            departing.insert(src);
        }
    }
    pub(crate) fn withdraw_post(&mut self, net: &Network, l: &mut Logistics, at: Node) {
        self.field.detach(net, l, at);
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
    /// Reconcile the final settings once after all commands for this tick.
    /// The regular pass already covers changes on a review tick.
    pub(crate) fn occupation_changed(
        &mut self,
        net: &Network,
        campaign: Option<&mut Campaign>,
        previous: [u8; 3],
        frame: u16,
    ) {
        let now = self.management().occupation_settings();
        if previous == now || review_due(frame) || self.works.garrisons.is_empty() {
            return;
        }
        let changed = std::array::from_fn(|i| now[i] != previous[i]);
        if let Some(c) = campaign {
            let enemies = c.enemy_garrisons(self, 0);
            c.military
                .posts
                .adjust(net, self, &enemies, changed, Some(&c.combat));
        } else if changed[0] {
            self.adjust_local(net);
        }
    }

    fn adjust_local(&mut self, net: &Network) {
        let mut posts = std::mem::take(&mut self.local_posts);
        posts.adjust(net, self, &[], [true; 3], None);
        self.local_posts = posts;
    }

    pub(crate) fn advance_posts(&mut self, net: &mut Network, frame: u16) {
        if self.contest
            || (self.local_posts.inbound.is_empty()
                && (self.works.garrisons.is_empty() || !review_due(frame)))
        {
            return;
        }
        if review_due(frame) {
            self.adjust_local(net);
        }
        let mut posts = std::mem::take(&mut self.local_posts);
        posts.march(net, self);
        self.local_posts = posts;
    }
    pub(crate) fn local_ranks(&self, at: Node) -> &[u8] {
        self.local_posts.ranks.get(&at).map_or(&[], Vec::as_slice)
    }

    /// Soldiers physically inside a military post, independent of rank.
    /// Neither an assigned recruit in transit nor an order fills a place.
    pub(crate) fn garrison_inside(&self, b: &Building, campaign: Option<&Campaign>) -> usize {
        if b.stage != Stage::Ready || !b.staffed() || b.kind.garrison() == 0 {
            return 0;
        }
        let resident = usize::from(
            self.resident(b)
                .is_some_and(|job| Job::RANKS.contains(&job)),
        );
        let at = b.position;
        match campaign {
            None => resident + self.local_ranks(at).len(),
            Some(c) => (resident + c.reserves(at))
                .saturating_sub(usize::from(c.combat.defender_outside(at))),
        }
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
            && self.posts.inbound.iter().all(|r| {
                side(r.side) && r.rank <= 4 && r.trip.wait < REINFORCEMENT_TICKS && r.trip.valid(w)
            })
            && self
                .shots
                .iter()
                .all(|&(_, n, s)| side(s) && w.wrap(n) == n)
    }
}
fn available(count: usize, range: i32, percent: u8) -> usize {
    if !(0..=42).contains(&range) {
        return 0;
    }
    count.saturating_sub(1) * usize::from(percent) * (55 - range as usize).min(42) / 42 / 100
}
pub(super) fn threat(w: &World, n: Node, enemies: &[Node]) -> u8 {
    let near = enemies
        .iter()
        .filter(|&&at| w.get(Layer::Continent, at) == w.get(Layer::Continent, n))
        .map(|&at| distance(w, n, at))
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
// Authority belongs to the order source, never to a slot number alone.
// In particular an automated player in slot zero cannot dissolve a team.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Issuer {
    Human,
    Computer(u8),
    Reinforcement(u8),
    // Explicit combat fixtures, including pre-doctrine saves and mixed ranks.
    #[cfg(test)]
    Fixture(u8),
}
impl Issuer {
    fn side(self) -> u8 {
        match self {
            Self::Human => 0,
            Self::Computer(side) | Self::Reinforcement(side) => side,
            #[cfg(test)]
            Self::Fixture(side) => side,
        }
    }
}

type March = (Node, usize, VecDeque<Node>);

struct Column {
    target: Node,
    defender: u8,
    routes: Vec<March>,
}

impl Campaign {
    pub fn casualties(&self, player: usize) -> Option<u32> {
        self.military.fallen.get(player).copied()
    }
    pub fn reserves(&self, n: Node) -> usize {
        self.military.posts.ranks.get(&n).map_or(0, Vec::len)
    }
    pub(crate) fn posts(&self) -> &Posts {
        &self.military.posts
    }
    // One defender per target, even when a column has several attackers.
    // The lead battle retains the owner after a nearby source changes hands.
    pub(super) fn defenders(&self) -> impl Iterator<Item = (u8, u8, &Journey)> {
        self.alarms.0.iter().filter_map(|(target, response)| {
            let (rank, trip) = response.as_ref()?;
            let lead = self.armies().iter().find(|b| b.target == *target)?;
            Some((lead.defender, *rank, trip))
        })
    }
    pub fn reinforcements(&self) -> impl Iterator<Item = (Node, u8, Direction)> + '_ {
        self.posts()
            .arrivals_in_progress()
            .map(|r| (r.trip.at, r.rank, r.trip.facing))
            .chain(self.defenders().map(|(_, rank, t)| (t.at, rank, t.facing)))
    }
    pub fn ranks(&self, n: Node) -> &[u8] {
        self.military.posts.ranks.get(&n).map_or(&[], Vec::as_slice)
    }
    pub fn attackers(&self, net: &Network, l: &Logistics, target: Node) -> u8 {
        if !self.visible(target) {
            return 0;
        }
        self.marches(net, l, Issuer::Human, target)
            .map_or(0, |(_, routes)| {
                routes.iter().map(|r| r.1).sum::<usize>().min(255) as u8
            })
    }
    pub fn enemy_post(&self, n: Node) -> bool {
        self.visible(n)
            && self.domain.origins.get(&n).is_some_and(|&(side, _)| {
                side != 0
                    && self.defeated & (1 << side) == 0
                    && (self.may_secede() || !self.allied(0, side))
                    && self.military_target(n)
            })
    }

    // Influence also comes from harbors and colonies. MayAttack accepts
    // only a manned garrison or HQ, including a post that changed hands.
    fn military_target(&self, n: Node) -> bool {
        self.opponents().any(|l| {
            (l.has_headquarters() && l.depot.position == n)
                || l.building_at(n).is_some_and(|b| {
                    b.kind.garrison() > 0 && b.stage == Stage::Ready && b.staffed()
                })
        })
    }

    /// Reuse the occupation classifier, including capture and defeat.
    /// Gather opposing posts only once per visible side in a frame.
    pub(crate) fn flag_bands<'a>(
        &'a self,
        w: &'a World,
        home: &'a Logistics,
    ) -> impl FnMut(Node) -> u8 + 'a {
        let mut sides = BTreeMap::new();
        move |at| {
            let Some(&(owner, _)) = self.domain.origins.get(&at) else {
                return 0;
            };
            let enemies = sides
                .entry(owner)
                .or_insert_with(|| self.enemy_garrisons(home, owner));
            threat(w, at, enemies)
        }
    }

    #[cfg(test)]
    fn launch(
        &mut self,
        net: &Network,
        l: &mut Logistics,
        side: u8,
        target: Node,
    ) -> Result<(), &'static str> {
        self.send(net, l, Issuer::Fixture(side), target, 1, true)
    }
    pub(super) fn sortie(
        &mut self,
        net: &Network,
        l: &mut Logistics,
        target: Node,
        count: u8,
        strong: bool,
    ) -> Result<(), &'static str> {
        if !self.visible(target) {
            return Err("Außer Sichtweite");
        }
        self.send(net, l, Issuer::Human, target, count, strong)
    }
    fn has_target(&self, home: &Logistics, side: u8, target: Node) -> bool {
        let l = if side == 0 {
            home
        } else {
            &self.rivals[side as usize - 1].economy
        };
        (l.has_headquarters() && l.depot.position == target)
            || l.building_at(target)
                .is_some_and(|b| b.kind.garrison() > 0 && b.stage == Stage::Ready)
    }

    fn march_target(
        &self,
        net: &Network,
        l: &Logistics,
        issuer: Issuer,
        target: Node,
        seen: impl Fn(Node) -> bool,
    ) -> Result<u8, &'static str> {
        let side = issuer.side();
        let w = net.base.world;
        let &(other, radius) = self
            .domain
            .origins
            .get(&target)
            .ok_or("Select an occupied enemy post")?;
        if other == side
            || self.allied(side, other) && (issuer != Issuer::Human || !self.may_secede())
            || self.defeated & (1 << other) != 0
            || self.defeated & (1 << side) != 0
        {
            return Err("Allied or inactive");
        }
        if !self.has_target(l, other, target) || (side == 0 && !self.enemy_post(target)) {
            return Err("No explored military target");
        }
        // Only a player reinforcing their own attack can join an existing column.
        if self.military.battles.iter().any(|b| {
            b.target == target
                && (!matches!(issuer, Issuer::Human | Issuer::Reinforcement(_))
                    || b.attacker != side
                    || b.defender != other)
        }) {
            return Err("Already under attack");
        }
        if !fields::nearby(w, target, radius as usize).any(|p| seen(p) && net.queries().border(p)) {
            return Err("Not on the frontier");
        }
        Ok(other)
    }

    fn marches(
        &self,
        net: &Network,
        l: &Logistics,
        issuer: Issuer,
        target: Node,
    ) -> Result<(u8, Vec<March>), &'static str> {
        let side = issuer.side();
        let other = self.march_target(net, l, issuer, target, |_| true)?;
        let w = net.base.world;
        let army = self.settlement(l, side);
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
                // The quota already leaves one soldier on duty. If a defender
                // is at the gate, reserve that rank when choosing the wave.
                let count = available(self.reserves(n) + 1, d, army.management().military(3));
                if count == 0 {
                    return None;
                }
                let exit = w.neighbour(n, Direction::SouthEast);
                let mut steps = path(
                    net,
                    exit,
                    w.neighbour(target, Direction::SouthEast),
                    84,
                    false,
                )?;
                steps.push_front(exit);
                Some((n, count, steps))
            })
            .collect();
        Ok((other, routes))
    }
    fn send(
        &mut self,
        net: &Network,
        l: &mut Logistics,
        issuer: Issuer,
        target: Node,
        count: u8,
        strong: bool,
    ) -> Result<(), &'static str> {
        let (defender, routes) = self.marches(net, l, issuer, target)?;
        self.dispatch(
            l,
            issuer,
            Column {
                target,
                defender,
                routes,
            },
            count,
            strong,
        )
    }

    fn dispatch(
        &mut self,
        l: &mut Logistics,
        issuer: Issuer,
        column: Column,
        mut count: u8,
        strong: bool,
    ) -> Result<(), &'static str> {
        let Column {
            target,
            defender: other,
            routes,
        } = column;
        let side = issuer.side();
        let wave_len = usize::from(count);
        if wave_len == 0 || routes.iter().map(|r| r.1).sum::<usize>() < wave_len {
            return Err("No eligible sortie");
        }
        let generals = matches!(issuer, Issuer::Computer(_) | Issuer::Reinforcement(_));
        if generals {
            // Validate every source before withdrawing the first soldier.
            // A missing general must never fall back to another rank.
            let army = self.settlement(l, side);
            let mut left = wave_len;
            let mut used = BTreeSet::new();
            for (at, quota, _) in &routes {
                let need = left.min(*quota);
                let post = army.building_at(*at).ok_or("Missing source post")?;
                if !used.insert(*at) || need > self.sortie_generals(army, post) {
                    return Err("Insufficient generals");
                }
                left -= need;
                if left == 0 {
                    break;
                }
            }
        }
        if issuer == Issuer::Human {
            self.human_hostilities(other);
        }
        #[cfg(test)]
        if matches!(issuer, Issuer::Reinforcement(_)) {
            evaluation::event(side, l.tick, "follow_up", target, wave_len);
        } else {
            evaluation::attack(side, l.tick, target, count);
        }
        let army = if side == 0 {
            l
        } else {
            &mut self.rivals[side as usize - 1].economy
        };
        let battles = &mut self.military.battles;
        let start = battles.len();
        for (origin, limit, steps) in routes {
            // Retain canonical reserve order after a sortie.
            self.military
                .posts
                .ranks
                .get_mut(&origin)
                .unwrap()
                .sort_unstable();
            for _ in 0..limit.min(usize::from(count)) {
                let posts = &mut self.military.posts;
                let rank = if generals {
                    offense::GENERAL
                } else {
                    posts
                        .select(army, origin, strong, self.combat.gate_defender(origin))
                        .expect("eligible sortie")
                };
                posts.take(army, origin, rank);
                battles.push(Battle {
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
        // Arrival priority works on contiguous columns. Keep the current
        // fighter in front even when orders alternate between targets.
        if let Some(last) = battles[..start].iter().rposition(|b| b.target == target) {
            battles[last + 1..].rotate_right(wave_len);
        }
        self.signals += 1;
        Ok(())
    }
    // A harbor or colony extends territory, but is not a military threat.
    pub(super) fn enemy_garrisons(&self, home: &Logistics, player: u8) -> Vec<Node> {
        let mut result = Vec::new();
        for l in std::iter::once(home).chain(self.rivals.iter().map(|r| &r.economy)) {
            let owner = l.depot.owner;
            if self.defeated & (1 << owner) != 0 {
                continue;
            }
            if owner == player {
                continue;
            }
            if l.has_headquarters() {
                result.push(l.depot.position);
            }
            for f in &l.works.garrisons {
                let at = l.works.buildings[f].position;
                result.push(at);
            }
        }
        result
    }

    // Check both halves of the former 32-frame period. A porter
    // dispatched every 32 frames could cover the same half indefinitely.
    fn reinforce(&mut self, net: &Network, l: &mut Logistics) {
        for side in 0..=self.rivals.len() {
            let player = side as u8;
            if self.defeated & (1 << player) != 0 {
                continue;
            }
            if (side == 0 && l.works.garrisons.is_empty())
                || (side != 0 && self.rivals[side - 1].economy.works.garrisons.is_empty())
            {
                continue;
            }
            let enemies = self.enemy_garrisons(l, player);
            let (mut top, army) = if side == 0 {
                (None, &mut *l)
            } else {
                let r = &mut self.rivals[side - 1];
                (Some(&mut r.topology), &mut r.economy)
            };
            let view = top.as_deref_mut().map(|t| Network {
                base: net.base,
                state: std::mem::take(t),
            });
            let roads = view.as_ref().unwrap_or(net);
            self.military
                .posts
                .adjust(roads, army, &enemies, [true; 3], Some(&self.combat));
            if let (Some(t), Some(view)) = (top, view) {
                *t = view.state
            }
        }
    }

    /// Ask for transport only for the difference after ordinary recruitment.
    /// Keep threat bands, occupation settings and inbound journeys in one model.
    pub(super) fn shipping_reinforcements(&mut self, net: &Network, l: &Logistics, frame: u16) {
        if frame % 100 != 99 || self.maritime.vessels.is_empty() || l.works.garrisons.is_empty() {
            return;
        }
        let enemies = self.enemy_garrisons(l, 0);
        let posts = &self.military.posts;
        for &f in &l.works.garrisons {
            let b = &l.works.buildings[&f];
            if !b.staffed() || net.queries().owner(b.position) != Some(0) {
                continue;
            }
            let band = threat(net.base.world, b.position, &enemies);
            let present = posts.committed(0, b.position);
            let short = usize::from(l.occupation(f, band)).saturating_sub(present);
            if short > 0 {
                self.maritime.short_of_soldiers(f, short);
            }
        }
    }

    fn defender(&self, l: &Logistics, side: u8, at: Node) -> Option<u8> {
        let army = if side == 0 {
            l
        } else {
            &self.rivals[side as usize - 1].economy
        };
        if army.has_headquarters() && army.depot.position == at {
            return army.hq_defender();
        }
        self.military
            .posts
            .select(army, at, army.management().prefer_strong(), None)
    }
    // SOLDIER::Win credits the surviving participant. A catapult casualty
    // has no melee winner and therefore bypasses this counter.
    fn credit_win(&mut self, home: &mut Logistics, side: u8) {
        if side == 0 {
            home.history.won_fight();
        } else {
            self.rivals[side as usize - 1].economy.history.won_fight();
        }
    }
    pub(super) fn casualty(&mut self, l: &mut Logistics, side: u8, at: Node, rank: u8) {
        let army = if side == 0 {
            l
        } else {
            &mut self.rivals[side as usize - 1].economy
        };
        if army.has_headquarters() && army.depot.position == at {
            army.hq_casualty(rank)
        } else {
            self.military.posts.take(army, at, rank);
        }
        self.military.fallen[side as usize] += 1;
    }
    // Resolve the builder before capture or demolition. The letter
    // remains meaningful after the original structure ceases to exist.
    pub(super) fn post_building(
        &self,
        l: &mut Logistics,
        at: Node,
        notice: crate::logistics::mail::Notice,
    ) {
        let target = std::iter::once(&*l)
            .chain(self.opponents())
            .find_map(|owner| {
                let kind = if owner.has_headquarters() && owner.depot.position == at {
                    24
                } else {
                    owner.building_at(at)?.kind as u8
                };
                Some((kind, self.builder(at, owner.depot.owner)))
            });
        if let Some((kind, builder)) = target {
            l.mailbox
                .post(l.tick, notice, Some(at), Some(kind), builder);
        }
    }

    pub(crate) fn builder(&self, at: Node, owner: u8) -> u8 {
        self.combat.builders.get(&at).copied().unwrap_or(owner)
    }

    fn transfer_post(
        &mut self,
        net: &mut Network,
        home: &mut Logistics,
        at: Node,
        old: u8,
        new: u8,
        rank: u8,
    ) {
        let posts = &mut self.military.posts;
        let mut surrender = |view: &mut Network, l: &mut Logistics| {
            posts.withdraw_post(view, l, at);
            l.yield_post(view, at)
        };
        let mut b = if old == 0 {
            surrender(net, home)
        } else {
            self.rivals[old as usize - 1].on_map(net, |v, l, _| surrender(v, l))
        };
        let occupy = |view: &mut Network, l: &mut Logistics| {
            let f = view.captured_entrance(at, new, b.kind.size() == crate::world::Size::Large);
            let id = l
                .new_worker(
                    l.depot.flag,
                    at,
                    Job::RANKS[rank as usize],
                    Direction::NorthWest,
                    Duty::Workplace(f, Task::Inside),
                )
                .id;
            b.flag = f;
            b.assigned = Some(id);
            b.inbound = [0; 31];
            b.blocked = None;
            b.manned = true;
            b.home = true;
            b.training = 0;
            b.fully_trained = false;
            if new != 0 {
                l.works.revealed.insert(at);
                l.works.revealed.extend(fields::nearby(
                    view.base.world,
                    at,
                    usize::from(b.kind.sight()),
                ));
            }
            l.works.at.insert(at, f);
            l.works.buildings.insert(f, b);
            l.works.register_garrison(f);
            l.works.index(f);
        };
        if new == 0 {
            occupy(net, home)
        } else {
            self.rivals[new as usize - 1].on_map(net, |v, l, _| occupy(v, l));
        }
        self.combat.builders.entry(at).or_insert(old);
        self.domain.captured.insert(at, new);
        self.sync_occupancy(net, home);
    }

    /// v8 carried only a claim and the occupying ranks. Reconcile those
    /// records before accepting new orders or exposing the restored map.
    pub(super) fn restore_posts(
        &mut self,
        net: &mut Network,
        home: &mut Logistics,
    ) -> Result<(), &'static str> {
        self.validate_encounters()?;
        self.validate_defense(net.base.world, home)?;
        for (at, new) in self.domain.captured.clone() {
            let old = std::iter::once(&*home)
                .chain(self.opponents())
                .find(|l| {
                    l.building_at(at)
                        .is_some_and(|b| b.kind.garrison() != 0 && b.stage == Stage::Ready)
                })
                .ok_or("missing captured post")?
                .depot
                .owner;
            if old != new {
                let view = if new == 0 {
                    &net.state
                } else {
                    &self.rivals[new as usize - 1].topology
                };
                let gate = net.base.world.neighbour(at, Direction::SouthEast);
                if self.combat.builders.contains_key(&at)
                    || view.flag(gate).is_some()
                    || view.has_road(gate)
                    || view.has_road(at)
                    || view.flag(at).is_some()
                    || view.objects.get(&at) == Some(&0x4000)
                {
                    return Err("conflicting captured post");
                }
                let mut ranks = self.military.posts.ranks.remove(&at).unwrap_or_default();
                let rank = ranks.pop().ok_or("missing occupier")?;
                self.transfer_post(net, home, at, old, new, rank);
                if !ranks.is_empty() {
                    self.military.posts.ranks.insert(at, ranks);
                }
            }
        }
        if self.combat.builders.iter().any(|(n, &s)| {
            s as usize >= self.spec.players() || !self.domain.captured.contains_key(n)
        }) {
            return Err("invalid original builder");
        }
        Ok(())
    }

    fn conquer(&mut self, net: &mut Network, l: &mut Logistics, b: &Battle) {
        use crate::logistics::mail::Notice;
        if b.defender == 0 {
            self.post_building(l, b.target, Notice::Lost);
        } else if b.attacker == 0 {
            self.post_building(l, b.target, Notice::Captured);
        }
        self.offensives.won(b, l.tick);
        let owner = b.defender;
        let economy = if owner == 0 {
            &*l
        } else {
            &self.rivals[owner as usize - 1].economy
        };
        if economy.has_headquarters() && economy.depot.position == b.target {
            #[cfg(test)]
            evaluation::destroy_hq(b.attacker, owner, l.tick, b.target);
            if owner == 0 {
                self.military.posts.field.detach(net, l, b.target);
                l.destroy_headquarters(net);
            } else {
                self.rivals[owner as usize - 1].on_map(net, |view, army, _| {
                    self.military.posts.field.detach(view, army, b.target);
                    army.destroy_headquarters(view);
                });
            }
            self.share_fire(net, l, b.target, owner);
            self.sync_occupancy(net, l);
            self.recall(net, l, b);
        } else {
            #[cfg(test)]
            evaluation::capture(b.attacker, owner, l.tick, b.target);
            self.transfer_post(net, l, b.target, b.defender, b.attacker, b.rank);
        }
        self.signals += 1;
    }

    fn recall(&mut self, net: &mut Network, home: &mut Logistics, b: &Battle) {
        let recover = |v: &Network, l: &mut Logistics| {
            l.recover_field(v, b.position(), Job::RANKS[b.rank as usize], b.facing());
        };
        if b.attacker == 0 {
            recover(net, home)
        } else {
            self.rivals[b.attacker as usize - 1].on_map(net, |v, l, _| recover(v, l));
        }
    }

    pub(super) fn war(
        &mut self,
        net: &mut Network,
        l: &mut Logistics,
        frame: u16,
        rng: &mut GameplayRng,
    ) {
        #[cfg(test)]
        let _timing = crate::profile::time("military");
        if review_due(frame) {
            self.reinforce(net, l)
        }
        let posts = &mut self.military.posts;
        posts.march(net, l);
        if posts.arrivals_in_progress().next().is_some() {
            for rival in &mut self.rivals {
                if posts.travelling(rival.economy.depot.owner).next().is_some() {
                    rival.on_map(net, |view, economy, _| posts.march(view, economy));
                }
            }
        }
        self.bombard(net, l, frame, rng);
        for side in 1..self.spec.players() as u8 {
            if l.tick % 40 == u64::from(self.color_slot(side))
                && self.defeated & (1 << side) == 0
                && (self.is_free() || !self.allied(side, 0))
            {
                self.plan_attack(net, l, side, rng);
            }
        }
        self.engagements(net, l, rng);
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
        assert!(matches!(combat::roll(&mut a, 0, 0), Pose::Hit));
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
        assert_eq!(c.reserves(target), 0);
        assert!(l.building_at(target).unwrap().staffed());
        assert_eq!(c.defender(l, 0, target), Some(4));
        assert!(c.rivals[0].economy.building_at(target).is_none());
        let letter = l.mailbox().letters.back().unwrap();
        assert_eq!(letter.notice, crate::logistics::mail::Notice::Captured);
        assert_eq!((letter.at, letter.builder), (Some(target), 1));
        assert_eq!(letter.building, Some(BuildingKind::Guardhouse as u8));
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
            c.command(Order::Attack(target), net, l).unwrap();
            assert_eq!(c.armies().len(), 2);
            for _ in 0..5000 {
                c.war(net, l, 2, &mut rng);
                if c.armies().is_empty() {
                    c.borders(net, l);
                    c.check_survivors(l);
                    break;
                }
            }
            if c.defeated != 0 {
                break;
            }
        }
        assert_eq!(c.casualties(1), Some(1));
        l.sample_history(Some(c), 180);
        assert_eq!(l.history().row(0, 0).values[7], 1);
        assert_eq!(
            c.rivals[0].economy.history().row(0, 0).values[7],
            c.casualties(0).unwrap()
        );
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
        assert_eq!(c.attackers(net, l, target), 1);
        let marching = c.clone();
        assert!(c.command(Order::Sortie(target, 2, true), net, l).is_err());
        assert_eq!(&marching, c);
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
        let mut rng = GameplayRng::new(1 << 16);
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
            if c.armies().is_empty() && c.posts().field.returning.is_empty() {
                break;
            }
        }
        assert!(c.armies().is_empty() && c.alarms.0.is_empty());
        assert_eq!(
            usize::from(l.management().reserve(0).0)
                + usize::from(l.depot.stock.workers[Job::Private as usize])
                + c.casualties(0).unwrap() as usize,
            2
        );
    })
}

#[test]
fn interrupted_rival_reinforcements_recover_on_their_own_map() {
    super::tests::synthetic(|net, l, c| {
        let at = Node { x: 32, y: 14 };
        let mut rng = GameplayRng::new(23);
        let rival = &c.rivals[0].economy;
        let before = rival.workers().count();
        let local = l.workers().count();
        for (rank, destination) in [(0, l.depot.position), (1, rival.depot.position)] {
            c.military.posts.inbound.push(Reinforcement {
                side: 1,
                rank,
                destination,
                trip: Journey::new(at, VecDeque::from([at.adjacent(Direction::East)])),
            });
        }
        c.war(net, l, 2, &mut rng);
        assert!(c.military.posts.inbound.is_empty());
        assert_eq!(l.workers().count(), local);
        let army = &c.rivals[0].economy;
        assert_eq!(army.workers().count(), before + 2);
        for job in &Job::RANKS[..2] {
            assert!(army
                .workers()
                .any(|w| w.job == *job && w.node == at && w.duty == Duty::Returning));
        }
    })
}

#[test]
fn shared_destination_keeps_each_reinforcements_own_step() {
    let world = World::new(32, 32).unwrap();
    let at = Node { x: 0, y: 0 };
    let soldier = |dir: Direction, rank| Reinforcement {
        destination: at,
        side: 0,
        rank,
        trip: Journey::new(world.neighbour(at, dir.opposite()), VecDeque::from([at])),
    };
    let mut group = Posts::default();
    group.inbound.push(soldier(Direction::East, 0));
    let mut solo = group.clone();
    group.inbound.push(soldier(Direction::SouthEast, 1));
    for elapsed in 1..=16 {
        for r in group.inbound.iter_mut().chain(&mut solo.inbound) {
            assert!(!r.trip.walk(&world, REINFORCEMENT_TICKS));
        }
        let v = group.arrivals(&world).collect::<Vec<_>>();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0], solo.arrivals(&world).next().unwrap());
        for (n, _, _, m) in &v {
            assert_eq!(*n, at);
            assert_eq!(m.remaining, (16 - elapsed) * 16);
            assert_eq!(world.neighbour(m.from, m.direction), at);
        }
        assert_ne!(v[0].3.from, v[1].3.from);
    }
}

#[test]
fn capture_preserves_the_post_but_burns_lost_workplaces_on_both_maps() {
    super::tests::synthetic(|net, l, c| {
        let post = Node { x: 19, y: 14 };
        let site = Node { x: 19, y: 17 };
        let f = l
            .found_site(net, 0, post, BuildingKind::Guardhouse)
            .unwrap();
        let b = l.works.buildings.get_mut(&f).unwrap();
        b.stage = Stage::Ready;
        b.manned = true;
        c.borders(net, l);
        let gate = l
            .found_site(net, 0, site, BuildingKind::Woodcutter)
            .unwrap();
        l.works.buildings.get_mut(&gate).unwrap().stage = Stage::Ready;
        assert_eq!(net.queries().owner(site), Some(0));
        assert!(!c.lost_post(post));
        c.transfer_post(net, l, post, 0, 1, 2);
        c.borders(net, l);
        assert!(c.lost_post(post));
        assert_eq!(net.queries().owner(post), Some(1));
        assert_eq!(net.queries().object(post), 0x4000);
        assert!(l.building_at(post).is_none());
        assert!(c.rivals[0].economy.building_at(post).unwrap().staffed());
        assert!(l.building_at(site).is_none());
        assert_eq!(net.queries().object(site), 0xdc05);
        assert_eq!(c.rivals[0].topology.objects.get(&site), Some(&0xdc05));
        c.rivals[0].on_map(net, |view, _, _| {
            assert!(!view.queries().site(site).can_flag)
        });
        assert!(net.flag(gate).is_none());
    });
}

#[test]
fn threat_uses_continent_and_wrapped_distance_thresholds() {
    let mut w = World::new(80, 48).unwrap();
    let at = Node { x: 0, y: 0 };
    for (d, band) in [(17, 2), (18, 1), (23, 1), (24, 0)] {
        for x in [d, 80 - d] {
            assert_eq!(threat(&w, at, &[Node { x, y: 0 }]), band);
        }
    }
    w.plane_mut(Layer::Continent)[1] = 1;
    assert_eq!(
        threat(&w, at, &[Node { x: 1, y: 0 }, Node { x: 19, y: 0 }]),
        1
    );
}

#[test]
fn resident_and_reinforcements_share_promotion_defense_and_casualties() {
    super::tests::synthetic(|net, l, c| {
        let at = Node { x: 19, y: 14 };
        let f = l.found_site(net, 0, at, BuildingKind::Fortress).unwrap();
        let id = l
            .new_worker(
                l.depot.flag,
                at,
                Job::Officer,
                Direction::NorthWest,
                Duty::Workplace(f, Task::Inside),
            )
            .id;
        let post = l.works.buildings.get_mut(&f).unwrap();
        post.stage = Stage::Ready;
        post.manned = true;
        post.assigned = Some(id);
        post.stock[Material::Coin as usize] = 1;
        post.training = 21;
        l.works.garrisons.insert(f);
        l.works.vacant.remove(&f);
        c.military.posts.ranks.insert(at, vec![0, 2, 0]);
        let inside =
            |l: &Logistics, c: &Campaign| l.garrison_inside(l.building(f).unwrap(), Some(c));
        assert_eq!(inside(l, c), 4);
        l.promote_garrisons(&mut c.military.posts.ranks, |_| None);
        assert_eq!(inside(l, c), 4);
        assert_eq!(
            l.stationed(l.building(f).unwrap(), c.ranks(at)),
            [1, 1, 0, 1, 1]
        );
        assert_eq!(c.defender(l, 0, at), Some(4));
        c.casualty(l, 0, at, 4);
        assert!(!l.workers.contains_key(&id));
        assert!(l.building(f).unwrap().staffed());
        assert_eq!(inside(l, c), 3);
        assert_eq!(c.defender(l, 0, at), Some(3));
        l.manage(0, Manage::Military(1, false));
        assert_eq!(c.defender(l, 0, at), Some(0));
        c.casualty(l, 0, at, 0);
        assert_eq!(
            l.stationed(l.building(f).unwrap(), c.ranks(at)),
            [0, 1, 0, 1, 0]
        );
        assert_eq!(c.casualties(0), Some(2));
        assert_eq!(inside(l, c), 2);
    })
}

#[test]
fn territorial_flags_follow_the_same_enemies_as_occupation() {
    super::tests::synthetic(|net, l, c| {
        let at = Node { x: 19, y: 14 };
        let f = l.found_site(net, 0, at, BuildingKind::Fortress).unwrap();
        let post = l.works.buildings.get_mut(&f).unwrap();
        post.stage = Stage::Ready;
        post.manned = true;
        c.borders(net, l);
        for (x, band) in [(34, 2), (39, 1), (44, 0), (34, 2)] {
            c.rivals[0].economy.depot.position = Node { x, y: 14 };
            assert_eq!(c.flag_bands(net.base.world, l)(at), band);
        }
        c.defeated = 2;
        assert_eq!(c.flag_bands(net.base.world, l)(at), 0);
    })
}

#[test]
fn three_sides_share_a_single_footprint_across_recapture_and_fire() {
    use Direction::*;
    super::tests::settlements([12, 34, 53], |net, l, c| {
        let at = Node { x: 18, y: 14 };
        let f = l.found_site(net, 0, at, BuildingKind::Fortress).unwrap();
        let gate = net.flag(f).unwrap().position;
        let b = l.works.buildings.get_mut(&f).unwrap();
        b.stage = Stage::Ready;
        b.stock[Material::Coin as usize] = 2;
        b.manned = true;
        l.works.index(f);
        assert!(l.manage(0, Manage::Coins(f, false)));
        l.edit(net, 0, Edit::Begin(l.depot.flag, Kind::Land))
            .unwrap();
        for _ in 0..6 {
            l.edit(net, 0, Edit::Step(East)).unwrap();
        }
        l.edit(net, 0, Edit::Begin(l.depot.flag, Kind::Land))
            .unwrap();
        for _ in 0..3 {
            l.edit(net, 0, Edit::Step(West)).unwrap();
        }
        l.edit(net, 0, Edit::Finish).unwrap();
        let other = net.flag(l.depot.flag).unwrap().exits[West as usize].unwrap();
        c.borders(net, l);
        for (old, new, rank) in [(0, 1, 3), (1, 0, 2), (0, 2, 4), (2, 0, 1)] {
            if let Some(dead) = c.defender(l, old, at) {
                c.casualty(l, old, at, dead);
            }
            c.transfer_post(net, l, at, old, new, rank);
            c.borders(net, l);
            assert!(net.road(other).is_some());
            assert!(net.flag(f).is_none());
            assert!(!l.manage(0, Manage::Coins(f, true)));
            assert_eq!(c.builder(at, new), 0);
            assert_eq!(c.defender(l, new, at), Some(rank));
            let holder = std::iter::once(&*l)
                .chain(c.opponents())
                .nth(new as usize)
                .unwrap();
            assert_eq!(
                holder.garrison_inside(holder.building_at(at).unwrap(), Some(c)),
                1
            );
            assert_eq!(net.queries().owner(at), Some(new));
            let verify = |view: &mut Network, army: &mut Logistics| {
                let p = army.depot.owner;
                assert_eq!(view.queries().object(at), 0x4000);
                assert_eq!(view.queries().flag(gate).unwrap().owner, new);
                assert_eq!(view.flag_at(gate).is_some(), p == new);
                assert!(army.military_near(view, view.base.world.neighbour(at, East)));
                for n in [
                    at,
                    gate,
                    view.base.world.neighbour(at, NorthWest),
                    view.base.world.neighbour(at, West),
                    view.base.world.neighbour(at, NorthEast),
                ] {
                    let site = view.queries().site(n);
                    assert!(
                        site.road_blocked
                            && !site.can_flag
                            && !site.allows(crate::world::Size::Small)
                    );
                    assert!(army
                        .found_site(view, p, n, BuildingKind::Woodcutter)
                        .is_err());
                    assert!(army.edit(view, p, Edit::Place(n)).is_err());
                }
                assert_eq!(army.building_at(at).is_some(), new == p);
                if let Some(b) = army.building_at(at) {
                    assert!(view.flag(b.flag).unwrap().exits.iter().all(Option::is_none));
                    assert_eq!(b.stock[Material::Coin as usize], 2);
                    assert_eq!(b.inbound, [0; 31]);
                    assert!(!army.management().coins(b.flag));
                    let entrance = b.flag;
                    army.edit(view, p, Edit::Begin(entrance, Kind::Land))
                        .unwrap();
                    assert!(army.edit(view, p, Edit::Step(NorthWest)).is_err());
                    army.edit(view, p, Edit::Cancel).unwrap();
                }
            };
            verify(net, l);
            for r in &mut c.rivals {
                r.on_map(net, |v, s, _| verify(v, s));
            }
        }
        let id = l.building_at(at).unwrap().flag;
        assert!(c.can_demolish(at) && l.demolish(net, 0, at));
        c.removed(net, l, at, id);
        assert_eq!(l.demolition_losses()[Material::Coin as usize], 2);
        assert!(c.domain.captured.is_empty() && c.combat.builders.is_empty());
        for tick in 1..=2400 {
            if crate::world::Remains::read(net.queries().object(at)).is_some() {
                assert!(net.queries().site(at).road_blocked);
                assert!(l.plan_site(net, 0, at, BuildingKind::Woodcutter).is_err());
            }
            l.tick = tick;
            l.decay(net);
            for r in &mut c.rivals {
                r.on_map(net, |v, s, _| {
                    s.tick = tick;
                    s.decay(v);
                });
            }
        }
        assert_eq!(net.queries().object(at), 0);
        assert!(net.queries().site(at).allows(crate::world::Size::Small));
    });
}

#[test]
fn reconnected_post_buys_coins_and_reinforces_from_the_new_owner() {
    super::tests::synthetic(|net, l, c| {
        let at = Node { x: 18, y: 14 };
        let f = l.found_site(net, 0, at, BuildingKind::Guardhouse).unwrap();
        let b = l.works.buildings.get_mut(&f).unwrap();
        b.stage = Stage::Ready;
        b.manned = true;
        c.borders(net, l);
        c.transfer_post(net, l, at, 0, 1, 3);
        c.borders(net, l);
        c.casualty(l, 1, at, 3);
        c.transfer_post(net, l, at, 1, 0, 0);
        c.borders(net, l);
        let id = l.building_at(at).unwrap().flag;
        assert_ne!(id, f);
        l.depot.stock.workers[Job::Helper as usize] = 6;
        l.depot.stock.workers[Job::Private as usize] = 3;
        let coin = Material::Coin as usize;
        l.depot.stock.wares[coin] = 4;
        assert!(!l.management().coins(id));
        l.edit(net, 0, Edit::Begin(l.depot.flag, Kind::Land))
            .unwrap();
        for _ in 0..6 {
            l.edit(net, 0, Edit::Step(Direction::East)).unwrap();
        }
        assert!(net
            .route(l.depot.flag, id, Mode::Walk)
            .unwrap()
            .route
            .is_some());
        let mut rng = GameplayRng::new(1);
        let mut carried = false;
        for tick in 1..=6500 {
            if tick == 500 {
                assert_eq!(l.depot.stock.wares[coin], 4);
                assert!(l.manage(0, Manage::Coins(id, true)));
            }
            let frame = tick as u16;
            l.advance_home(net, tick, frame, &mut rng, Some(c.posts()));
            c.advance(net, l, tick, frame, &mut rng);
            carried |= l.wares().any(|(_, v)| {
                v.material == Material::Coin && matches!(v.location, Location::Carried(_))
            });
        }
        assert!(carried && l.production_stats().promotions > 0);
        assert_eq!(
            l.garrison_inside(l.building(id).unwrap(), Some(c)),
            1 + c.reserves(at)
        );
        assert!(c.reserves(at) > 0);
        assert_eq!(
            u64::from(l.depot.stock.wares[coin])
                + u64::from(l.building(id).unwrap().stock[coin])
                + l.production_stats().used[coin]
                + l.wares()
                    .filter(
                        |(_, v)| v.material == Material::Coin && v.location != Location::Reserved
                    )
                    .count() as u64,
            4
        );
    })
}

#[cfg(test)]
fn enemy_fortress(test: impl FnOnce(&mut Network, &mut Logistics, &mut Campaign, Node, Node)) {
    super::tests::synthetic(|net, l, c| {
        let target = Node { x: 19, y: 14 };
        let fort = Node { x: 27, y: 14 };
        let f = l
            .found_site(net, 0, target, BuildingKind::Guardhouse)
            .unwrap();
        let post = l.works.buildings.get_mut(&f).unwrap();
        post.stage = Stage::Ready;
        post.manned = true;
        l.works.garrisons.insert(f);
        c.rivals[0].on_map(net, |view, army, _| {
            let f = army
                .found_site(view, 1, fort, BuildingKind::Fortress)
                .unwrap();
            let id = army
                .new_worker(
                    army.depot.flag,
                    fort,
                    Job::Private,
                    Direction::NorthWest,
                    Duty::Workplace(f, Task::Inside),
                )
                .id;
            let post = army.works.buildings.get_mut(&f).unwrap();
            post.stage = Stage::Ready;
            post.manned = true;
            post.home = true;
            post.assigned = Some(id);
            army.works.garrisons.insert(f);
            army.works.vacant.remove(&f);
            army.works.index(f);
            for _ in 0..2 {
                army.manage(1, Manage::Military(3, true));
            }
        });
        c.military.posts.ranks.insert(fort, vec![0; 8]);
        c.borders(net, l);
        test(net, l, c, fort, target);
    });
}

#[test]
fn enemy_fortress_counts_only_soldiers_left_inside_after_a_sortie() {
    enemy_fortress(|net, l, c, fort, target| {
        let inside = |c: &Campaign| {
            let army = &c.rivals[0].economy;
            army.garrison_inside(army.building_at(fort).unwrap(), Some(c))
        };
        assert_eq!(inside(c), 9);
        c.send(net, l, Issuer::Fixture(1), target, 7, true).unwrap();
        assert_eq!(c.launch(net, l, 1, target), Err("Already under attack"));
        assert_eq!(c.armies().len(), 7);
        assert_eq!(inside(c), 2);
    })
}

#[test]
#[ignore = "requires German Gold game files"]
fn explored_enemy_pennants_show_depletion_without_exposing_rank() {
    use crate::{
        assets::{FlagSprites, Graphics, Workers},
        render::{Camera, Renderer, Resolution},
        sim::replay::Replay,
    };
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let gfx = Graphics::load(&root, 0).unwrap();
    let flags = FlagSprites::load(&root, 0).unwrap();
    let art = Workers::load(&root, &gfx, &flags).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    enemy_fortress(|net, l, c, fort, target| {
        let army = &mut c.rivals[0].economy;
        army.works.scripts = stock.scripts.clone();
        let b = army.building_at(fort).unwrap();
        let id = b.assigned.unwrap();
        let flag = b.flag;
        let (dx, dy) = art.sites[art.national(&flags, c.cast(1)).nation]
            [BuildingKind::Fortress as usize]
            .pennant;
        let snap = |l: &Logistics, c: &Campaign, size: Resolution| {
            let run = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 1234)
                .with_test_campaign(c.clone());
            let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
            let cam = Camera::at_site(run.world(), run.network(), fort);
            let before = run.checkpoint();
            let pixels = scene.draw_settlement(cam, 0, &run, &flags, &art);
            assert!(run.checkpoint() == before);
            let (x, y) = size.center();
            let w = size.size().0;
            (y + dy - 6..y + dy + 14)
                .flat_map(|row| {
                    let left = row as usize * w + (x + dx - 3) as usize;
                    pixels[left..left + 17].iter().copied()
                })
                .collect::<Vec<_>>()
        };
        let size = Resolution::VGA;
        c.domain
            .reveal(net, fields::nearby(net.base.world, fort, 10));
        c.domain.seen.remove(&fort);
        let hidden = snap(l, c, size);
        c.domain.reveal(net, [fort]);
        let full = snap(l, c, size);
        assert_ne!(hidden, full);
        assert_eq!(snap(l, c, Resolution::ALL[3]), full);
        c.rivals[0].economy.workers.get_mut(&id).unwrap().job = Job::General;
        c.military.posts.ranks.get_mut(&fort).unwrap().fill(4);
        assert_eq!(snap(l, c, size), full);
        assert!(c.rivals[0].economy.manage(1, Manage::Coins(flag, false)));
        assert_eq!(snap(l, c, size), full);
        let mut ally = c.clone();
        Arc::make_mut(&mut ally.spec).actors[0].allies |= 2;
        assert!(ally.allied(0, 1));
        assert_eq!(snap(l, &ally, size), full);
        c.send(net, l, Issuer::Fixture(1), target, 7, true).unwrap();
        let depleted = snap(l, c, size);
        assert_ne!(depleted, full);
        let owner_pixels = |pixels: &[u32]| {
            pixels
                .iter()
                .filter(|v| gfx.palette[132..136].contains(v))
                .count()
        };
        assert!(owner_pixels(&full) > owner_pixels(&depleted) && owner_pixels(&depleted) > 0);
        c.domain.seen.remove(&fort);
        assert_eq!(snap(l, c, size), hidden);
    });
}

#[cfg(test)]
mod evacuation_tests;

#[cfg(test)]
mod occupation_tests;

#[cfg(test)]
mod border_tests;
