//! The Gold wood plan asks for a sawmill, two cutters and a forester.
//! Submit sites and roads through exactly the same checks as human edits.
use super::*;
use crate::world::Road;
use territory::distance;

#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub(super) struct Planner {
    reconsider: u64,
    attempts: u64,
}
impl Planner {
    pub fn think(&mut self, net: &mut Network, l: &mut Logistics, spec: &Mission, allies: u8) {
        use BuildingKind::*;
        if l.tick < self.reconsider {
            return;
        }
        #[cfg(test)]
        let _evaluation = evaluation::decision(l.depot.owner, evaluation::Category::Build);
        self.reconsider = l.tick + 240;
        let owner = l.depot.owner;
        // A mission may already have requested a group of isolated houses.
        let isolated: Vec<_> = l
            .buildings()
            .filter(|b| {
                net.flag(b.flag)
                    .is_some_and(|j| j.exits.iter().all(Option::is_none))
            })
            .map(|b| (b.flag, b.position))
            .collect();
        for (f, n) in isolated {
            let to = net.flag(f).unwrap().position;
            if let Some((id, path)) = road(net, l, to, n) {
                if link(net, owner, id, &path, f).is_some() {
                    #[cfg(test)]
                    evaluation::event(owner, l.tick, "reconnect", n, path.len());
                    connect(net, l, id, path);
                    return;
                }
            }
        }
        // Preserve the usual HQ plan. After conquest start from a real
        // supply of boards, in stable depot order.
        let Some(center) = l
            .depots()
            .find(|d| (!l.has_headquarters() || d.flag == l.depot.flag) && d.stock.boards() != 0)
            .map(|d| d.position)
        else {
            return;
        };
        if l.buildings().filter(|b| b.stage != Stage::Ready).count() >= 3 {
            return;
        }
        let mut plan = [
            Sawmill, Woodcutter, Woodcutter, Forester, Quarry, Guardhouse, Farm, Well, Mill,
            Bakery, Fishery,
        ]
        .to_vec();
        for b in l.buildings() {
            if let Some(i) = plan.iter().position(|&k| k == b.kind) {
                plan.remove(i);
            }
        }
        let mut preferred = Guardhouse;
        if !spec.permitted(preferred) {
            preferred = Barracks
        }
        let kind = plan
            .into_iter()
            .find(|&k| spec.permitted(k))
            .unwrap_or(preferred);
        if !spec.permitted(kind) {
            return;
        }
        #[cfg(test)]
        evaluation::record(owner, |s| s.intent = Some(kind));
        let w = net.base.world;
        self.attempts += 1;
        let mut centers = vec![center];
        centers.extend(
            l.buildings()
                .filter(|b| b.kind.garrison() != 0 && b.staffed())
                .map(|b| b.position),
        );
        centers.reverse();
        let military = kind.garrison() > 0;
        // Score a local frontier, respecting directional alliances and barriers.
        let goals: Vec<_> = spec
            .actors
            .iter()
            .enumerate()
            .filter(|&(i, p)| i != owner as usize && allies & (1 << i) == 0 && p.hq.is_some())
            .filter_map(|(_, p)| p.hq)
            .collect();
        let anchor = centers[self.attempts as usize % centers.len()];
        #[cfg(test)]
        let mut audit = crate::profile::search("ai_sites", (owner, anchor, kind));
        let mut sites = Vec::new();
        for n in fields::nearby(w, anchor, 9) {
            #[cfg(test)]
            if let Some(a) = &mut audit {
                a.nodes += 1;
            }
            if spec
                .barriers
                .iter()
                .any(|&(p, r)| distance(w, n, p) <= i32::from(r))
            {
                continue;
            }
            let Ok((_, to, _)) = l.plan_site(net, owner, n, kind) else {
                continue;
            };
            let score = if military {
                goals
                    .iter()
                    .map(|&g| distance(w, n, g))
                    .min()
                    .unwrap_or(-distance(w, n, center))
            } else {
                distance(w, n, anchor)
            };
            sites.push((score, n, to));
        }
        #[cfg(test)]
        if let Some(mut a) = audit {
            a.hit = !sites.is_empty();
        }
        sites.sort_by_key(|s| s.0);
        for (_, n, to) in sites.into_iter().take(16) {
            let Some((id, path)) = road(net, l, to, n) else {
                continue;
            };
            let mut view = Network {
                base: net.base,
                state: net.state.clone(),
            };
            let mut plan = l.clone();
            let Ok(f) = plan.found_site(&mut view, owner, n, kind) else {
                continue;
            };
            if link(&view, owner, id, &path, f).is_none() {
                continue;
            }
            if l.found_site(net, owner, n, kind).is_ok() {
                #[cfg(test)]
                evaluation::placed(l, n, kind, path.len());
                connect(net, l, id, path)
            }
            return;
        }
    }
}
fn connect(net: &mut Network, l: &mut Logistics, id: FlagId, path: Vec<Direction>) {
    let p = l.depot.owner;
    l.edit(net, p, Edit::Begin(id, Kind::Land))
        .expect("preflighted road");
    for d in path {
        l.edit(net, p, Edit::Step(d)).expect("preflighted step");
    }
}
fn link(
    net: &Network,
    owner: u8,
    id: FlagId,
    path: &[Direction],
    target: FlagId,
) -> Option<Topology> {
    let mut trial = Network {
        base: net.base,
        state: net.state.clone(),
    };
    trial.apply(owner, Edit::Begin(id, Kind::Land)).ok()?;
    for (i, &d) in path.iter().enumerate() {
        if let Change::Built { to, .. } = trial.apply(owner, Edit::Step(d)).ok()? {
            return (to == target && i + 1 == path.len()).then_some(trial.state);
        }
    }
    None
}
fn road(net: &Network, l: &Logistics, to: Node, house: Node) -> Option<(FlagId, Vec<Direction>)> {
    #[cfg(test)]
    let mut audit = crate::profile::search("ai_road", (l.depot.owner, to, house));
    let q = net.queries();
    let w = net.base.world;
    let owner = l.depot.owner;
    let mut queue = VecDeque::new();
    let mut seen = BTreeSet::new();
    for (id, n) in net.junctions() {
        if n != to
            && ((if l.has_headquarters() {
                id == l.depot.flag
            } else {
                l.controls_store(id)
            }) || net.flag(id)?.exits.iter().any(Option::is_some))
        {
            queue.push_back((id, n, vec![]));
            seen.insert(n);
        }
    }
    while let Some((id, n, path)) = queue.pop_front() {
        #[cfg(test)]
        if let Some(a) = &mut audit {
            a.nodes += 1;
        }
        for d in Direction::ALL {
            let next = w.neighbour(n, d);
            if next == house
                || seen.contains(&next)
                || q.owner(next) != Some(owner)
                || !q.road_step(n, d, Road::Land, owner)
            {
                continue;
            }
            let mut steps = path.clone();
            steps.push(d);
            if next == to {
                #[cfg(test)]
                if let Some(a) = &mut audit {
                    a.hit = true;
                }
                return Some((id, steps));
            }
            if net.flag_at(next).is_none() {
                seen.insert(next);
                queue.push_back((id, next, steps))
            }
        }
    }
    None
}
