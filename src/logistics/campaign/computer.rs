//! Review one settlement district per turn. Proposals own no land or wares.
//! Submit sites and roads through exactly the same checks as human edits.
use super::*;
use crate::world::{Road, Size};
use siting::Survey;

mod grid;
mod mining;
pub(crate) use mining::Prospect;
mod production;
pub(super) use production::follow_tools;
mod recon;
mod siege;
pub(super) use siege::Opposition;
mod siting;
mod transport;

#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub(super) struct Planner {
    #[cfg(test)]
    #[serde(skip)]
    pub(super) workshop_drill: bool,
    reconsider: u64,
    attempts: u64,
    #[serde(skip)]
    roads: transport::Searches,
}

// Work limits are per due turn, including misses. A failed trial must
// leave room for a different project in the same district.
const TRIALS: usize = 16;
const PER_KIND: usize = 4;

// Up to two 14-ring observations, inner nine site rings, at most sixteen
// different kinds. Each trial can recheck an eight-ring catchment and
// walk at most the observed disk (including the center).
#[cfg(test)]
pub(super) const MAX_VISITS: usize = 2 * (630 + 270)
    + TRIALS * 270 * (630 + 1)
    + TRIALS * (216 + 631)
    + transport::MAX_VISITS
    + mining::MAX_VISITS;

impl Planner {
    // A new shop can request both inputs before the next construction
    // turn. Start it stopped. The normal review reopens it for a job.
    pub(super) fn completed(l: &mut Logistics) {
        let shops: Vec<_> = l
            .buildings()
            .filter(|b| b.kind == BuildingKind::Metalworks && b.completed == Some(l.tick))
            .map(|b| b.flag)
            .collect();
        for f in shops {
            l.manage(l.depot.owner, Manage::Production(f, false));
        }
    }

    pub(super) fn due(&self, tick: u64) -> bool {
        tick >= self.reconsider
    }

    #[cfg(test)]
    pub fn think(&mut self, net: &mut Network, l: &mut Logistics, posts: &Posts, allies: u8) {
        self.review(
            net,
            l,
            posts,
            allies,
            &BTreeMap::new(),
            Opposition::default(),
        );
    }

    pub(super) fn review(
        &mut self,
        net: &mut Network,
        l: &mut Logistics,
        posts: &Posts,
        allies: u8,
        captured: &BTreeMap<Node, u8>,
        front: Opposition,
    ) {
        if l.tick < self.reconsider {
            return;
        }
        let owner = l.depot.owner;
        #[cfg(test)]
        let _evaluation = evaluation::decision(owner, evaluation::Category::Build);
        self.reconsider = l.tick.saturating_add(240);

        let competitive = front.competitive;
        let service = transport::Service::new(net, l);
        front.manage(net, l);
        let tools = production::tools(net, l);
        if self
            .roads
            .maintain(net, l, &service, captured, competitive, front.relief)
        {
            return;
        }
        // A depot without boards may still be able to equip a worker.
        // Rotate over sources even when a district has no feasible project.
        let stores = l.depots().count();
        if stores == 0 {
            return;
        }
        let origin = l
            .depots()
            .nth((l.tick / 240) as usize % stores)
            .unwrap()
            .flag;
        let tool = tools.get(&net.walk_component(origin)).copied();
        let mut review = production::Review::observe(net, l, origin, &service, posts, tool);
        if competitive {
            review.prepare_training(l);
        }
        if review.cancel_unstarted(net, l) || review.recover_miner(net, l) {
            return;
        }
        review.defense(net, l);
        if self.mining(net, l, &service, &review, origin, stores) {
            return;
        }
        let mut plan = review.projects(net, l);
        // The flat-map control supplies demand only. It never specifies a
        // position or a road and still requires real builders and deliveries.
        #[cfg(test)]
        if self.workshop_drill {
            use BuildingKind::*;
            let orders = [Mill, Bakery, Sawmill, Brewery, Smelter, Armory];
            let built = l.buildings().count();
            plan.clear();
            if built < 24 && review.can_start_site() {
                plan.push(orders[built % orders.len()]);
            }
        }
        // All eligible posts share one project budget. Preserve its place
        // in the economic queue, then compare type and position together.
        let mut military = Vec::new();
        plan.retain(|&k| {
            if k.garrison() == 0 {
                return true;
            }
            military.push(k);
            military.len() == 1
        });
        let siege = front.can_build(net, l, &review, origin, &service);
        let idle = plan.is_empty();
        let depot = l.store(origin).position;
        if idle && !siege {
            grid::complete(net, l, &service);
            return;
        }

        // Use the existing saved cursor. Only occupied posts extend the
        // search. No foreign starting coordinates or home fog are inputs.
        let mut centers = vec![(depot, 12)];
        centers.extend(
            l.buildings()
                .filter(|b| {
                    b.kind.garrison() != 0
                        && b.stage == Stage::Ready
                        && b.staffed()
                        && net.walk_component(b.flag) == net.walk_component(origin)
                })
                .map(|b| (b.position, usize::from(b.kind.radius()) + 2)),
        );
        let turn = if idle {
            (l.tick / 240) as usize
        } else {
            let turn = self.attempts as usize;
            self.attempts = self.attempts.wrapping_add(1);
            turn
        };
        let (anchor, sight) = centers[turn % centers.len()];
        if idle
            && !front.posts.iter().any(|&(n, v)| {
                v > 0
                    && territory::distance(net.base.world, anchor, n)
                        <= army::CATAPULT_RANGE as i32 + 9
            })
        {
            grid::complete(net, l, &service);
            return;
        }
        let survey = Survey::new(net, l, anchor, sight, allies, origin, &service);
        let mut core = None;
        // Preserve the production order within each class. A pending
        // civilian large foundation must precede adjacent workshops.
        // Types of military post are compared together in expansion.
        plan.sort_by_key(|k| !(k.size() == Size::Large && k.garrison() == 0));
        // A siege order can proceed in a separate part of the district.
        // Reserve the first large candidate before testing its battery.
        let mut reserved = None;
        let mut batteries = Vec::new();
        if siege {
            batteries = survey.batteries(net, l, &front, depot);
            if !batteries.is_empty() {
                if let Some(&large) = plan
                    .first()
                    .filter(|k| k.size() == Size::Large && k.garrison() == 0)
                {
                    reserved = survey
                        .rank(net, large, review.supplier(net, l, large))
                        .into_iter()
                        .find(|&at| l.plan_site(net, owner, at, large).is_ok())
                        .map(|at| (large, at));
                }
                plan.insert(0, BuildingKind::Catapult);
            }
        }
        plan.truncate(TRIALS);
        #[cfg(test)]
        let mut checks = crate::profile::search("ai_check", anchor);
        let mut remaining = TRIALS;
        let mut projects = plan.into_iter();
        while let Some(kind) = projects.next() {
            let expansion = kind.garrison() != 0;
            let battery = kind == BuildingKind::Catapult;
            // Try processors close to their store. Keep the rotating
            // district for resource jobs and a fallback pass on workshops.
            let survey = if anchor != depot
                && !battery
                && !expansion
                && (!kind.inputs().is_empty() || kind == BuildingKind::Well)
                && !(turn / centers.len()).is_multiple_of(3)
            {
                core.get_or_insert_with(|| Survey::new(net, l, depot, 12, allies, origin, &service))
            } else {
                &survey
            };
            let mut ranked = if battery {
                std::mem::take(&mut batteries)
            } else if expansion {
                survey.expansion(net, l, posts, &review, origin, &military)
            } else {
                survey
                    .rank(net, kind, review.supplier(net, l, kind))
                    .into_iter()
                    .map(|n| (0, kind, n))
                    .collect()
            };
            // Rotate the tail so isolated high scores cannot permanently
            // hide another site. Leave each later project at least one trial.
            let limit = if expansion { PER_KIND * 2 } else { PER_KIND };
            let trials = limit.min(remaining - projects.len());
            if ranked.len() > trials {
                let tail = &mut ranked[trials - 1..];
                let offset = turn / centers.len() % tail.len();
                tail.rotate_left(offset);
            }
            let mut tried = 0;
            let mut best = None;
            for (index, (score, kind, n)) in ranked.into_iter().enumerate() {
                if tried == trials {
                    break;
                }
                // Before the rotated tail, even a free road cannot
                // improve on a higher-scoring legal proposal.
                if index + 1 < trials && best.as_ref().is_some_and(|(old, _, _, _)| *old >= score) {
                    break;
                }
                #[cfg(test)]
                if let Some(a) = &mut checks {
                    a.nodes += 1;
                }
                let Ok((_, to, _)) = l.plan_site(net, owner, n, kind) else {
                    continue;
                };
                tried += 1;
                remaining -= 1;
                let access = net
                    .flag_at(to)
                    .filter(|&f| net.walk_component(f) == net.walk_component(origin))
                    .map(|f| (f, Vec::new()))
                    .or_else(|| {
                        self.roads
                            .access(net, l, &service, to, kind == BuildingKind::Farm)
                    });
                let Some((id, path)) = access else {
                    continue;
                };
                if kind == BuildingKind::Academy && (l.full(id) || service.spare(net, id) == 0) {
                    continue;
                }
                if battery && (l.full(id) || service.spare(net, id) < 3) {
                    continue;
                }
                if net.walk_component(id) != net.walk_component(origin) {
                    continue;
                }
                let score = score
                    - path.len() as i32 * 10
                    - l.slots(id).iter().flatten().count() as i32 * 4;
                if (expansion || battery) && score <= 0
                    || best.as_ref().is_some_and(|(old, _, _, _)| *old >= score)
                {
                    continue;
                }
                let mut view = Network {
                    base: net.base,
                    state: net.state.clone(),
                };
                let Some(roads) = grid::Plan::route(
                    &mut view,
                    l,
                    id,
                    &path,
                    to,
                    service.spare(net, id),
                    kind == BuildingKind::Farm,
                ) else {
                    continue;
                };
                // Validate the house on the *roaded* map. If any flag
                // or segment spoils its footprint discard the whole plan.
                let mut trial = l.clone();
                if trial.found_site(&mut view, owner, n, kind).is_err() {
                    continue;
                }
                if battery
                    && reserved.is_some_and(|(k, at)| {
                        trial.plan_site(&view, owner, at, k).is_err()
                            || k == BuildingKind::Farm
                                && !grid::farm_plot(
                                    &view,
                                    owner,
                                    view.base.world.neighbour(at, Direction::SouthEast),
                                )
                    })
                {
                    continue;
                }
                let Some(lost) = survey.loss(&view, &trial, kind) else {
                    continue;
                };
                let score = score - lost as i32 * 6;
                if best.as_ref().is_some_and(|(old, _, _, _)| *old >= score)
                    || !survey.viable(&view, &trial, kind, n, to)
                {
                    continue;
                }
                best = Some((score, kind, n, roads));
                if !expansion && !battery && (lost == 0 || kind.size() != Size::Medium) {
                    break;
                }
            }
            if let Some((_, kind, n, roads)) = best {
                #[cfg(test)]
                evaluation::record(owner, |s| s.intent = Some(kind));
                roads.build(net, l, origin, n, kind);
                #[cfg(test)]
                if let Some(mut a) = checks {
                    a.hit = true;
                }
                return;
            }
        }
        grid::complete(net, l, &service);
    }
}

// Standalone transport controls have no campaign or building planner.
#[cfg(test)]
pub(in crate::logistics) fn review_transport(net: &mut Network, l: &mut Logistics) -> bool {
    let service = transport::Service::new(net, l);
    transport::Searches::default().maintain(net, l, &service, &BTreeMap::new(), false, None)
}
