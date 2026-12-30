//! Only a worker can read the underground map. A survey proposal is
//! based on owned mountain terrain. A foundation requires a report.
use super::*;
use std::cmp::Reverse;
use territory::distance;

const LINKS: usize = 3;
// Up to eleven rings, a two-ring catchment and at most three land links.
#[cfg(test)]
pub(super) const MAX_VISITS: usize = 396 * (1 + 19) + LINKS * 817;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Finding {
    mine: BuildingKind,
    strength: u8,
    tick: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Prospect {
    // A lapsed order or a cut on the outward journey covers no ground.
    target: Option<Node>,
    covered: BTreeSet<Node>,
    finds: BTreeMap<Node, Finding>,
}

fn catchment(w: &World, n: Node) -> impl Iterator<Item = Node> + '_ {
    std::iter::once(n).chain(fields::nearby(w, n, 2))
}

impl Prospect {
    pub(in crate::logistics::campaign) fn valid(&self, w: &World, tick: u64) -> bool {
        let valid = |&n: &Node| w.wrap(n) == n;
        self.target.as_ref().is_none_or(valid)
            && self.covered.iter().all(valid)
            && self.finds.iter().all(|(n, f)| {
                valid(n) && f.mine.size() == Size::Mine && f.strength <= 2 && f.tick <= tick
            })
    }

    pub(in crate::logistics::campaign) fn arrive(&mut self, net: &Network, at: Node, owner: u8) {
        if self.target == Some(at) {
            // Remember search coverage even when all fifteen signs fade.
            // New territory adjoining the same flag remains eligible.
            let q = net.queries();
            self.covered.extend(
                catchment(net.base.world, at)
                    .filter(|&n| q.owner(n) == Some(owner) && q.terrain(n).mountain()),
            );
        }
    }

    // A real failed extraction proves there is no more of this material
    // anywhere in the mine's search disk. Other minerals stay on file.
    pub(in crate::logistics) fn depleted(&mut self, w: &World, at: Node, kind: BuildingKind) {
        for n in catchment(w, at) {
            if self.finds.get(&n).is_some_and(|f| f.mine == kind) {
                self.finds.remove(&n);
            }
        }
    }

    #[cfg(test)]
    pub(in crate::logistics::campaign) fn remember_for_test(&mut self, n: Node) {
        self.target = Some(n);
        self.report(n, 2, 2, 0);
        self.target = None;
    }

    pub(in crate::logistics::campaign) fn report(
        &mut self,
        n: Node,
        kind: u8,
        strength: u8,
        tick: u64,
    ) {
        if self.target.is_none() {
            return;
        }
        use BuildingKind::*;
        let mine = match kind {
            0 => IronMine,
            1 => GoldMine,
            2 => CoalMine,
            3 => GraniteMine,
            _ => {
                self.finds.remove(&n);
                return;
            }
        };
        self.finds.insert(
            n,
            Finding {
                mine,
                strength,
                tick,
            },
        );
    }
}

#[derive(Clone, Copy)]
struct Plot {
    at: Node,
    gate: Node,
    kind: BuildingKind,
}

fn rotate<T>(plots: &mut [T], budget: usize, pass: usize) {
    if plots.len() > budget {
        let tail = &mut plots[budget - 1..];
        tail.rotate_left(pass % tail.len());
    }
}

impl Planner {
    pub(super) fn mining(
        &mut self,
        net: &mut Network,
        l: &mut Logistics,
        service: &transport::Service,
        review: &production::Review,
        origin: FlagId,
        stores: usize,
    ) -> bool {
        if net.draft().is_some() {
            return false;
        }
        let busy = l.field_orders.iter().any(|&(_, j)| j == Job::Geologist)
            || l.expeditions().any(|w| w.job == Job::Geologist);
        if !busy {
            l.prospect.target = None;
        }
        let needs = review.mines(net, l);
        let Some(&first) = needs.first() else {
            return false;
        };
        let w = net.base.world;
        let owner = l.depot.owner;
        let local = |f| net.walk_component(f) == net.walk_component(origin);
        let search = !busy
            && l.depots()
                .any(|d| local(d.flag) && l.can_hire(d, Job::Geologist));
        // A geologist can work while builders are occupied. The survey
        // still needs a feasible future mine and ordinary flag access.
        let build = review.can_start_site();
        if !search && (!build || l.prospect.finds.is_empty()) {
            return false;
        }

        // Separate rotation from construction so even a mining-only
        // district without an ordinary project gets reviewed.
        let depot = l.store(origin).position;
        // The nine-ring district misses the outer claims of a tower or
        // fortress. Check those rings while reviewing the occupied post.
        let centers: Vec<_> = std::iter::once((depot, 9))
            .chain(
                l.buildings()
                    .filter(|b| {
                        b.kind.garrison() > 0
                            && b.staffed()
                            && b.stage == Stage::Ready
                            && local(b.flag)
                    })
                    .map(|b| (b.position, usize::from(b.kind.radius() - 1).max(9))),
            )
            .collect();
        let turn = (l.tick / 240) as usize / stores;
        let (anchor, radius) = centers[turn % centers.len()];
        let q = net.queries();
        let coal: Vec<_> = l
            .buildings()
            .filter(|b| {
                b.kind == BuildingKind::CoalMine && !b.exhausted && !transport::lost_gate(net, l, b)
            })
            .map(|b| b.position)
            .take(2)
            .collect();
        let mut mines = Vec::new();
        let mut surveys = Vec::new();
        #[cfg(test)]
        let mut audit = crate::profile::search("ai_mining", (owner, anchor));
        for at in fields::nearby(w, anchor, radius) {
            #[cfg(test)]
            if let Some(a) = &mut audit {
                a.nodes += 1;
            }
            if q.owner(at) != Some(owner) || !q.terrain(at).mountain() {
                continue;
            }
            let unseen = search && !l.prospect.covered.contains(&at);
            if !unseen && (!build || l.prospect.finds.is_empty()) {
                continue;
            }
            let Ok((_, gate, _)) = l.plan_site(net, owner, at, first) else {
                continue;
            };
            let mut weight = [0u16; 4];
            let mut reported = [false; 4];
            let mut area = 0;
            let mut nearby = None;
            for n in catchment(w, at) {
                #[cfg(test)]
                if let Some(a) = &mut audit {
                    a.nodes += 1;
                }
                let owned = q.owner(n) == Some(owner);
                // The worker searches two rings from a legal mine. A
                // border can move past an observed seam without changing
                // that reach. Prefer reports inside our territory.
                if let Some(f) = l.prospect.finds.get(&n) {
                    if let Some(i) = needs.iter().position(|&k| k == f.mine) {
                        reported[i] = true;
                        if owned {
                            weight[i] += 1 + u16::from(f.strength);
                        }
                    }
                }
                if unseen && owned {
                    area +=
                        usize::from(q.terrain(n).mountain() && !l.prospect.covered.contains(&n));
                    if nearby.is_none()
                        && net.flag_at(n).is_some_and(local)
                        && l.can_expedition(net, n, Job::Geologist).is_ok()
                    {
                        nearby = Some(n);
                    }
                }
            }
            let walk = distance(w, depot, gate);
            let reuse = net.flag_at(gate).is_some_and(local);
            for (i, &kind) in needs.iter().enumerate() {
                if kind == BuildingKind::CoalMine && coal.iter().any(|&p| distance(w, at, p) <= 2) {
                    continue;
                }
                if build && reported[i] {
                    mines.push((
                        (i, Reverse(weight[i]), !reuse, walk, at),
                        Plot { at, gate, kind },
                    ));
                }
            }
            if unseen {
                surveys.push((
                    (nearby.is_none(), Reverse(area), walk, at),
                    Plot {
                        at,
                        gate,
                        kind: first,
                    },
                    nearby,
                ));
            }
        }
        mines.sort_unstable_by_key(|x| x.0);
        surveys.sort_unstable_by_key(|x| x.0);
        // Keep the first choice, rotate a fallback, and always leave
        // a chance to survey if known sites prove inaccessible.
        let pass = turn / centers.len();
        let limit = LINKS - usize::from(!surveys.is_empty());
        rotate(&mut mines, limit, pass);
        let mut attempts = 0;
        for (_, plot) in mines.into_iter().take(limit) {
            attempts += 1;
            if self.open(net, l, service, origin, plot, false) {
                return true;
            }
        }
        rotate(&mut surveys, LINKS - attempts, pass);
        for (_, plot, nearby) in surveys {
            let at = if let Some(n) = nearby {
                n
            } else {
                if attempts == LINKS {
                    break;
                }
                attempts += 1;
                if !self.open(net, l, service, origin, plot, true) {
                    continue;
                }
                plot.gate
            };
            // Same action as the ordinary flag button. Dispatch will
            // recheck hiring, route, stock and the actual warehouse door.
            if l.can_expedition(net, at, Job::Geologist).is_ok()
                && l.expedition(net, at, Job::Geologist).is_ok()
            {
                l.prospect.target = Some(at);
                #[cfg(test)]
                evaluation::event(owner, l.tick, "survey", at, 0);
                return true;
            }
        }
        false
    }

    fn open(
        &mut self,
        net: &mut Network,
        l: &mut Logistics,
        service: &transport::Service,
        origin: FlagId,
        plot: Plot,
        survey: bool,
    ) -> bool {
        let Plot { at, gate, kind } = plot;
        let owner = l.depot.owner;
        let local = |f| net.walk_component(f) == net.walk_component(origin);
        let split = net
            .road_at(gate)
            .and_then(|r| net.road(r))
            .is_some_and(|s| s.kind == Kind::Land && local(s.from));
        if !survey && (net.flag_at(gate).is_some_and(local) || split) {
            if (split && service.spare(net, origin) == 0)
                || l.found_site(net, owner, at, kind).is_err()
            {
                return false;
            }
            #[cfg(test)]
            evaluation::placed(l, at, kind, 0);
            return true;
        }
        if service.spare(net, origin) == 0 {
            return false;
        }
        if split {
            return l.edit(net, owner, Edit::Place(gate)).is_ok();
        }
        let Some((id, path)) = self.roads.access(net, l, service, gate, at) else {
            return false;
        };
        if !local(id) {
            return false;
        }
        let mut view = Network {
            base: net.base,
            state: net.state.clone(),
        };
        let mut trial = l.clone();
        let place = |v: &mut Network, side: &mut Logistics| {
            if survey {
                let Change::Placed(f) = side.edit(v, owner, Edit::Place(gate)).ok()? else {
                    return None;
                };
                Some(f)
            } else {
                side.found_site(v, owner, at, kind).ok()
            }
        };
        let Some(f) = place(&mut view, &mut trial) else {
            return false;
        };
        let Some(linked) = link(&view, owner, id, &path, f) else {
            return false;
        };
        view.state = linked;
        // Don't consume the only usable mine entrance on a survey trip.
        if survey && trial.plan_site(&view, owner, at, kind).is_err() {
            return false;
        }
        if place(net, l).is_none() {
            return false;
        }
        #[cfg(test)]
        if !survey {
            evaluation::placed(l, at, kind, path.len());
        }
        connect(net, l, id, path);
        true
    }
}
