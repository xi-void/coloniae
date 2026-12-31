//! A transient, owner-local sample. Do not query subsurface resources,
//! unobserved fish stocks, foreign economies or the human's explored map.
use super::*;
use crate::world::{Ground, Site};
use territory::distance;

struct Frontier {
    at: Node,
    value: i32,
    plot: i32,
}

// Hex disks use odd-row coordinates and stop at the edge of the map.
// Each row of a fortress claim fits in 23 bits. Project the union of
// friendly claims, including planned posts, without sampling the world
// outside the district. No foreign positions, objects or deposits enter
// this estimate. A visible opportunity is still required below.
const REACH: i32 = 11;
const ROWS: usize = (2 * REACH + 1) as usize;

struct Footprint {
    at: Node,
    free: [u32; ROWS],
}

impl Footprint {
    fn span(origin: Node, y: i32, radius: i32, left: i32, right: i32) -> u32 {
        let dy = y - origin.y;
        if dy.abs() >= radius {
            return 0;
        }
        let x = origin.x + y.div_euclid(2) - origin.y.div_euclid(2);
        let lo = (x - radius + 1 - dy.min(0)).max(left);
        let hi = (x + radius - dy.max(0)).min(right);
        if hi <= lo {
            return 0;
        }
        ((1 << (hi - lo)) - 1) << (lo - left)
    }

    fn new(w: &World, at: Node, friendly: &[(Node, i32)]) -> Self {
        let left = (at.x - REACH).max(0);
        let right = (at.x + REACH + 1).min(w.width());
        let mut free = [0; ROWS];
        for (i, row) in free.iter_mut().enumerate() {
            let y = at.y + i as i32 - REACH;
            if (0..w.height()).contains(&y) {
                *row = Self::span(at, y, REACH + 1, left, right);
            }
        }
        for &(origin, radius) in friendly {
            if territory::direct(at, origin) >= REACH + radius {
                continue;
            }
            for (i, row) in free.iter_mut().enumerate() {
                let y = at.y + i as i32 - REACH;
                *row &= !Self::span(origin, y, radius, left, right);
            }
        }
        Self { at, free }
    }

    fn additional(&self, radius: u8) -> i32 {
        let left = (self.at.x - REACH).max(0);
        self.free
            .iter()
            .enumerate()
            .map(|(i, row)| {
                let y = self.at.y + i as i32 - REACH;
                let disk = Self::span(self.at, y, radius.into(), left, self.at.x + REACH + 1);
                (disk & row).count_ones() as i32
            })
            .sum()
    }
}

struct Plot {
    at: Node,
    site: Site,
    level: bool,
    grid: i32,
}

#[derive(Default)]
pub(super) struct Survey {
    anchor: Node,
    sight: usize,
    owned_only: bool,
    plots: Vec<Plot>,
    stone: Vec<(Node, i32)>,
    timber: Vec<(Node, i32)>,
    log_routes: Vec<(Node, i32)>,
    soil: Vec<(Node, i32)>,
    fields: Vec<(Node, i32)>,
    water: Vec<(Node, i32)>,
    frontier: Vec<Frontier>,
    enemy: Vec<Node>,
    large: Vec<Node>,
    farms: Vec<Node>,
    last_large: Option<Node>,
    dry_well: Option<Node>,
    fished_out: Option<Node>,
}

impl Survey {
    pub(super) fn new(
        net: &Network,
        l: &Logistics,
        anchor: Node,
        sight: usize,
        allies: u8,
        origin: FlagId,
        service: &transport::Service,
    ) -> Self {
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
        // Count competing catchments, including unfinished commitments.
        // Old depleted quarries cannot claim a new deposit.
        let mut cutters = Vec::new();
        let mut mills = Vec::new();
        let mut planters = Vec::new();
        let mut farms = Vec::new();
        let mut quarries = Vec::new();
        for b in l
            .buildings()
            .filter(|b| !b.exhausted && distance(w, anchor, b.position) <= sight as i32 + 8)
        {
            match b.kind {
                BuildingKind::Woodcutter => cutters.push(b.position),
                BuildingKind::Forester => planters.push(b.position),
                BuildingKind::Farm => farms.push(b.position),
                BuildingKind::Quarry => quarries.push(b.position),
                BuildingKind::Sawmill => mills.push(b.position),
                _ => {}
            }
        }
        sample.log_routes = cutters
            .iter()
            .map(|&c| {
                let served = mills
                    .iter()
                    .map(|&m| distance(w, c, m))
                    .min()
                    .unwrap_or(i32::MAX);
                (c, served)
            })
            .collect();
        let coverage = |centers: &[Node], n: Node, radius: usize| {
            centers
                .iter()
                .filter(|&&c| {
                    w.get(Layer::Continent, c) == w.get(Layer::Continent, n)
                        && distance(w, c, n) <= radius as i32
                })
                .take(2)
                .count()
        };
        // A failed search is observable. A successful alternative still
        // has to be proved by the worker after ordinary construction.
        for b in l.buildings().filter(|b| b.exhausted) {
            match b.kind {
                BuildingKind::Well => sample.dry_well = Some(b.position),
                BuildingKind::Fishery => sample.fished_out = Some(b.position),
                _ => {}
            }
        }
        let pending: Vec<_> = l
            .buildings()
            .filter(|b| b.kind.garrison() != 0 && !b.staffed())
            .map(|b| (b.position, i32::from(b.kind.radius())))
            .collect();
        let large_kind = [
            BuildingKind::Farm,
            BuildingKind::Academy,
            BuildingKind::PigFarm,
            BuildingKind::DonkeyBreeder,
        ]
        .into_iter()
        .find(|&k| l.building_permitted(k));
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
                let gate = w.neighbour(n, Direction::SouthEast);
                if site.allows(Size::Small)
                    && grid::intersection(w, l, gate)
                    && net.road_at(gate).is_none()
                    && !service.fields.contains(&gate)
                    && !service.fields.contains(&n)
                {
                    if site.size == Size::Large
                        && large_kind.is_some_and(|k| l.plan_site(net, owner, n, k).is_ok())
                    {
                        sample.large.push(n);
                        sample.last_large = (sample.large.len() == 1).then_some(n);
                        if large_kind == Some(BuildingKind::Farm)
                            && grid::farm_plot(net, owner, gate)
                        {
                            sample.farms.push(n);
                        }
                    }
                    sample.plots.push(Plot {
                        at: n,
                        site,
                        level: q.slope(n) != 0,
                        grid: grid::fit(net, origin, gate),
                    });
                }
            }

            if sample.owned_only && held != Some(owner) {
                continue;
            }
            let obj = q.object(n);
            let terrain = q.terrain(n);
            if fields::stone(obj) {
                let used = coverage(&quarries, n, fields::QUARRY_RADIUS);
                // Don't send a second mason after scraps in a worked patch.
                let amount = i32::from(obj & 7);
                if used == 0 || used == 1 && amount >= 4 {
                    sample.stone.push((n, if used == 0 { amount } else { 1 }));
                }
            } else if forestry::harvestable(obj) {
                let used = coverage(&cutters, n, forestry::CUT_RADIUS);
                if used < 2 {
                    sample.timber.push((n, if used == 0 { 3 } else { 1 }));
                }
            } else if terrain.0 == [Ground::Water; 6] {
                sample.water.push((n, 1));
            } else if range < sight as i32 && q.can_grow(n) {
                // Plant where a cutter can use the mature tree. Give
                // shared areas extra weight even on a forested start.
                let overlap = coverage(&cutters, n, forestry::CUT_RADIUS);
                // Farmers and planters compete for the same open ground.
                // Keep the two-ring sowing area free when ranking new woods.
                let farmed = coverage(&farms, n, 2) != 0;
                let free = coverage(&planters, n, 6) == 0 && !farmed;
                if !farmed {
                    sample.fields.push((n, if free { 3 } else { 1 }));
                }
                sample
                    .soil
                    .push((n, if free { 1 + 4 * overlap as i32 } else { 0 }));
            }
            if held.is_some_and(|p| p != owner && allies & (1 << p) == 0)
                && net.state.foreign.military.contains(&n)
            {
                sample.enemy.push(n);
            }
            if held.is_none()
                && terrain.any_walk()
                && !pending.iter().any(|&(at, r)| territory::direct(at, n) < r)
            {
                // Both the six-neighbour pass and the size query stay
                // inside sight. Value surface terrain, never ore or water bytes.
                let value = if fields::stone(obj) {
                    4 * i32::from(obj & 7)
                } else if forestry::harvestable(obj) {
                    5
                } else if w.harbor(n) {
                    32
                } else if terrain.mountain() {
                    // Only one phase can host a mine. Give a reachable
                    // mountain row more weight than an unusable ridge.
                    if grid::intersection(w, l, w.neighbour(n, Direction::SouthEast)) {
                        24
                    } else {
                        4
                    }
                } else if terrain.fertile() && q.can_pass(n) {
                    2
                } else {
                    1
                };
                let narrow = range < sight as i32
                    && q.can_pass(n)
                    && Direction::ALL
                        .into_iter()
                        .filter(|&d| q.can_pass(w.neighbour(n, d)))
                        .count()
                        <= 3;
                let plot = if range + 2 <= sight as i32 {
                    match q.site(n).size {
                        Size::Large => 5,
                        Size::Mine | Size::Medium => 3,
                        Size::Small => 1,
                        _ => 0,
                    }
                } else {
                    0
                };
                sample.frontier.push(Frontier {
                    at: n,
                    value: value + 4 * i32::from(narrow),
                    plot,
                });
            }
        }
        #[cfg(test)]
        if let Some(mut a) = audit {
            a.hit = !sample.plots.is_empty();
        }
        sample
    }

    // One radial histogram per plot serves every affordable size. Only
    // visible, unclaimed cells can contribute economic or defensive value.
    pub(super) fn expansion(
        &self,
        net: &Network,
        l: &Logistics,
        posts: &Posts,
        review: &production::Review,
        origin: FlagId,
        choices: &[BuildingKind],
    ) -> Vec<(i32, BuildingKind, Node)> {
        use BuildingKind::*;
        let w = net.base.world;
        let local = |f| net.walk_component(f) == net.walk_component(origin);
        let mut available = l
            .depots()
            .filter(|d| local(d.flag))
            .flat_map(|d| Job::RANKS.map(|j| usize::from(d.stock.workers[j as usize])))
            .sum::<usize>();
        let mut has_post = false;
        let mut established = false;
        for b in l
            .buildings()
            .filter(|b| b.kind.garrison() > 0 && local(b.flag))
        {
            has_post = true;
            let committed = if b.stage == Stage::Ready && b.assigned.is_some() {
                posts.committed(l.depot.owner, b.position)
            } else {
                0
            };
            established |= b.staffed();
            let need = usize::from(l.occupation(b.flag, self.threat(w, b.position)));
            available = available.saturating_sub(need.saturating_sub(committed));
        }
        let mut ranked = Vec::new();
        if available == 0 || self.frontier.is_empty() {
            return ranked;
        }
        // A scenario with only large posts may still need a first
        // foothold. Further posts need the usual economic backing.
        let only_opening = !has_post && choices.iter().all(|k| k.size() != Size::Small);
        let mut friendly: Vec<_> = l
            .buildings()
            .filter(|b| {
                b.kind.radius() != 0 && distance(w, self.anchor, b.position) <= 9 + 2 * REACH
            })
            .map(|b| (b.position, i32::from(b.kind.radius())))
            .collect();
        if l.has_headquarters() {
            friendly.push((l.depot.position, 10));
        }
        #[cfg(test)]
        let mut audit = crate::profile::search("ai_score", self.anchor);
        for &Plot {
            at,
            site,
            level,
            grid,
        } in &self.plots
        {
            if w.harbor(at) || Some(at) == self.last_large {
                continue;
            }
            let mut land = [0; 12];
            let mut value = [0; 12];
            for cell in &self.frontier {
                #[cfg(test)]
                if let Some(a) = &mut audit {
                    a.nodes += 1;
                }
                let d = territory::direct(at, cell.at) as usize;
                if d >= land.len() {
                    continue;
                }
                land[d] += 1;
                value[d] += cell.value;
                // Require interior land for the building and its gate.
                if d + 2 < value.len() {
                    value[d + 2] += cell.plot;
                }
            }
            if land.iter().all(|&n| n == 0) {
                continue;
            }
            let area = Footprint::new(w, at, &friendly);
            let threat = self.threat(w, at);
            let mut best = None;
            for &kind in choices {
                if !site.allows(kind.size()) {
                    continue;
                }
                let radius = usize::from(kind.radius());
                let gain: i32 = land[..radius].iter().sum();
                if gain == 0 {
                    continue;
                }
                let required = i32::from(l.occupation_for(kind.garrison(), threat));
                if required > available as i32 {
                    continue;
                }
                let large = matches!(kind, Fortress | Watchtower);
                if large && !only_opening && (!established || !review.funded_post(kind)) {
                    continue;
                }
                let benefit: i32 = value[..radius].iter().sum();
                let cost = i32::from(kind.cost(Material::Board) + kind.cost(Material::Stone));
                // Nine work passes per unit plus a possible levelling job.
                // A larger reserve can reinforce this position in a crisis.
                let reserve = i32::from(kind.garrison()) - required;
                let scarcity = if available <= 4 { 3 } else { 1 };
                // Each additional ring of friendly influence protects
                // new land against an overlapping claim. The outermost
                // ring is the weakest. Count its land just once.
                let strength = land[..radius]
                    .iter()
                    .rev()
                    .enumerate()
                    .map(|(depth, &area)| depth as i32 * area)
                    .sum::<i32>();
                // A survey clipped at the observer's sight radius can
                // make two different posts look identical. Value their
                // extra reach in proportion to the visible opportunity.
                let potential = area.additional(kind.radius()) * gain / (gain + cost);
                let score = benefit
                    + grid / 3
                    + gain
                    + strength
                    + potential
                    + scarcity * potential / required
                    + reserve * (1 + i32::from(threat))
                    - cost * 3
                    - i32::from(large && level) * 12
                    - i32::from(site.size == Size::Large) * 12
                    - distance(w, at, self.anchor)
                    - i32::from(kind == Barracks && choices.contains(&Guardhouse)) * 30;
                // Value the ground we can defend if the frontier comes
                // under pressure. Count only reinforcement places we
                // could fill, relative to a guardhouse-sized position.
                let reinforcements = reserve.min(available as i32 - required);
                let score = score * (1 + reinforcements) / i32::from(Guardhouse.garrison());
                if score > 0 && best.is_none_or(|(old, _)| score > old) {
                    best = Some((score, kind));
                }
            }
            if let Some((score, kind)) = best {
                ranked.push((score, kind, at));
            }
        }
        ranked.sort_by_key(|&(score, _, _)| std::cmp::Reverse(score));
        ranked
    }

    fn threat(&self, w: &World, at: Node) -> u8 {
        army::threat(w, at, &self.enemy)
    }

    // Consider only owned sites in this review's ordinary survey.
    // Filter the known collateral risks before ranking the return on a
    // stone. The normal project trials price the actual road and queue.
    pub(super) fn batteries(
        &self,
        net: &Network,
        l: &Logistics,
        front: &Opposition,
        store: Node,
    ) -> Vec<(i32, BuildingKind, Node)> {
        #[cfg(test)]
        let _cost = evaluation::siege_clock("siting");
        let w = net.base.world;
        let range = army::CATAPULT_RANGE as i32;
        let local = |n| distance(w, self.anchor, n) <= range + 9;
        let targets: Vec<_> = front
            .posts
            .iter()
            .copied()
            .filter(|&(n, v)| v > 0 && local(n))
            .collect();
        if targets.is_empty() {
            return Vec::new();
        }
        let avoid: Vec<_> = front.avoid.iter().copied().filter(|&n| local(n)).collect();
        let existing: Vec<_> = l
            .buildings()
            .filter(|b| b.kind == BuildingKind::Catapult)
            .map(|b| b.position)
            .collect();
        let mut ranked = Vec::new();
        for &Plot {
            at,
            site,
            level,
            grid,
        } in &self.plots
        {
            if !site.allows(Size::Medium)
                || net.queries().border(at)
                || avoid
                    .iter()
                    .chain(&existing)
                    .any(|&n| distance(w, at, n) <= range)
            {
                continue;
            }
            let mut coverage = 0;
            for &(n, value) in &targets {
                let d = distance(w, at, n);
                if (1..=range).contains(&d) {
                    // Prefer several useful targets and the safer end
                    // of the range, away from a contested border.
                    coverage += value + d * 2;
                }
            }
            if coverage > 0 {
                let cost = distance(w, store, at)
                    + 12 * i32::from(level)
                    + 15 * i32::from(site.size == Size::Large);
                ranked.push((80 + coverage + grid / 3 - cost, BuildingKind::Catapult, at));
            }
        }
        ranked.sort_by_key(|r| std::cmp::Reverse(r.0));
        ranked
    }

    pub(super) fn rank(
        &self,
        net: &Network,
        kind: BuildingKind,
        supplier: Option<Node>,
    ) -> Vec<Node> {
        use BuildingKind::*;
        let w = net.base.world;
        let (targets, radius) = match kind {
            Quarry => (&self.stone, fields::QUARRY_RADIUS),
            Woodcutter => (&self.timber, forestry::CUT_RADIUS),
            Forester => (&self.soil, 6),
            Farm => (&self.fields, 2),
            Fishery => (&self.water, 8),
            _ => (&self.soil, 0),
        };
        if radius != 0 && targets.is_empty() {
            return vec![];
        }
        #[cfg(test)]
        let mut audit = crate::profile::search("ai_score", kind);
        let mut ranked = Vec::new();
        for &Plot {
            at,
            site,
            level,
            grid,
        } in &self.plots
        {
            if !site.allows(kind.size()) || (kind == Farm && !self.farms.contains(&at)) {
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
                    if kind == Fishery
                        && self.fished_out.is_some_and(|old| distance(w, old, n) <= 8)
                    {
                        continue;
                    }
                    if kind != Fishery && w.get(Layer::Continent, n) != land {
                        continue;
                    }
                    let d = distance(w, at, n);
                    if d > radius as i32 || (matches!(kind, Farm | Forester) && d < 2) {
                        continue;
                    }

                    yield_score += amount * (radius as i32 + 1 - d);
                }
                if yield_score == 0 {
                    continue;
                }
            }
            // Prefer shorter supply lines, level ground and the smallest
            // sufficient footprint. Stable ties retain the ring order.
            let excess = site.size as i32 - kind.size() as i32;
            let grade = i32::from(level && kind.size() != Size::Small);
            let input_steps = if kind == Sawmill && !self.log_routes.is_empty() {
                // Minimize total travel to the nearest mill, giving no
                // credit for a route that's already shorter.
                self.log_routes
                    .iter()
                    .map(|&(c, served)| distance(w, c, at).min(served))
                    .sum()
            } else {
                supplier.map_or(0, |source| distance(w, source, at))
            };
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
            let score = yield_score * 2 + grid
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

    // Evaluate the result of the entire edit, including road vertices
    // far from the foundation. A building on ring two can reduce a large
    // plot to medium even without directly covering its footprint.
    pub(super) fn loss(&self, view: &Network, l: &Logistics, kind: BuildingKind) -> Option<usize> {
        if kind.size() == Size::Large && kind.garrison() == 0 {
            return Some(0);
        }
        let remains = |p| view.queries().site(p).size == Size::Large;
        let lost = self.large.iter().filter(|&&p| !remains(p)).count();
        if lost > 0 && lost == self.large.len() {
            return None;
        }
        if !self.farms.is_empty()
            && !self.farms.iter().any(|&p| {
                remains(p)
                    && grid::farm_plot(
                        view,
                        l.depot.owner,
                        view.base.world.neighbour(p, Direction::SouthEast),
                    )
            })
        {
            return None;
        }
        Some(lost)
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

#[test]
fn projected_claim_matches_the_union_of_existing_and_pending_disks() {
    let w = World::new(64, 48).unwrap();
    let friendly = [(Node { x: 14, y: 17 }, 10), (Node { x: 24, y: 16 }, 11)];
    for at in [
        Node { x: 14, y: 17 },
        Node { x: 18, y: 18 },
        Node { x: 0, y: 1 },
        Node { x: 63, y: 47 },
    ] {
        let footprint = Footprint::new(&w, at, &friendly);
        for kind in [
            BuildingKind::Barracks,
            BuildingKind::Guardhouse,
            BuildingKind::Watchtower,
            BuildingKind::Fortress,
        ] {
            let gain = (0..w.height())
                .flat_map(|y| (0..w.width()).map(move |x| Node { x, y }))
                .filter(|&n| {
                    territory::direct(at, n) < i32::from(kind.radius())
                        && friendly
                            .iter()
                            .all(|&(other, r)| territory::direct(other, n) >= r)
                })
                .count();
            assert_eq!(
                footprint.additional(kind.radius()),
                gain as i32,
                "{at:?} {kind:?}"
            );
        }
    }
    assert_eq!(
        Footprint::new(&w, friendly[0].0, &friendly).additional(10),
        0
    );
}
