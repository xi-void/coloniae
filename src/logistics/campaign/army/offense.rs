//! Evaluate one opening column. The approved marches go directly to the
//! ordinary dispatcher. No pending plan, follow-up orders or private RNG.
use super::*;
use std::cmp::Reverse;

const MAX_TARGETS: usize = 20;
const MAX_PATHS: usize = 6;

struct Front<'a, 'w> {
    campaign: &'a Campaign,
    net: &'a Network<'w>,
    home: &'a Logistics,
    army: &'a Logistics,
    policy: Option<&'a ComputerPolicy>,
}

struct Proposal {
    target: Node,
    owner: u8,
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
        for &at in c.domain.origins.keys().filter(|&&n| self.seen(n)) {
            let owner = c.domain.origins[&at].0;
            if !c.can_plan_against(side, owner) {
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

    fn sources(&self, target: Node) -> Vec<(i32, Node, usize)> {
        let w = self.net.base.world;
        let mut sources = Vec::new();
        for f in &self.army.works.garrisons {
            let post = &self.army.works.buildings[f];
            let at = post.position;
            if !post.staffed()
                || self.campaign.armies().iter().any(|b| b.target == at)
                || self.net.queries().owner(at) != Some(self.army.depot.owner)
                || w.get(Layer::Continent, at) != w.get(Layer::Continent, target)
            {
                continue;
            }
            let range = distance(w, at, target);
            let inside = self.army.garrison_inside(post, Some(self.campaign));
            let guard = usize::from(post.kind.garrison()).div_ceil(3);
            let count = available(inside, range, self.army.management().military(3))
                .min(inside.saturating_sub(guard));
            if count > 0 {
                sources.push((range, at, count));
            }
        }
        sources.sort_unstable();
        sources.truncate(MAX_PATHS);
        sources
    }

    fn plan(&self, round: u64, rng: &mut GameplayRng) -> Option<(Column, u8)> {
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
        for &(at, owner, kind, flags) in targets.iter().cycle().skip(first).take(limit) {
            if !self.seen(w.neighbour(at, Direction::SouthEast)) {
                continue;
            }
            let sources = self.sources(at);
            let Some(&(near, _, _)) = sources.first() else {
                continue;
            };
            let (minimum, resistance) = if let Some(k) = kind {
                let risk = if flags == 4 {
                    (usize::from(k.garrison()) - flags) / 2
                } else {
                    0
                };
                let mut estimate = flags + risk;
                let mut floor = 2;
                if let Some(p) = self.policy {
                    let pressure = u8::from(near < 24) + u8::from(near < 18);
                    if pressure < p.min_threat || rng.draw() % 101 > u16::from(p.attack_chance) {
                        continue;
                    }
                    let adjust = p.bonus[k as usize - BuildingKind::Barracks as usize];
                    estimate = estimate.saturating_add_signed(isize::from(adjust)).max(1);
                    floor = floor.max(usize::from(p.min_attackers));
                }
                (floor.max(estimate + 1), estimate)
            } else {
                (
                    self.policy.map_or(4, |p| usize::from(p.hq_min).max(4)),
                    flags,
                )
            };
            let force = sources.iter().map(|s| s.2).sum::<usize>().min(cap);
            if force < minimum
                || self
                    .campaign
                    .march_target(self.net, self.home, Issuer::Computer(side), at, |n| {
                        self.seen(n)
                    })
                    .is_err()
            {
                continue;
            }
            let radius = i32::from(self.campaign.domain.origins[&at].1);
            let priority = if kind.is_none() {
                200
            } else if self.campaign.builder(at, owner) == side {
                self.policy.map_or(80, |p| i32::from(p.own_bonus))
            } else {
                0
            };
            let score = self.value(at, owner)
                + priority
                + radius * 6
                + 12 * (force as i32 - resistance as i32)
                - near * 4;
            choices.push(Proposal {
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
                ));
            }
        }
        None
    }
}

impl Campaign {
    pub(super) fn settlement<'a>(&'a self, home: &'a Logistics, side: u8) -> &'a Logistics {
        if side == 0 {
            home
        } else {
            &self.rivals[usize::from(side) - 1].economy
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
        let policy = self.spec.actors[usize::from(side)].computer.as_ref();
        let front = Front {
            campaign: self,
            net,
            home,
            army: self.settlement(home, side),
            policy,
        };
        if let Some((column, count)) = front.plan(home.tick / 40 + 1, rng) {
            let strong = policy.is_none_or(|p| rng.draw() % 101 < u16::from(p.strong_chance));
            self.dispatch(home, Issuer::Computer(side), column, count, strong)
                .expect("validated offensive column");
        }
    }
}

#[cfg(test)]
mod tests;
