//! Evaluate a single opening or supporting column per due review.
use super::*;
use std::cmp::Reverse;
mod counter;
mod sustain;
use sustain::Attack;
pub(crate) use sustain::Offensives;

pub(super) const GENERAL: u8 = Job::General as u8 - Job::Private as u8;

const MAX_TARGETS: usize = 20;
const MAX_PATHS: usize = 6;

struct Front<'a, 'w> {
    campaign: &'a Campaign,
    net: &'a Network<'w>,
    home: &'a Logistics,
    army: &'a Logistics,
    policy: Option<&'a ComputerPolicy>,
}

struct Source {
    at: Node,
    inside: usize,
    spare: usize,
    generals: usize,
}

struct Proposal {
    target: Node,
    owner: u8,
    record: Attack,
    score: i32,
    minimum: usize,
    sources: Vec<(i32, Node, usize)>,
}

impl Front<'_, '_> {
    fn seen(&self, n: Node) -> bool {
        if self.army.depot.owner == 0 {
            self.campaign.seen(n)
        } else {
            self.campaign.open_world() || self.army.scout_seen(self.net.base.world, n)
        }
    }

    // Only locations already disclosed by the viewer's map enter the
    // rotation, including its length. HQs have no readable roster.
    fn targets(&self, posts: bool, hq: bool) -> Vec<(Node, u8, Option<BuildingKind>, usize)> {
        let c = self.campaign;
        let side = self.army.depot.owner;
        let mut targets = Vec::new();
        for (&at, &(owner, _)) in &c.domain.origins {
            if !self.seen(at) || !c.can_plan_against(side, owner) {
                continue;
            }
            let victim = c.settlement(self.home, owner);
            if victim.has_headquarters() && victim.depot.position == at {
                if hq {
                    targets.push((at, owner, None, 4));
                }
            } else if posts {
                if let Some(b) = victim.building_at(at).filter(|b| b.kind.garrison() > 0) {
                    let pennants = victim.garrison_inside(b, Some(c)).min(4);
                    if pennants != 0 {
                        targets.push((at, owner, Some(b.kind), pennants));
                    }
                }
            }
        }
        targets
    }

    // The victim's exposed assets and roads are proxies for disruption.
    // Material stocks, actual shipments and underground layers are private.
    fn value(&self, target: Node, owner: u8) -> i32 {
        use BuildingKind::*;
        let victim = self.campaign.settlement(self.home, owner);
        let q = self.net.queries();
        let mut score = 0;
        for n in fields::nearby(self.net.base.world, target, 6) {
            if !self.seen(n) || q.owner(n) != Some(owner) {
                continue;
            }
            score += 1;
            if q.has_road(n) {
                score += if q.flag(n).is_some() { 6 } else { 2 };
            }
            let (index, built) = if victim.has_headquarters() && n == victim.depot.position {
                (9, true)
            } else if let Some(b) = victim.building_at(n) {
                let index = match b.kind {
                    Catapult => 0,
                    GoldMine => 1,
                    Mint => 2,
                    IronMine => 3,
                    CoalMine => 4,
                    Armory => 5,
                    Metalworks => 6,
                    Smelter => 7,
                    Storehouse | Harbor => 8,
                    _ => 10,
                };
                (index, b.stage == Stage::Ready)
            } else {
                continue;
            };
            let weight = self.policy.map_or(
                match index {
                    8 | 9 => 80,
                    10 => 10,
                    _ => 40,
                },
                |p| i32::from(p.values[index]),
            );
            score += if built { weight } else { weight / 2 };
        }
        score
    }

    // Presence, defensive commitments and rank counts are invariant
    // while comparing targets. Keep the range adjustment per target.
    fn ready_posts(&self) -> Vec<Source> {
        let mut posts = Vec::new();
        for f in &self.army.works.garrisons {
            let post = &self.army.works.buildings[f];
            let at = post.position;
            if !post.staffed()
                || self.campaign.armies().iter().any(|b| b.target == at)
                || self.net.queries().owner(at) != Some(self.army.depot.owner)
            {
                continue;
            }
            let inside = self.army.garrison_inside(post, Some(self.campaign));
            let guard = usize::from(post.kind.garrison()).div_ceil(3);
            if inside > guard && inside > 1 {
                posts.push(Source {
                    at,
                    inside,
                    spare: inside - guard,
                    generals: self.campaign.sortie_generals(self.army, post),
                });
            }
        }
        posts
    }

    fn sources(&self, posts: &[Source], target: Node) -> (Vec<(i32, Node, usize)>, i32, usize) {
        let mut quota = 0;
        let mut closest = i32::MAX;
        let w = self.net.base.world;
        let continent = w.get(Layer::Continent, target);
        let mut sources = Vec::new();
        for &Source {
            at,
            inside,
            spare,
            generals,
        } in posts
        {
            if w.get(Layer::Continent, at) != continent {
                continue;
            }
            let range = distance(w, at, target);
            let count = available(inside, range, self.army.management().military(3)).min(spare);
            if count == 0 {
                continue;
            }
            closest = closest.min(range);
            quota += count;
            let count = count.min(generals);
            if count > 0 {
                sources.push((range, at, count));
            }
        }
        sources.sort_unstable();
        sources.truncate(MAX_PATHS);
        (sources, closest, quota)
    }

    fn roads(&self) -> &Topology {
        let side = self.army.depot.owner;
        if side == 0 {
            &self.net.state
        } else {
            &self.campaign.rivals[usize::from(side) - 1].topology
        }
    }

    // Give trained soldiers an opening in a full frontier using one
    // ordinary occupation step. The regular review withdraws the weakest
    // and later requests a physical replacement through the warehouse.
    fn rotate(&self, round: u64) -> bool {
        let side = self.army.depot.owner;
        if !round.is_multiple_of(72)
            || !self.army.management().prefer_strong()
            || self
                .campaign
                .armies()
                .iter()
                .any(|b| b.defender == side || b.attacker == side)
            || self.campaign.posts().travelling(side).next().is_some()
            || self.consolidating()
        {
            return false;
        }
        let roads = self.roads();
        let trained = self
            .army
            .depots()
            .filter(|d| d.stock.workers[Job::General as usize] > 0)
            .map(|d| roads.walk_component(d.flag))
            .collect::<BTreeSet<_>>();
        if trained.is_empty() {
            return false;
        }
        let targets = self.targets(true, true);
        let w = self.net.base.world;
        self.army.works.garrisons.iter().any(|f| {
            let post = &self.army.works.buildings[f];
            let capacity = usize::from(post.kind.garrison());
            trained.contains(&roads.walk_component(*f))
                && self.army.garrison_inside(post, Some(self.campaign)) == capacity
                && self.campaign.sortie_generals(self.army, post) < capacity / 2
                && targets.iter().take(MAX_TARGETS).any(|&(n, ..)| {
                    distance(w, post.position, n) < 18
                        && w.get(Layer::Continent, post.position) == w.get(Layer::Continent, n)
                })
        })
    }

    fn plan(&self, round: u64, rng: &mut GameplayRng) -> Option<(Column, u8, Attack)> {
        let side = self.army.depot.owner;
        let period = self.policy.map_or(1, |p| u64::from(p.attack_tick));
        let posts = round.is_multiple_of(period);
        let hq = self.policy.is_none_or(|p| {
            let interval = u64::from(p.hq_tick);
            round.is_multiple_of(interval)
                && (self.campaign.is_free() || (round / interval).is_multiple_of(7))
        });
        if !posts && !hq {
            return None;
        }
        let targets = self.targets(posts, hq);
        if targets.is_empty() {
            return None;
        }
        let limit = self
            .policy
            .map_or(MAX_TARGETS, |p| usize::from(p.attack_tries))
            .min(MAX_TARGETS)
            .min(targets.len());
        let first = ((round / period) as usize).wrapping_mul(limit) % targets.len();
        let cap = self.policy.map_or(12, |p| usize::from(p.max_soldiers));
        let w = self.net.base.world;
        let mut choices = Vec::new();
        let consolidating = self.consolidating();
        let mut engaged = BTreeMap::new();
        for b in self.campaign.armies() {
            if b.attacker == side && self.campaign.domain.captured.get(&b.target) != Some(&side) {
                *engaged.entry((b.target, b.defender)).or_insert(0usize) += 1;
            }
        }
        let mut ready = None;
        for &(at, owner, kind, flags) in targets.iter().cycle().skip(first).take(limit) {
            if !self.seen(w.neighbour(at, Direction::SouthEast)) {
                continue;
            }
            let live = engaged.get(&(at, owner)).copied().unwrap_or_default();
            let support = live > 0;
            let record = self.assessment(at, owner, flags, support);
            if !support
                && ((consolidating && (!self.campaign.is_free() || !record.dominant()))
                    || engaged.len() >= 2
                    || (!engaged.is_empty() && !record.dominant()))
            {
                continue;
            }
            let (sources, closest, quota) =
                self.sources(ready.get_or_insert_with(|| self.ready_posts()), at);
            let force = sources.iter().map(|s| s.2).sum::<usize>().min(cap);
            let near = sources.first().map_or(closest, |s| s.0);
            let (floor, resistance) = if let Some(k) = kind {
                let risk = if flags == 4 {
                    (usize::from(k.garrison()) - flags) / 2
                } else {
                    0
                };
                let mut estimate = flags + risk;
                let mut floor = 2;
                if let Some(p) = self.policy {
                    let pressure = u8::from(near < 24) + u8::from(near < 18);
                    if pressure < p.min_threat {
                        continue;
                    }
                    let adjust = p.bonus[k as usize - BuildingKind::Barracks as usize];
                    estimate = estimate.saturating_add_signed(isize::from(adjust)).max(1);
                    floor = floor.max(usize::from(p.min_attackers));
                }
                (floor, estimate)
            } else {
                (
                    self.policy.map_or(4, |p| usize::from(p.hq_min).max(4)),
                    flags,
                )
            };
            let recapture = self.campaign.builder(at, owner) == side;
            let Some(mut minimum) = record.requirement(
                &self.campaign.offensives,
                floor,
                resistance,
                recapture,
                live,
                self.campaign.is_free() && kind.is_some(),
            ) else {
                continue;
            };
            if quota.min(cap) < minimum {
                continue;
            }
            // The frontier check can visit an entire influence disk.
            // Only pay for it when a column could meet this requirement.
            let issuer = if support {
                Issuer::Reinforcement(side)
            } else {
                Issuer::Computer(side)
            };
            if self
                .campaign
                .march_target(self.net, self.home, issuer, at, |n| self.seen(n))
                .is_err()
            {
                continue;
            }
            let radius = self.campaign.domain.origins[&at].1;
            let counter = if !support && kind.is_some() && force >= minimum {
                self.counter_siege(at, owner, radius)
            } else {
                counter::Counter::default()
            };
            if !support && consolidating && !counter.relief {
                continue;
            }
            if counter.risk > 0 && counter.priority < counter.risk {
                minimum = minimum.max(self.retry_force(at, owner, flags));
            }
            #[cfg(test)]
            evaluation::event(
                side,
                self.home.tick,
                if force < minimum {
                    "short_generals"
                } else {
                    "ready_column"
                },
                at,
                force,
            );
            #[cfg(test)]
            if evaluation::siege_trace() {
                evaluation::event(side, self.home.tick, "required", at, minimum);
            }
            if force < minimum
                || (kind.is_some()
                    && self
                        .policy
                        .is_some_and(|p| rng.draw() % 101 > u16::from(p.attack_chance)))
            {
                continue;
            }
            let radius = i32::from(radius);
            let priority = if kind.is_none() {
                200
            } else if recapture {
                self.policy.map_or(80, |p| i32::from(p.own_bonus))
            } else {
                0
            };
            let exposed = flags <= 2
                && self.campaign.is_free()
                && self.army.buildings().any(|b| {
                    b.kind == BuildingKind::Catapult
                        && b.staffed()
                        && self.army.management().producing(b.flag)
                        && distance(w, b.position, at) <= CATAPULT_RANGE as i32
                });
            let risk = counter.risk;
            let exploit =
                !support && self.campaign.is_free() && flags <= 2 && self.breach(at, owner);
            let score = self.value(at, owner) - risk
                + counter.priority
                + if exploit { 40 } else { 0 }
                + if exposed { 80 } else { 0 }
                + if support { 160 } else { 0 }
                + record.advantage()
                + priority
                + radius * 6
                + 12 * (force as i32 - resistance as i32)
                - near * 4;
            #[cfg(test)]
            if evaluation::siege_trace() {
                evaluation::event(
                    side,
                    self.home.tick,
                    &format!("choice:{flags}:{force}:{risk}"),
                    at,
                    score.max(0) as usize,
                );
            }
            choices.push(Proposal {
                record,
                target: at,
                owner,
                score,
                minimum,
                sources,
            });
        }
        choices.sort_by_key(|p| Reverse(p.score));
        let mut budget = MAX_PATHS;
        for p in choices {
            let mut routes = Vec::new();
            let mut force = 0;
            let gate = w.neighbour(p.target, Direction::SouthEast);
            for (_, origin, count) in p.sources {
                if budget == 0 || force >= cap {
                    break;
                }
                budget -= 1;
                let exit = w.neighbour(origin, Direction::SouthEast);
                if let Some(mut steps) =
                    field::path_avoiding(self.net, exit, gate, 84, false, |n| !self.seen(n))
                {
                    steps.push_front(exit);
                    routes.push((origin, count, steps));
                    force += count;
                }
            }
            if force >= p.minimum {
                let mut count = force.min(cap);
                if p.record.follow_up() {
                    count = count.min(p.minimum + 1);
                }
                // Campaign leaders retain the Gold variation in commitment.
                if !self.campaign.is_free() && self.policy.is_some() && count > p.minimum {
                    count = p.minimum + usize::from(rng.draw() % 101) * (count - p.minimum) / 100;
                }
                return Some((
                    Column {
                        target: p.target,
                        defender: p.owner,
                        routes,
                    },
                    count as u8,
                    p.record,
                ));
            }
        }
        None
    }
}

impl Campaign {
    pub(super) fn sortie_generals(&self, army: &Logistics, post: &Building) -> usize {
        let outside = self.combat.gate_defender(post.position);
        self.posts().inside(army, post, outside)[usize::from(GENERAL)]
    }

    pub(super) fn settlement<'a>(&'a self, home: &'a Logistics, side: u8) -> &'a Logistics {
        if side == 0 {
            home
        } else {
            &self.rivals[usize::from(side) - 1].economy
        }
    }

    pub(in crate::logistics::campaign) fn opposition(
        &self,
        net: &Network,
        home: &Logistics,
        side: u8,
    ) -> computer::Opposition {
        let mut view = computer::Opposition::default();
        if !self.is_free() {
            return view;
        }
        #[cfg(test)]
        let _cost = evaluation::siege_clock("observe");
        view.free = true;
        view.competitive = (0..self.spec.players() as u8).any(|p| self.can_plan_against(side, p));
        if !view.competitive {
            return view;
        }
        let army = self.settlement(home, side);
        let front = self.front(net, home, side);
        view.relief = front.relief_road();
        // A headquarters or harbor also projects territory, but the
        // automatic weapon can only target manned military posts.
        for (&at, &(owner, _)) in &self.domain.origins {
            if owner != side
                && front.seen(at)
                && (!self.can_plan_against(side, owner)
                    || self
                        .armies()
                        .iter()
                        .any(|b| b.attacker == side && b.target == at))
                && self
                    .settlement(home, owner)
                    .building_at(at)
                    .is_some_and(|b| b.kind.garrison() > 0)
            {
                view.avoid.push(at);
            }
        }
        let targets = front.targets(true, false);
        view.posts.extend(targets.iter().map(|&(at, ..)| (at, 0)));
        // Operating a gun needs the observed locations but no comparison
        // of assault columns. Skip the latter when we cannot add a site.
        if !view.needs_position(net.base.world, army) {
            return view;
        }
        let sources = front.ready_posts();
        let start = ((home.tick / 240) as usize).wrapping_mul(MAX_TARGETS) % targets.len();
        for offset in 0..MAX_TARGETS.min(targets.len()) {
            let i = (start + offset) % targets.len();
            let (at, _, kind, flags) = targets[i];
            let force = front
                .sources(&sources, at)
                .0
                .iter()
                .map(|s| s.2)
                .sum::<usize>();
            if force <= flags {
                let radius = kind
                    .expect("post observation excludes headquarters")
                    .radius();
                view.posts[i].1 = i32::from(radius) * 5 + (flags - force) as i32 * 8;
            }
        }
        view
    }

    fn front<'a, 'w>(
        &'a self,
        net: &'a Network<'w>,
        home: &'a Logistics,
        side: u8,
    ) -> Front<'a, 'w> {
        Front {
            campaign: self,
            net,
            home,
            army: self.settlement(home, side),
            policy: self.spec.actors[usize::from(side)].computer.as_ref(),
        }
    }

    pub(in crate::logistics::campaign) fn plan_attack(
        &mut self,
        net: &Network,
        home: &mut Logistics,
        side: u8,
        rng: &mut GameplayRng,
    ) {
        #[cfg(test)]
        let _evaluation = evaluation::decision(side, evaluation::Category::Attack);
        let round = home.tick / 40 + 1;
        let regroup = self.front(net, home, side).regroup(round);
        if regroup {
            self.adjust_military(home, side, 3, true);
        }
        let front = self.front(net, home, side);
        let policy = front.policy;
        let rotation = self.is_free() && policy.is_some_and(|p| p.mood[6] == 100);
        let restore = rotation && front.army.management().military(6) == 90;
        if let Some((column, count, record)) = front.plan(round, rng) {
            let issuer = if record.follow_up() {
                Issuer::Reinforcement(side)
            } else {
                Issuer::Computer(side)
            };
            let target = column.target;
            let hold_fire = self.is_free()
                && self
                    .settlement(home, column.defender)
                    .building_at(target)
                    .is_some_and(|b| b.kind.garrison() > 0);
            self.dispatch(home, issuer, column, count, true)
                .expect("validated offensive column");
            self.offensives.commit(record, count);
            // Do not demolish the post that the marching generals are
            // trying to capture. Stones already in flight remain physical.
            if hold_fire {
                let army = if side == 0 {
                    &mut *home
                } else {
                    &mut self.rivals[usize::from(side) - 1].economy
                };
                let stop: Vec<_> = army
                    .buildings()
                    .filter(|b| {
                        b.kind == BuildingKind::Catapult
                            && b.stage == Stage::Ready
                            && army.management().producing(b.flag)
                            && distance(net.base.world, b.position, target) <= CATAPULT_RANGE as i32
                    })
                    .map(|b| b.flag)
                    .collect();
                #[cfg(test)]
                if !stop.is_empty() {
                    evaluation::event(side, army.tick, "siege_assault", target, usize::from(count));
                }
                for f in stop {
                    army.manage(side, Manage::Production(f, false));
                }
            }
        } else if rotation && !restore && front.rotate(round) {
            self.adjust_military(home, side, 6, false);
        }
        if regroup {
            self.adjust_military(home, side, 3, false);
        }
        if restore {
            self.adjust_military(home, side, 6, true);
        }
    }

    fn adjust_military(&mut self, home: &mut Logistics, side: u8, setting: u8, up: bool) {
        let army = if side == 0 {
            home
        } else {
            &mut self.rivals[usize::from(side) - 1].economy
        };
        army.manage(side, Manage::Military(setting, up));
    }
}

#[cfg(test)]
mod tests;
