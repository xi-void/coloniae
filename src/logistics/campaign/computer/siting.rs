//! A transient, owner-local sample. Do not query subsurface resources,
//! unobserved fish stocks, foreign economies or the human's explored map.
use super::*;
use crate::world::{Ground, Site};
use territory::distance;

struct Plot {
    at: Node,
    site: Site,
    level: bool,
}

#[derive(Default)]
pub(super) struct Survey {
    anchor: Node,
    sight: usize,
    owned_only: bool,
    plots: Vec<Plot>,
    stone: Vec<(Node, i32)>,
    timber: Vec<(Node, i32)>,
    soil: Vec<(Node, i32)>,
    water: Vec<(Node, i32)>,
    frontier: Vec<(Node, i32)>,
    last_large: Option<Node>,
    dry_well: Option<Node>,
    fished_out: Option<Node>,
}

impl Survey {
    pub(super) fn new(net: &Network, l: &Logistics, anchor: Node, sight: usize) -> Self {
        let w = net.base.world;
        let q = net.queries();
        let owner = l.depot.owner;
        let mut sample = Self {
            anchor,
            sight,
            // A surviving warehouse is a supply source, never a lookout.
            owned_only: l.depot_at(anchor).is_some()
                && (!l.has_headquarters() || anchor != l.depot.position),
            ..Default::default()
        };
        #[cfg(test)]
        let mut audit = crate::profile::search("ai_sites", (owner, anchor));
        #[cfg(test)]
        let mut observations = crate::profile::search("ai_fields", anchor);
        let cutters: Vec<_> = l
            .buildings()
            .filter(|b| b.kind == BuildingKind::Woodcutter)
            .map(|b| b.position)
            .take(2)
            .collect();
        // A failed search is observable. A successful alternative still
        // has to be proved by the worker after ordinary construction.
        for b in l.buildings().filter(|b| b.exhausted) {
            match b.kind {
                BuildingKind::Well => sample.dry_well = Some(b.position),
                BuildingKind::Fishery => sample.fished_out = Some(b.position),
                _ => {}
            }
        }
        let mut large = 0;
        for (index, n) in fields::nearby(w, anchor, sight).enumerate() {
            #[cfg(test)]
            if let Some(a) = &mut observations {
                a.nodes += 1;
            }
            let range = distance(w, anchor, n);
            let held = q.owner(n);
            #[cfg(test)]
            if let Some(a) = &mut audit {
                a.nodes += usize::from(index < 270);
            }
            if index < 270 && held == Some(owner) {
                let site = q.site(n);
                if site.allows(Size::Small) {
                    if large < 2
                        && site.size == Size::Large
                        && l.plan_site(net, owner, n, BuildingKind::Farm).is_ok()
                    {
                        large += 1;
                        sample.last_large = (large == 1).then_some(n);
                    }
                    sample.plots.push(Plot {
                        at: n,
                        site,
                        level: q.slope(n) != 0,
                    });
                }
            }

            if sample.owned_only && held != Some(owner) {
                continue;
            }
            let obj = q.object(n);
            let terrain = q.terrain(n);
            if fields::stone(obj) {
                sample.stone.push((n, i32::from(obj & 7)));
            } else if forestry::harvestable(obj) {
                sample.timber.push((n, 1));
            } else if terrain.0 == [Ground::Water; 6] {
                sample.water.push((n, 1));
            } else if range < sight as i32 && q.can_grow(n) {
                // Plant where a cutter can use the mature tree. Give
                // shared areas extra weight even on a forested start.
                let overlap = cutters
                    .iter()
                    .filter(|&&c| {
                        w.get(Layer::Continent, c) == w.get(Layer::Continent, n)
                            && distance(w, c, n) <= forestry::CUT_RADIUS as i32
                    })
                    .count();
                sample.soil.push((n, 1 + 4 * overlap as i32));
            }
            // Estimate only new, usable ground. Claim strength drops by
            // one per step and the actual spread stops at the sheet edge.
            if held.is_none() && terrain.any_walk() {
                let value = if fields::stone(obj) {
                    4 * i32::from(obj & 7)
                } else if forestry::harvestable(obj) {
                    5
                } else if terrain.fertile() && q.can_pass(n) {
                    3
                } else {
                    1
                };
                sample.frontier.push((n, value));
            }
        }
        #[cfg(test)]
        if let Some(mut a) = audit {
            a.hit = !sample.plots.is_empty();
        }
        sample
    }

    pub(super) fn rank(
        &self,
        net: &Network,
        kind: BuildingKind,
        supplier: Option<Node>,
    ) -> Vec<Node> {
        use BuildingKind::*;
        let w = net.base.world;
        let military = kind.garrison() > 0;
        let (targets, radius) = match kind {
            Quarry => (&self.stone, fields::QUARRY_RADIUS),
            Woodcutter => (&self.timber, forestry::CUT_RADIUS),
            Forester => (&self.soil, 6),
            Farm => (&self.soil, 2),
            Fishery => (&self.water, 8),
            _ if military => (&self.frontier, usize::from(kind.radius()) - 1),
            _ => (&self.soil, 0),
        };
        if radius != 0 && targets.is_empty() {
            return vec![];
        }
        #[cfg(test)]
        let mut audit = crate::profile::search("ai_score", kind);
        let mut ranked = Vec::new();
        for &Plot { at, site, level } in &self.plots {
            if !site.allows(kind.size()) {
                continue;
            }
            if kind == Well && self.dry_well.is_some_and(|dry| distance(w, dry, at) <= 4) {
                continue;
            }
            let mut yield_score = 0;
            if radius > 0 {
                let land = w.get(Layer::Continent, at);
                for &(n, amount) in targets {
                    #[cfg(test)]
                    if let Some(a) = &mut audit {
                        a.nodes += 1;
                    }
                    let d = if military {
                        territory::direct(at, n)
                    } else {
                        if kind == Fishery
                            && self.fished_out.is_some_and(|old| distance(w, old, n) <= 8)
                        {
                            continue;
                        }
                        if kind != Fishery && w.get(Layer::Continent, n) != land {
                            continue;
                        }
                        distance(w, at, n)
                    };
                    if d > radius as i32 || (matches!(kind, Farm | Forester) && d < 2) {
                        continue;
                    }
                    yield_score += if military {
                        amount
                    } else {
                        let value = if kind == Farm { 1 } else { amount };
                        value * (radius as i32 + 1 - d)
                    };
                }
                if yield_score == 0 {
                    continue;
                }
            }
            // Prefer shorter supply lines, level ground and the smallest
            // sufficient footprint. Stable ties retain the ring order.
            let excess = site.size as i32 - kind.size() as i32;
            let grade = i32::from(level && kind.size() != Size::Small);
            let input_steps = supplier.map_or(0, |source| distance(w, source, at));
            let exposure = if kind == Academy {
                // Prefer the interior of a secured district. Only inspect
                // the six neighbors of an already owned foundation.
                Direction::ALL
                    .into_iter()
                    .filter(|&d| net.queries().owner(w.neighbour(at, d)) != net.queries().owner(at))
                    .count() as i32
            } else {
                0
            };
            let score = yield_score * 2
                - exposure * 16
                - distance(w, self.anchor, at) * 3
                - input_steps * 3
                - excess * 6
                - grade * 8;
            ranked.push((score, at));
        }
        #[cfg(test)]
        if let Some(mut a) = audit {
            a.hit = !ranked.is_empty();
        }
        ranked.sort_by_key(|&(score, _)| std::cmp::Reverse(score));
        ranked.into_iter().map(|(_, at)| at).collect()
    }

    /// Check the *completed draft*, including its gate, road and footprint.
    /// A continent label alone cannot prove a worker can get through.
    pub(super) fn viable(
        &self,
        net: &Network,
        l: &Logistics,
        kind: BuildingKind,
        at: Node,
        gate: Node,
    ) -> bool {
        use BuildingKind::*;
        if kind.size() != Size::Large
            && self
                .last_large
                .is_some_and(|p| l.plan_site(net, l.depot.owner, p, Farm).is_err())
        {
            return false;
        }
        let w = net.base.world;
        let q = net.queries();
        let known = |n| {
            distance(w, self.anchor, n) <= self.sight as i32
                && (!self.owned_only || q.owner(n) == Some(l.depot.owner))
        };
        let (radius, limit) = match kind {
            Quarry => (fields::QUARRY_RADIUS, fields::QUARRY_CHOICES),
            Woodcutter => (forestry::CUT_RADIUS, 5),
            Farm => (2, 4),
            Forester => (6, 8),
            Fishery => (8, usize::MAX),
            _ => return true,
        };
        let land = w.get(Layer::Continent, at);
        #[cfg(test)]
        let mut observations = crate::profile::search("ai_fields", at);
        let goals: Vec<_> = fields::nearby(w, at, radius)
            .filter(|&n| {
                #[cfg(test)]
                if let Some(a) = &mut observations {
                    a.nodes += 1;
                }
                if !known(n) {
                    return false;
                }
                if kind == Fishery {
                    return q.terrain(n).0 == [Ground::Water; 6];
                }
                w.get(Layer::Continent, n) == land
                    && match kind {
                        Quarry => fields::stone(q.object(n)),
                        Woodcutter => forestry::harvestable(q.object(n)),
                        _ => distance(w, self.anchor, n) < self.sight as i32 && q.can_grow(n),
                    }
            })
            .take(limit)
            .collect();
        !goals.is_empty() && forestry::known_trail(net, gate, known, |n| goals.contains(&n))
    }
}
